//! State and rules for logging a workout. Must not depend on a UI framework.

#[cfg(test)]
mod test_utils;
mod text;
mod typed;
mod view;

use std::{
    collections::{HashMap, HashSet},
    io,
    time::{SystemTime, UNIX_EPOCH},
};

use uuid::Uuid;

use self::typed::{Typed, Values, values};
pub use self::{
    text::{EMPTY, NumberText, exercise_name},
    view::{ExerciseRow, ExerciseView, SetRow, SetView, WorkoutView},
};
use crate::shared::{
    data_model::{
        LoggedWorkouts, PlannedExercise, StartedExercise, StartedSet, StartedWorkout, Workout,
    },
    weight::accepts_weight,
};

/// Where logged workouts are kept between app starts.
pub trait LoggedWorkoutStorage {
    /// Returns the default if nothing was saved yet. After an error, `save`
    /// must not destroy the data that could not be read.
    fn load(&self) -> io::Result<LoggedWorkouts>;

    /// Replaces everything saved before. After an error, the previous data
    /// must still be there.
    fn save(&self, workouts: &LoggedWorkouts) -> io::Result<()>;
}

/// A field to type in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Reps,
    Weight,
}

/// Which choices for reps in reserve show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RirChoices {
    From0To5,
    From6To10,
}

impl RirChoices {
    /// The choices, in the order to show them. "None" can always be chosen.
    pub fn values(self) -> &'static [u8] {
        match self {
            Self::From0To5 => &[5, 4, 3, 2, 1, 0],
            Self::From6To10 => &[10, 9, 8, 7, 6],
        }
    }

    /// The choices to switch to.
    pub fn other(self) -> Self {
        match self {
            Self::From0To5 => Self::From6To10,
            Self::From6To10 => Self::From0To5,
        }
    }

    fn with(rir: Option<u8>) -> Self {
        match rir {
            Some(rir) if Self::From6To10.values().contains(&rir) => Self::From6To10,
            _ => Self::From0To5,
        }
    }
}

/// What could not be stored, to show it there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// Holds the `Workout.id`.
    Start(Uuid),
    /// Deleting this set.
    Set(Uuid),
    DeleteExercise(Uuid),
    Undo,
    Discard,
}

/// What was deleted last, and the place to put it back.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Removed {
    Set {
        exercise: Uuid,
        index: usize,
        set: StartedSet,
    },
    Exercise {
        index: usize,
        exercise: StartedExercise,
    },
}

/// What is only remembered until the app closes. An exercise is known by its
/// `planned_id`.
#[derive(Debug, Default)]
struct Session {
    typed: HashMap<Uuid, Typed>,
    /// Open exercises.
    unfolded: HashSet<Uuid>,
    current: Option<Uuid>,
    rir_choices: Option<RirChoices>,
    removed: Option<Removed>,
}

/// The open workout. Always matches what is in storage,
/// apart from what is typed but not logged.
pub struct WorkoutLog {
    saved: LoggedWorkouts,
    storage: Box<dyn LoggedWorkoutStorage>,
    session: Session,
    failure: Option<Failure>,
}

impl WorkoutLog {
    /// Starts empty if the logged workouts cannot be read.
    pub fn load(storage: impl LoggedWorkoutStorage + 'static) -> Self {
        let saved = storage.load().unwrap_or_else(|error| {
            tracing::error!("Could not load logged workouts: {error}");
            LoggedWorkouts::default()
        });
        let mut log = Self {
            saved,
            storage: Box::new(storage),
            session: Session::default(),
            failure: None,
        };
        log.make_current(log.current_after_opening());
        log
    }

    /// The open workout.
    pub fn workout(&self) -> Option<WorkoutView> {
        let workout = self.saved.open.as_ref()?;
        Some(view::view(workout, &self.session))
    }

    pub fn failure(&self) -> Option<Failure> {
        self.failure
    }

    /// The set that shows fields.
    pub fn current(&self) -> Option<Uuid> {
        self.session.current
    }

    /// The choices that are open for the current set.
    pub fn rir_choices(&self) -> Option<RirChoices> {
        self.session.rir_choices
    }

    /// Does nothing while a workout is open. `exercise_name` finds a name by
    /// `Exercise.id`.
    pub fn start(&mut self, workout: &Workout, exercise_name: impl Fn(Uuid) -> Option<String>) {
        if self.saved.open.is_some() {
            return;
        }
        let plan: Vec<_> = workout
            .exercises
            .iter()
            .map(|exercise| PlannedExercise {
                id: exercise.id,
                exercise_id: exercise.exercise_id,
                name: exercise_name(exercise.exercise_id),
                sets: exercise.sets.clone(),
            })
            .collect();
        let started = StartedWorkout {
            id: Uuid::new_v4(),
            workout_id: workout.id,
            name: workout.name.clone(),
            started_at: now(),
            exercises: plan.iter().map(start_exercise).collect(),
            plan,
        };
        if self.store_open(Some(started), Failure::Start(workout.id)) {
            self.session = Session::default();
            self.make_current(self.current_after_opening());
        }
    }

    pub fn toggle_fold(&mut self, exercise: Uuid) {
        if !self.session.unfolded.remove(&exercise) {
            self.session.unfolded.insert(exercise);
        }
    }

    /// Makes the set current, to change it.
    pub fn select(&mut self, set: Uuid) {
        self.make_current(Some(set));
    }

    /// Opens the choices where the current value is.
    pub fn choose_rir(&mut self, set: Uuid) {
        self.make_current(Some(set));
        let rir = self
            .values_of(set)
            .map(|values| RirChoices::with(values.rir));
        self.session.rir_choices = rir;
    }

    pub fn show_rir_choices(&mut self, choices: RirChoices) {
        self.session.rir_choices = Some(choices);
    }

    pub fn close_rir_choices(&mut self) {
        self.session.rir_choices = None;
    }

    /// Does nothing if `rir` is not one of the choices.
    pub fn set_rir(&mut self, set: Uuid, rir: Option<u8>) {
        let choices = [RirChoices::From0To5, RirChoices::From6To10];
        if rir.is_some_and(|rir| !choices.iter().any(|c| c.values().contains(&rir))) {
            return;
        }
        self.close_rir_choices();
        self.change(set, |typed| typed.rir = Some(rir));
    }

    /// Keeps the old text if `text` does not fit in the field.
    pub fn set_text(&mut self, set: Uuid, field: Field, text: &str) {
        let fits = match field {
            Field::Reps => typed::accepts_reps(text),
            Field::Weight => accepts_weight(text),
        };
        if !fits {
            return;
        }
        self.change(set, |typed| match field {
            Field::Reps => typed.reps = text.into(),
            Field::Weight => typed.set_weight(text),
        });
    }

    /// Call when the user leaves the weight field, to show its error from
    /// then on.
    pub fn leave_weight(&mut self, set: Uuid) {
        if let Some(typed) = self.session.typed.get_mut(&set) {
            typed.show_weight_error();
        }
    }

    pub fn delete_set(&mut self, set: Uuid) {
        let Some((exercise, index)) = self.saved.open.as_ref().and_then(|w| find_set(w, set))
        else {
            return;
        };
        let mut removed = None;
        let deleted = self.store_change(Failure::Set(set), |workout| {
            let exercise = &mut workout.exercises[exercise];
            removed = Some(Removed::Set {
                exercise: exercise.planned_id,
                index,
                set: exercise.sets.remove(index),
            });
        });
        if deleted {
            self.session.removed = removed;
            self.replace_deleted_current(exercise);
        }
    }

    pub fn delete_exercise(&mut self, id: Uuid) {
        let Some(index) = self.saved.open.as_ref().and_then(|w| position(w, id)) else {
            return;
        };
        let mut removed = None;
        let deleted = self.store_change(Failure::DeleteExercise(id), |workout| {
            let exercise = workout.exercises.remove(index);
            removed = Some(Removed::Exercise { index, exercise });
        });
        if deleted {
            self.session.removed = removed;
            self.replace_deleted_current(index);
        }
    }

    /// Puts back what was deleted last.
    pub fn undo_delete(&mut self) {
        let Some(removed) = self.session.removed.clone() else {
            return;
        };
        let restored: Vec<_> = match &removed {
            Removed::Set { set, .. } => vec![set.clone()],
            Removed::Exercise { exercise, .. } => exercise.sets.clone(),
        };
        let stored = self.store_change(Failure::Undo, |workout| match removed {
            Removed::Set {
                exercise,
                index,
                set,
            } => {
                if let Some(exercise) = position(workout, exercise) {
                    workout.exercises[exercise].sets.insert(index, set);
                }
            }
            Removed::Exercise { index, exercise } => workout.exercises.insert(index, exercise),
        });
        if stored && let Some(set) = restored.iter().find(|set| set.logged.is_none()) {
            self.make_current_if_idle(set.id);
        }
    }

    pub fn discard(&mut self) {
        if self.store_open(None, Failure::Discard) {
            self.session = Session::default();
        }
    }

    /// Changes what is typed.
    fn change(&mut self, set: Uuid, change: impl FnOnce(&mut Typed)) {
        self.failure = None;
        change(self.session.typed.entry(set).or_default());
    }

    /// Applies the change only if it could be stored.
    fn store_change(&mut self, failure: Failure, change: impl FnOnce(&mut StartedWorkout)) -> bool {
        let Some(mut workout) = self.saved.open.clone() else {
            return false;
        };
        change(&mut workout);
        self.store_open(Some(workout), failure)
    }

    fn store_open(&mut self, open: Option<StartedWorkout>, failure: Failure) -> bool {
        let before = std::mem::replace(&mut self.saved.open, open);
        let stored = self.save(failure);
        if !stored {
            self.saved.open = before;
        }
        stored
    }

    /// Ends undo when it succeeds, because something else was changed.
    fn save(&mut self, failure: Failure) -> bool {
        match self.storage.save(&self.saved) {
            Ok(()) => {
                self.failure = None;
                self.session.removed = None;
                true
            }
            Err(error) => {
                tracing::error!("Could not save logged workouts: {error}");
                self.failure = Some(failure);
                false
            }
        }
    }

    /// Opens the exercise of the set.
    fn make_current(&mut self, set: Option<Uuid>) {
        let exercise = set.and_then(|set| {
            let workout = self.saved.open.as_ref()?;
            let (exercise, _) = find_set(workout, set)?;
            Some(workout.exercises[exercise].planned_id)
        });
        self.session.unfolded.extend(exercise);
        self.close_rir_choices();
        if let Some(previous) = std::mem::replace(&mut self.session.current, set)
            && set != Some(previous)
        {
            self.leave_weight(previous);
        }
    }

    /// Only if there is no current set.
    fn make_current_if_idle(&mut self, set: Uuid) {
        if self.session.current.is_none() {
            self.make_current(Some(set));
        }
    }

    /// Chooses another current set, from the given exercise on, if the current
    /// one was deleted.
    fn replace_deleted_current(&mut self, exercise: usize) {
        let Some(workout) = &self.saved.open else {
            return;
        };
        let is_gone = |set| find_set(workout, set).is_none();
        if self.session.current.is_some_and(is_gone) {
            self.make_current(next_not_logged(workout, exercise));
        }
    }

    fn current_after_opening(&self) -> Option<Uuid> {
        let workout = self.saved.open.as_ref()?;
        next_not_logged(workout, 0)
    }

    fn values_of(&self, set: Uuid) -> Option<Values> {
        let workout = self.saved.open.as_ref()?;
        let (exercise, index) = find_set(workout, set)?;
        let exercise = &workout.exercises[exercise];
        let plan = workout.planned(exercise);
        values(exercise, plan, &self.session.typed)
            .into_iter()
            .nth(index)
    }
}

/// In whole seconds since 1970, in UTC.
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

fn start_exercise(planned: &PlannedExercise) -> StartedExercise {
    let count: u16 = planned
        .sets
        .iter()
        .map(|group| u16::from(group.count))
        .sum();
    StartedExercise {
        planned_id: planned.id,
        sets: (0..count)
            .map(|index| StartedSet {
                id: Uuid::new_v4(),
                planned_set: Some(index),
                logged: None,
            })
            .collect(),
    }
}

fn position(workout: &StartedWorkout, exercise: Uuid) -> Option<usize> {
    let mut exercises = workout.exercises.iter();
    exercises.position(|e| e.planned_id == exercise)
}

/// The index of its exercise, and its index in there.
fn find_set(workout: &StartedWorkout, set: Uuid) -> Option<(usize, usize)> {
    let mut exercises = workout.exercises.iter().enumerate();
    exercises.find_map(|(index, exercise)| {
        let set = exercise.sets.iter().position(|s| s.id == set)?;
        Some((index, set))
    })
}

fn count_logged(exercise: &StartedExercise) -> usize {
    let logged = exercise.sets.iter().filter(|set| set.logged.is_some());
    logged.count()
}

/// The first set that is not logged, in this exercise or else in the ones
/// after it, continuing from the top after the last exercise.
fn next_not_logged(workout: &StartedWorkout, exercise: usize) -> Option<Uuid> {
    let (before, from) = workout.exercises.split_at(exercise);
    let mut sets = from.iter().chain(before).flat_map(|e| &e.sets);
    sets.find(|set| set.logged.is_none()).map(|set| set.id)
}

#[cfg(test)]
mod tests {
    use super::{
        test_utils::{FakeStorage, RANGE, Test, exact, group, plan, range},
        *,
    };
    use crate::shared::data_model::RepTarget;

    // Starting

    #[test]
    fn starting_copies_the_plan_with_one_entry_per_set() {
        let storage = FakeStorage::default();
        let mut log = WorkoutLog::load(storage.clone());
        let mut workout = plan(vec![
            vec![
                group(2, RANGE, Some(20_000), None),
                group(1, RepTarget::Amrap, None, Some(0)),
            ],
            exact(1),
        ]);
        // The same exercise twice.
        workout.exercises[1].exercise_id = workout.exercises[0].exercise_id;
        let dip = workout.exercises[0].exercise_id;
        let before = now();
        log.start(&workout, |id| (id == dip).then(|| "Dip".into()));

        let started = storage.saved.borrow().open.clone().unwrap();
        assert!((before..=now()).contains(&started.started_at));
        assert_ne!(started.id, workout.id);
        assert_eq!(started.workout_id, workout.id);
        assert_eq!(started.name, "Push day");
        for (planned, exercise) in started.plan.iter().zip(&workout.exercises) {
            assert_eq!(planned.id, exercise.id);
            assert_eq!(planned.exercise_id, exercise.exercise_id);
            assert_eq!(planned.name.as_deref(), Some("Dip"));
            assert_eq!(planned.sets, exercise.sets);
        }
        let sets: Vec<_> = started.exercises.iter().map(|e| e.sets.len()).collect();
        assert_eq!(sets, [3, 1]);

        let test = Test { log, storage };
        let targets: Vec<_> = test.sets(0).iter().map(|s| (s.number, s.target)).collect();
        let amrap = RepTarget::Amrap;
        assert_eq!(
            targets,
            [(1, Some(RANGE)), (2, Some(RANGE)), (3, Some(amrap))]
        );
    }

    #[test]
    fn only_one_workout_can_be_open() {
        let mut test = Test::start(vec![exact(1)]);
        let open = test.saved_open();
        test.log.start(&plan(vec![range(3)]), |_| None);
        assert_eq!(test.saved_open(), open);
    }

    #[test]
    fn starting_that_cannot_be_stored_opens_nothing() {
        let storage = FakeStorage::default();
        let mut log = WorkoutLog::load(storage.clone());
        storage.fails.set(true);
        let workout = plan(vec![exact(1)]);
        log.start(&workout, |_| None);
        assert_eq!(log.workout(), None);
        assert_eq!(log.failure(), Some(Failure::Start(workout.id)));
    }

    #[test]
    fn starts_empty_when_loading_fails() {
        let storage = FakeStorage::default();
        storage.fails.set(true);
        assert_eq!(WorkoutLog::load(storage).workout(), None);
    }

    // Logging

    #[test]
    fn characters_that_do_not_fit_are_not_accepted() {
        let mut test = Test::start(vec![exact(1)]);
        test.type_text(0, 0, Field::Reps, "99");
        for text in ["100", "-1", "1.5", "a"] {
            test.type_text(0, 0, Field::Reps, text);
            assert_eq!(test.set(0, 0).reps, "99");
        }
        test.type_text(0, 0, Field::Weight, "999.99");
        for text in ["1000", "1.234", "a"] {
            test.type_text(0, 0, Field::Weight, text);
            assert_eq!(test.set(0, 0).weight, "999.99");
        }
    }

    #[test]
    fn a_weight_error_shows_when_another_set_becomes_current() {
        let mut test = Test::start(vec![exact(2)]);
        test.type_text(0, 0, Field::Weight, ".");
        test.log.select(test.id(0, 1));
        assert!(test.set(0, 0).shows_weight_error);
    }

    // Current set and folding

    #[test]
    fn the_first_set_is_current_and_only_its_exercise_open() {
        let test = Test::start(vec![exact(2), exact(2)]);
        assert_eq!(test.current(), Some((0, 0)));
        assert_eq!(test.open(), [true, false]);
    }

    #[test]
    fn rir_choices_open_where_the_value_is_and_close_by_choosing() {
        let mut test = Test::start(vec![exact(2)]);
        let id = test.id(0, 1);
        for (rir, choices) in [
            (Some(6), RirChoices::From6To10),
            (Some(5), RirChoices::From0To5),
            (None, RirChoices::From0To5),
        ] {
            test.log.set_rir(id, rir);
            assert_eq!(test.set(0, 1).rir, rir);
            test.log.choose_rir(id);
            assert_eq!(test.current(), Some((0, 1)));
            assert_eq!(test.log.rir_choices(), Some(choices));
        }
        test.log.show_rir_choices(RirChoices::From6To10);
        assert_eq!(test.log.rir_choices(), Some(RirChoices::From6To10));
        // Also when nothing changes.
        test.log.set_rir(id, None);
        assert_eq!(test.log.rir_choices(), None);
    }

    #[test]
    fn only_the_choices_for_rir_can_be_set() {
        let mut test = Test::start(vec![exact(1)]);
        let id = test.id(0, 0);
        for rir in 0..=10 {
            test.log.set_rir(id, Some(rir));
            assert_eq!(test.set(0, 0).rir, Some(rir));
        }
        test.log.set_rir(id, Some(11));
        assert_eq!(test.set(0, 0).rir, Some(10));
    }

    #[test]
    fn rir_choices_close_when_another_set_becomes_current() {
        let mut test = Test::start(vec![exact(2)]);
        for next in [1, 0] {
            test.log.choose_rir(test.id(0, 1 - next));
            test.log.select(test.id(0, next));
            assert_eq!(test.log.rir_choices(), None);
        }
        test.log.choose_rir(test.id(0, 0));
        test.log.close_rir_choices();
        assert_eq!(test.log.rir_choices(), None);
        assert_eq!(test.current(), Some((0, 0)));
    }

    // Deleting

    #[test]
    fn deleting_the_current_set_goes_to_the_next() {
        let mut test = Test::start(vec![exact(2), exact(1)]);
        test.log.delete_set(test.id(0, 1));
        assert_eq!(test.current(), Some((0, 0)));
        test.log.delete_set(test.id(0, 0));
        assert_eq!(test.current(), Some((1, 0)));
        // Deleting never folds.
        assert_eq!(test.open(), [true, true]);
        assert_eq!(test.exercise(0).total, 0);

        let mut test = Test::start(vec![exact(1), exact(1), exact(1)]);
        test.log.select(test.id(1, 0));
        test.delete_exercise(1);
        assert_eq!(test.current(), Some((1, 0)));
        test.log.select(test.id(1, 0));
        test.delete_exercise(1);
        assert_eq!(test.current(), Some((0, 0)));
    }

    #[test]
    fn undo_restores_a_set_in_its_place_with_its_values() {
        for index in 0..3 {
            let mut test = Test::start(vec![exact(3)]);
            test.type_text(0, 1, Field::Reps, "7");
            test.log.select(test.id(0, 2));
            let before = test.sets(0);
            test.log.delete_set(before[index].id);
            assert!(test.is_stored());
            let rows = test.exercise(0).sets;
            assert_eq!(rows.len(), 3);
            assert_eq!(rows[index], SetRow::Removed(index + 1));
            let numbers: Vec<_> = test.sets(0).iter().map(|set| set.number).collect();
            assert_eq!(numbers, [1, 2]);

            test.log.undo_delete();
            assert!(test.is_stored());
            // Deleting the current set made another one current.
            let restored = test
                .sets(0)
                .into_iter()
                .zip(&before)
                .map(|(set, before)| SetView {
                    is_current: before.is_current,
                    ..set
                });
            assert_eq!(restored.collect::<Vec<_>>(), before);
            test.log.undo_delete();
            assert_eq!(test.sets(0).len(), 3);
        }
    }

    #[test]
    fn a_restored_set_becomes_current_only_when_nothing_is_waiting() {
        let mut test = Test::start(vec![exact(2)]);
        test.log.delete_set(test.id(0, 0));
        test.log.undo_delete();
        assert_eq!(test.current(), Some((0, 1)));

        let mut test = Test::start(vec![exact(1)]);
        test.log.delete_set(test.id(0, 0));
        assert_eq!(test.current(), None);
        test.log.undo_delete();
        assert_eq!(test.current(), Some((0, 0)));
    }

    #[test]
    fn a_restored_exercise_is_open_as_before() {
        let mut test = Test::start(vec![exact(1), exact(2)]);
        let first = test.exercise(0).id;
        test.log.toggle_fold(first);
        test.delete_exercise(0);
        test.log.undo_delete();
        assert_eq!(test.open(), [false, true]);
    }

    #[test]
    fn undo_restores_an_exercise_in_its_place_with_its_values() {
        let mut test = Test::start(vec![exact(1), exact(3), exact(1)]);
        let id = test.exercise(1).id;
        test.log.toggle_fold(id);
        test.type_text(1, 1, Field::Reps, "7");
        let before = test.exercise(1);

        test.log.delete_exercise(id);
        let rows = test.log.workout().unwrap().exercises;
        let removed = rows
            .iter()
            .position(|row| matches!(row, ExerciseRow::Removed(_)));
        assert_eq!((removed, rows.len()), (Some(1), 3));

        // Open as it was.
        test.log.undo_delete();
        assert!(test.is_stored());
        assert_eq!(test.exercise(1), before);
    }

    #[test]
    fn a_restored_open_exercise_comes_back_open() {
        let mut test = Test::start(vec![exact(1), exact(1)]);
        test.log.toggle_fold(test.exercise(1).id);
        test.delete_exercise(1);
        test.log.undo_delete();
        assert_eq!(test.current(), Some((0, 0)));
        assert_eq!(test.open(), [true, true]);
    }

    #[test]
    fn undo_ends_when_something_else_is_stored() {
        let actions: [fn(&mut Test); 1] = [|test| test.log.delete_set(test.id(0, 1))];
        for action in actions {
            let mut test = Test::start(vec![exact(4)]);
            let deleted = test.id(0, 3);
            test.log.delete_set(deleted);
            // Typing, folding and choosing do not end it.
            test.type_text(0, 1, Field::Reps, "9");
            test.log.set_rir(test.id(0, 1), Some(3));
            test.log.select(test.id(0, 2));
            test.log.toggle_fold(test.exercise(0).id);
            test.log.toggle_fold(test.exercise(0).id);
            assert!(test.exercise(0).sets.contains(&SetRow::Removed(4)));

            action(&mut test);
            assert!(!test.exercise(0).sets.contains(&SetRow::Removed(4)));
            test.log.undo_delete();
            assert!(test.sets(0).iter().all(|set| set.id != deleted));
        }
    }

    #[test]
    fn deleting_and_undoing_that_cannot_be_stored_change_nothing() {
        let mut test = Test::start(vec![exact(2), exact(1)]);
        test.log.delete_set(test.id(0, 1));
        let before = test.log.workout();
        let (set, exercise) = (test.id(0, 0), test.exercise(1).id);
        test.storage.fails.set(true);

        test.log.undo_delete();
        assert_eq!(test.log.failure(), Some(Failure::Undo));
        test.log.delete_set(set);
        assert_eq!(test.log.failure(), Some(Failure::Set(set)));
        test.log.delete_exercise(exercise);
        assert_eq!(test.log.failure(), Some(Failure::DeleteExercise(exercise)));
        assert_eq!(test.log.workout(), before);

        test.storage.fails.set(false);
        test.log.undo_delete();
        assert_eq!(test.sets(0).len(), 2);
    }

    #[test]
    fn deleting_does_not_change_the_plan() {
        let mut test = Test::start(vec![exact(2), exact(1)]);
        let plan = test.saved_open().plan;
        test.log.delete_set(test.id(0, 0));
        test.delete_exercise(1);
        assert_eq!(test.saved_open().plan, plan);
        // The set that is left still belongs to the second planned set.
        assert_eq!(test.saved_open().exercises[0].sets[0].planned_set, Some(1));
    }

    // Discarding

    #[test]
    fn times_are_whole_seconds_since_1970() {
        // Between 2020 and 2100.
        assert!((1_577_836_800..4_102_444_800).contains(&now()));
    }

    #[test]
    fn discarding_that_cannot_be_stored_changes_nothing() {
        let mut test = Test::start(vec![exact(2), exact(1)]);
        test.type_text(0, 1, Field::Reps, "9");
        test.log.select(test.id(0, 1));
        test.log.toggle_fold(test.exercise(1).id);
        let before = test.log.workout();
        test.storage.fails.set(true);
        test.log.discard();
        assert_eq!(test.log.failure(), Some(Failure::Discard));
        assert_eq!(test.log.workout(), before);
    }

    #[test]
    fn discarding_keeps_nothing() {
        let mut test = Test::start(vec![exact(2)]);
        test.log.discard();
        assert_eq!(test.log.workout(), None);
        assert_eq!(*test.storage.saved.borrow(), LoggedWorkouts::default());
    }

    // Coming back after the app was closed

    #[test]
    fn after_closing_the_app_only_typed_values_are_gone() {
        let mut test = Test::start(vec![exact(3), exact(2)]);
        test.log.delete_set(test.id(0, 1));
        test.type_text(0, 1, Field::Reps, "7");
        let ids = [test.id(0, 0), test.id(0, 1)];

        test.reopen();
        assert_eq!([test.id(0, 0), test.id(0, 1)], ids);
        assert_eq!(test.set(0, 1).reps, "");
        assert!(!test.exercise(0).sets.contains(&SetRow::Removed(2)));
    }
}
