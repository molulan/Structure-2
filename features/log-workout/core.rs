//! State and rules for logging a workout. Must not depend on a UI framework.

mod start;
#[cfg(test)]
pub mod test_utils;
mod text;
mod typed;
mod view;

use std::{
    collections::{HashMap, HashSet},
    io,
};

use uuid::Uuid;

use self::typed::{Typed, Values, values};
pub use self::{
    start::NewWorkout,
    text::{EMPTY, NumberText, exercise_name},
    view::{ExerciseRow, ExerciseView, SetRow, SetView, WorkoutView},
};
use crate::shared::{
    data_model::{
        FinishedWorkout, LoggedWorkouts, MesocycleWorkout, PlannedExercise, PlannedWorkout,
        SetGroup, StartedExercise, StartedSet, StartedWorkout, Workout,
    },
    time::now,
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
    /// The choices, in the order to show them. "None" can be chosen too, except
    /// for a set that needs reps in reserve.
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

/// Asked before doing something that cannot be undone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Question {
    Finish {
        /// How many sets will be left out.
        not_logged: usize,
    },
    Discard {
        logged: usize,
    },
    DeleteExercise {
        id: Uuid,
        name: Option<String>,
        logged: usize,
        /// Whether the workout comes again.
        repeats: bool,
    },
    /// Whether to also delete it for the rest of the mesocycle.
    DeleteNextTime {
        id: Uuid,
        name: Option<String>,
    },
}

/// What the user did last, to tell them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub text: String,
    /// What it completed.
    pub detail: Option<String>,
}

/// What could not be stored, to show it there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// Holds the `Workout.id`.
    Start(Uuid),
    /// Logging, changing or deleting this set.
    Set(Uuid),
    /// Adding a set to this exercise.
    AddSet(Uuid),
    DeleteExercise(Uuid),
    Undo,
    Finish,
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
        /// Whether it is gone for the rest of the mesocycle.
        for_the_rest: bool,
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
    question: Option<Question>,
    removed: Option<Removed>,
}

/// The open workout and all finished ones. Always matches what is in storage,
/// apart from what is typed but not logged.
pub struct WorkoutLog {
    saved: LoggedWorkouts,
    storage: Box<dyn LoggedWorkoutStorage>,
    session: Session,
    message: Option<Message>,
    failure: Option<Failure>,
    load_failed: bool,
}

impl WorkoutLog {
    /// Starts empty if the logged workouts cannot be read.
    pub fn load(storage: impl LoggedWorkoutStorage + 'static) -> Self {
        let saved = storage.load();
        if let Err(error) = &saved {
            tracing::error!("Could not load logged workouts: {error}");
        }
        let mut log = Self {
            load_failed: saved.is_err(),
            saved: saved.unwrap_or_default(),
            storage: Box::new(storage),
            session: Session::default(),
            message: None,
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

    /// The open workout as it is stored.
    pub fn open(&self) -> Option<&StartedWorkout> {
        self.saved.open.as_ref()
    }

    /// Oldest first.
    pub fn finished(&self) -> &[FinishedWorkout] {
        &self.saved.finished
    }

    /// What was finished last, until another workout is started.
    pub fn message(&self) -> Option<&Message> {
        self.message.as_ref()
    }

    /// Shows this instead of what was finished last.
    pub fn set_message(&mut self, message: Option<Message>) {
        self.message = message;
    }

    /// Whether workouts logged earlier are missing because they could not be
    /// read.
    pub fn load_failed(&self) -> bool {
        self.load_failed
    }

    /// Call when the missing workouts don't matter anymore.
    pub fn forget_load_failure(&mut self) {
        self.load_failed = false;
    }

    pub fn failure(&self) -> Option<Failure> {
        self.failure
    }

    /// Call when the user leaves the page where it shows.
    pub fn forget_failure(&mut self) {
        self.failure = None;
    }

    pub fn question(&self) -> Option<&Question> {
        self.session.question.as_ref()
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
        let plan = workout
            .exercises
            .iter()
            .map(|exercise| PlannedExercise {
                id: exercise.id,
                exercise_id: exercise.exercise_id,
                name: exercise_name(exercise.exercise_id),
                sets: exercise.sets.clone(),
            })
            .collect();
        let workout = PlannedWorkout {
            id: workout.id,
            name: workout.name.clone(),
            exercises: plan,
        };
        self.start_planned(workout, None);
    }

    /// The same for a workout that may belong to a mesocycle.
    pub fn start_planned(&mut self, workout: PlannedWorkout, mesocycle: Option<MesocycleWorkout>) {
        if self.saved.open.is_some() {
            return;
        }
        let started = StartedWorkout {
            id: Uuid::new_v4(),
            workout_id: workout.id,
            name: workout.name,
            started_at: now(),
            exercises: workout.exercises.iter().map(start_exercise).collect(),
            plan: workout.exercises,
            last_logged: None,
            mesocycle,
        };
        if self.store_open(Some(started), Failure::Start(workout.id)) {
            self.session = Session::default();
            self.message = None;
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
        // Choosing the same value counts, but does not change a logged set.
        if (self.values_of(set)).is_some_and(|values| !values.is_logged || values.rir != rir) {
            self.change(set, |typed| typed.rir = Some(rir));
        }
    }

    /// Keeps the old text if `text` does not fit in the field.
    pub fn set_text(&mut self, set: Uuid, field: Field, text: &str) {
        let Some(values) = self.values_of(set) else {
            return;
        };
        let (old, fits) = match field {
            Field::Reps => (&values.reps, typed::accepts_reps(text)),
            Field::Weight => (&values.weight, accepts_weight(text)),
        };
        // The same text can be typed over the selected text.
        if !fits || (values.is_logged && old == text) {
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

    /// Logs the set, or makes a logged set not logged. Returns the field of
    /// the current set to type in next, if any.
    pub fn done(&mut self, set: Uuid) -> Option<Field> {
        let values = self.values_of(set)?;
        if values.is_logged {
            if self.undo_logging(set) {
                self.make_current(Some(set));
            }
            return None;
        }
        let Some(logged) = values.to_logged() else {
            self.make_current(Some(set));
            self.leave_weight(set);
            let field = values.field_to_fix();
            // The user is only sent to one thing at a time.
            self.session.typed.entry(set).or_default().shows_rir_error = field.is_none();
            return field;
        };

        let stored = self.store_change(Failure::Set(set), |workout| {
            if let Some((exercise, index)) = find_set(workout, set) {
                workout.exercises[exercise].sets[index].logged = Some(logged);
                workout.last_logged = Some(set);
            }
        });
        if !stored {
            return None;
        }
        self.session.typed.remove(&set);
        self.move_on_after_logging(set)
    }

    fn move_on_after_logging(&mut self, set: Uuid) -> Option<Field> {
        let workout = self.saved.open.as_ref()?;
        let (exercise, _) = find_set(workout, set)?;
        let id = workout.exercises[exercise].planned_id;
        if is_done(&workout.exercises[exercise]) {
            self.session.unfolded.remove(&id);
        }
        let next = next_not_logged(workout, exercise);
        let same_exercise = next.is_some_and(|next| {
            find_set(workout, next).is_some_and(|(next_exercise, _)| next_exercise == exercise)
        });
        self.make_current(next);
        let needs_reps = self.values_of(next?)?.reps_to_log().is_none();
        (same_exercise && needs_reps).then_some(Field::Reps)
    }

    /// Adds a set at the end, with the targets of the one above it.
    pub fn add_set(&mut self, exercise: Uuid) {
        let id = Uuid::new_v4();
        let added = self.store_change(Failure::AddSet(exercise), |workout| {
            let Some(index) = position(workout, exercise) else {
                return;
            };
            let exercise = &workout.exercises[index];
            let above = exercise.sets.last();
            let target = above.and_then(|above| workout.target(exercise, above));
            let added_target = target.map(|target| SetGroup {
                count: 1,
                ..target.clone()
            });
            workout.exercises[index].sets.push(StartedSet {
                id,
                planned_set: None,
                added_target,
                logged: None,
            });
        });
        if added {
            self.make_current_if_idle(id);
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
            self.forget_rir_error(set);
            self.replace_deleted_current(exercise);
        }
    }

    /// So it doesn't come back with Undo.
    fn forget_rir_error(&mut self, set: Uuid) {
        if let Some(typed) = self.session.typed.get_mut(&set) {
            typed.shows_rir_error = false;
        }
    }

    /// Asks first if the exercise has logged sets, and then if the workout
    /// `repeats` whether to delete it for the rest of the mesocycle.
    pub fn delete_exercise(&mut self, id: Uuid, repeats: bool) {
        let Some(workout) = &self.saved.open else {
            return;
        };
        let Some(exercise) = position(workout, id).map(|index| &workout.exercises[index]) else {
            return;
        };
        let logged = count_logged(exercise);
        let name = workout.planned(exercise).and_then(|p| p.name.clone());
        if logged == 0 {
            self.delete_unlogged(id, name, repeats);
            return;
        }
        self.session.question = Some(Question::DeleteExercise {
            id,
            name,
            logged,
            repeats,
        });
    }

    fn delete_unlogged(&mut self, id: Uuid, name: Option<String>, repeats: bool) {
        if repeats {
            self.session.question = Some(Question::DeleteNextTime { id, name });
        } else {
            self.delete_exercise_now(id, false);
        }
    }

    fn delete_exercise_now(&mut self, id: Uuid, for_the_rest: bool) {
        let Some(index) = self.saved.open.as_ref().and_then(|w| position(w, id)) else {
            return;
        };
        let mut removed = None;
        let deleted = self.store_change(Failure::DeleteExercise(id), |workout| {
            let exercise = workout.exercises.remove(index);
            if let Some(mesocycle) = workout.mesocycle.as_mut().filter(|_| for_the_rest) {
                mesocycle.deleted.push(id);
            }
            removed = Some(Removed::Exercise {
                index,
                exercise,
                for_the_rest,
            });
        });
        if deleted {
            if let Some(Removed::Exercise { exercise, .. }) = &removed {
                for set in &exercise.sets {
                    self.forget_rir_error(set.id);
                }
            }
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
            Removed::Exercise {
                index, exercise, ..
            } => {
                if let Some(mesocycle) = &mut workout.mesocycle {
                    mesocycle.deleted.retain(|id| *id != exercise.planned_id);
                }
                workout.exercises.insert(index, exercise);
            }
        });
        if stored && let Some(set) = restored.iter().find(|set| set.logged.is_none()) {
            self.make_current_if_idle(set.id);
        }
    }

    /// Asks first if some sets are not logged. Does nothing before the first
    /// set is logged.
    pub fn finish(&mut self) {
        let (logged, total) = self.count_sets();
        if logged == 0 {
            return;
        }
        if logged == total {
            self.finish_now();
        } else {
            let not_logged = total - logged;
            self.session.question = Some(Question::Finish { not_logged });
        }
    }

    fn finish_now(&mut self) {
        let Some(open) = self.saved.open.take() else {
            return;
        };
        let mut workout = open.clone();
        for exercise in &mut workout.exercises {
            exercise.sets.retain(|set| set.logged.is_some());
        }
        workout.exercises.retain(|e| !e.sets.is_empty());
        let finished_at = now();
        let name = workout.name.clone();
        self.saved.finished.push(FinishedWorkout {
            workout,
            finished_at,
        });
        if self.save(Failure::Finish) {
            self.session = Session::default();
            self.message = Some(Message {
                text: format!("Finished {name}"),
                detail: None,
            });
        } else {
            self.saved.finished.pop();
            self.saved.open = Some(open);
        }
    }

    /// Asks first if sets are logged.
    pub fn discard(&mut self) {
        match self.count_sets() {
            (0, _) => self.discard_now(),
            (logged, _) => self.session.question = Some(Question::Discard { logged }),
        }
    }

    fn discard_now(&mut self) {
        if self.store_open(None, Failure::Discard) {
            self.session = Session::default();
        }
    }

    /// Does what the question was about.
    pub fn confirm(&mut self) {
        match self.session.question.take() {
            Some(Question::Finish { .. }) => self.finish_now(),
            Some(Question::Discard { .. }) => self.discard_now(),
            Some(Question::DeleteExercise {
                id, name, repeats, ..
            }) => self.delete_unlogged(id, name, repeats),
            Some(Question::DeleteNextTime { id, .. }) => self.delete_exercise_now(id, true),
            None => {}
        }
    }

    /// Does what the safe answer says. That is nothing, except when asking
    /// whether to delete an exercise next time too: then it is deleted this
    /// time.
    pub fn decline(&mut self) {
        if let Some(Question::DeleteNextTime { id, .. }) = self.session.question.take() {
            self.delete_exercise_now(id, false);
        }
    }

    /// Closes the question without doing anything.
    pub fn cancel(&mut self) {
        self.session.question = None;
    }

    /// Changes what is typed. A logged set is no longer logged after that,
    /// and stays as it was if that cannot be stored.
    fn change(&mut self, set: Uuid, change: impl FnOnce(&mut Typed)) {
        self.failure = None;
        let is_logged = self.values_of(set).is_some_and(|values| values.is_logged);
        if !is_logged || self.undo_logging(set) {
            change(self.session.typed.entry(set).or_default());
        }
    }

    /// The values stay as if typed.
    fn undo_logging(&mut self, set: Uuid) -> bool {
        let Some(values) = self.values_of(set) else {
            return false;
        };
        let stored = self.store_change(Failure::Set(set), |workout| {
            if let Some((exercise, index)) = find_set(workout, set) {
                workout.exercises[exercise].sets[index].logged = None;
            }
        });
        if stored {
            self.session.typed.insert(set, Typed::from_logged(values));
        }
        stored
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

    /// Only if there is no current set, or if it is logged.
    fn make_current_if_idle(&mut self, set: Uuid) {
        let current = self.session.current.and_then(|set| self.values_of(set));
        if current.is_none_or(|values| values.is_logged) {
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
        let last = workout.last_logged.and_then(|set| find_set(workout, set));
        let exercise = last
            .filter(|&(exercise, set)| workout.exercises[exercise].sets[set].logged.is_some())
            .map_or(0, |(exercise, _)| exercise);
        next_not_logged(workout, exercise)
    }

    /// How many are logged, and how many there are.
    fn count_sets(&self) -> (usize, usize) {
        let exercises = self.saved.open.iter().flat_map(|w| &w.exercises);
        exercises.fold((0, 0), |(logged, total), exercise| {
            (logged + count_logged(exercise), total + exercise.sets.len())
        })
    }

    fn values_of(&self, set: Uuid) -> Option<Values> {
        let workout = self.saved.open.as_ref()?;
        let (exercise, index) = find_set(workout, set)?;
        values(workout, &workout.exercises[exercise], &self.session.typed)
            .into_iter()
            .nth(index)
    }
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
                added_target: None,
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

fn is_done(exercise: &StartedExercise) -> bool {
    exercise.sets.iter().all(|set| set.logged.is_some())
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
        test_utils::{FakeStorage, RANGE, Test, exact, group, logged, plan, range},
        *,
    };
    use crate::shared::data_model::{Period, RepTarget};

    fn finished(test: &Test) -> Option<&str> {
        test.log.message().map(|message| message.text.as_str())
    }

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
    fn an_unknown_exercise_can_be_logged() {
        let storage = FakeStorage::default();
        let mut log = WorkoutLog::load(storage.clone());
        log.start(&plan(vec![exact(1)]), |_| None);
        let mut test = Test { log, storage };
        assert_eq!(test.exercise(0).name, None);
        test.done(0, 0);
        assert!(test.set(0, 0).is_logged);
    }

    #[test]
    fn leaving_the_page_only_hides_the_failure() {
        let mut test = Test::start(vec![exact(3), exact(2)]);
        test.log.toggle_fold(test.exercise(1).id);
        test.type_text(0, 0, Field::Reps, "9");
        test.log.delete_set(test.id(0, 1));
        test.storage.fails.set(true);
        test.done(0, 0);
        assert!(test.log.failure().is_some());
        // With what is typed, open and deleted.
        let before = test.log.workout();
        test.log.forget_failure();
        assert_eq!(test.log.failure(), None);
        assert_eq!(test.log.workout(), before);
        test.storage.fails.set(false);
        test.log.undo_delete();
        assert_eq!(test.sets(0).len(), 3);
    }

    #[test]
    fn leaving_the_page_keeps_what_was_finished() {
        let mut test = Test::start(vec![exact(1)]);
        test.done(0, 0);
        test.log.finish();
        test.log.forget_failure();
        assert_eq!(finished(&test), Some("Finished Push day"));
    }

    #[test]
    fn starts_empty_when_loading_fails() {
        let storage = FakeStorage::default();
        storage.fails.set(true);
        assert_eq!(WorkoutLog::load(storage).workout(), None);
    }

    // Logging

    #[test]
    fn done_logs_an_exact_target_unless_reps_are_typed() {
        let mut test = Test::start(vec![exact(3)]);
        assert!(test.set(0, 0).can_log);
        test.done(0, 0);
        assert_eq!(test.saved_set(0, 0), logged(10, Some(100_000), Some(2)));

        test.type_text(0, 1, Field::Reps, "9");
        test.type_text(0, 1, Field::Weight, "97,5");
        test.log.set_rir(test.id(0, 1), None);
        assert_eq!(test.saved_set(0, 1), None);
        test.done(0, 1);
        assert_eq!(test.saved_set(0, 1), logged(9, Some(97_500), None));

        test.type_text(0, 2, Field::Reps, "7");
        test.type_text(0, 2, Field::Reps, "");
        test.done(0, 2);
        assert_eq!(test.saved_set(0, 2).unwrap().reps, 10);
    }

    #[test]
    fn reps_must_be_typed_for_a_range_amrap_and_without_a_target() {
        let amrap = vec![group(1, RepTarget::Amrap, None, None)];
        // Without a set above it, an added one has no target.
        let mut test = Test::start(vec![range(1), amrap, exact(0)]);
        test.add_set(2);
        for exercise in 0..3 {
            assert!(!test.set(exercise, 0).can_log);
            assert_eq!(test.done(exercise, 0), Some(Field::Reps));
            assert_eq!(test.current(), Some((exercise, 0)));
            assert_eq!(test.saved_set(exercise, 0), None);

            // A failed attempt.
            test.type_text(exercise, 0, Field::Reps, "0");
            assert!(test.set(exercise, 0).can_log);
            test.done(exercise, 0);
            assert_eq!(test.saved_set(exercise, 0).unwrap().reps, 0);
        }
    }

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
    fn a_set_with_a_weight_error_is_not_logged() {
        let mut test = Test::start(vec![exact(2), range(1)]);
        test.type_text(0, 0, Field::Weight, ",");
        let set = test.set(0, 0);
        assert!(!set.can_log && !set.shows_weight_error);
        assert_eq!(test.done(0, 0), Some(Field::Weight));
        assert_eq!(test.saved_set(0, 0), None);
        assert!(test.set(0, 0).shows_weight_error);
        // It stays when another set becomes current, until it is fixed.
        test.log.select(test.id(0, 1));
        assert!(test.set(0, 0).shows_weight_error);
        test.type_text(0, 0, Field::Weight, ",5");
        assert!(!test.set(0, 0).shows_weight_error);
        test.type_text(0, 0, Field::Weight, ",");
        assert!(!test.set(0, 0).shows_weight_error);
        test.log.leave_weight(test.id(0, 0));
        assert!(test.set(0, 0).shows_weight_error);

        // Missing reps come first.
        test.type_text(1, 0, Field::Weight, ".");
        assert_eq!(test.done(1, 0), Some(Field::Reps));
        assert!(test.set(1, 0).shows_weight_error);
    }

    #[test]
    fn a_weight_error_shows_when_another_set_becomes_current() {
        let mut test = Test::start(vec![exact(2)]);
        test.type_text(0, 0, Field::Weight, ".");
        test.log.select(test.id(0, 1));
        assert!(test.set(0, 0).shows_weight_error);
    }

    #[test]
    fn a_failed_save_does_not_change_the_current_set() {
        let mut test = Test::start(vec![range(3)]);
        test.log.select(test.id(0, 1));
        test.type_text(0, 2, Field::Reps, "9");
        test.storage.fails.set(true);
        assert_eq!(test.done(0, 2), None);
        assert_eq!(test.current(), Some((0, 1)));

        // Also when there is none.
        let mut test = Test::start(vec![exact(2)]);
        test.done(0, 0);
        test.log.delete_set(test.id(0, 1));
        assert_eq!(test.log.current(), None);
        test.storage.fails.set(true);
        test.add_set(0);
        assert_eq!(test.log.current(), None);
        test.log.undo_delete();
        assert_eq!(test.log.current(), None);
    }

    #[test]
    fn a_failed_save_keeps_what_was_typed() {
        let mut test = Test::start(vec![exact(2)]);
        test.type_text(0, 0, Field::Reps, "9");
        test.storage.fails.set(true);
        assert_eq!(test.done(0, 0), None);
        let set = test.set(0, 0);
        assert!(!set.is_logged && set.is_current);
        assert_eq!(set.reps, "9");
        assert_eq!(test.log.failure(), Some(Failure::Set(set.id)));

        // The message goes when something is typed.
        test.type_text(0, 1, Field::Reps, "8");
        assert_eq!(test.log.failure(), None);

        test.done(0, 0);
        test.storage.fails.set(false);
        test.done(0, 0);
        assert_eq!(test.log.failure(), None);
        assert_eq!(test.saved_set(0, 0).unwrap().reps, 9);
    }

    // Changing a logged set

    #[test]
    fn changing_a_value_makes_a_set_not_logged() {
        let changes: [fn(&mut Test); 3] = [
            |test| test.type_text(0, 0, Field::Reps, "8"),
            |test| test.type_text(0, 0, Field::Weight, "90"),
            |test| test.log.set_rir(test.id(0, 0), Some(4)),
        ];
        for change in changes {
            let mut test = Test::start(vec![exact(2)]);
            test.type_and_log(0, 0, "9");
            let before = test.set(0, 0);

            test.log.select(before.id);
            test.log.choose_rir(before.id);
            test.log.set_rir(before.id, before.rir);
            test.type_text(0, 0, Field::Weight, &before.weight);
            assert!(test.saved_set(0, 0).is_some());

            change(&mut test);
            assert_eq!(test.saved_set(0, 0), None);
            let after = test.set(0, 0);
            assert!(!after.is_logged && after.is_current && after.can_log);
            // The values that were not changed stay.
            let changed = [
                before.reps != after.reps,
                before.weight != after.weight,
                before.rir != after.rir,
            ];
            assert_eq!(changed.iter().filter(|changed| **changed).count(), 1);
        }
    }

    #[test]
    fn putting_the_old_value_back_does_not_log_the_set() {
        let mut test = Test::start(vec![exact(2)]);
        test.type_and_log(0, 0, "9");
        test.type_text(0, 0, Field::Reps, "8");
        test.type_text(0, 0, Field::Reps, "9");
        assert_eq!(test.saved_set(0, 0), None);
        test.done(0, 0);
        assert_eq!(test.saved_set(0, 0).unwrap().reps, 9);
    }

    #[test]
    fn a_change_that_cannot_be_stored_keeps_the_logged_values() {
        let mut test = Test::start(vec![exact(1)]);
        test.type_and_log(0, 0, "9");
        let id = test.id(0, 0);
        test.storage.fails.set(true);
        test.type_text(0, 0, Field::Reps, "8");
        assert_eq!(test.set(0, 0).reps, "9");
        test.log.set_rir(id, Some(0));
        test.done(0, 0);
        let set = test.set(0, 0);
        assert!(set.is_logged);
        assert_eq!((set.reps.as_str(), set.rir), ("9", Some(2)));
        assert_eq!(test.log.failure(), Some(Failure::Set(id)));
    }

    #[test]
    fn done_on_a_logged_set_makes_it_not_logged_and_current() {
        let mut test = Test::start(vec![exact(3)]);
        test.type_text(0, 0, Field::Weight, "95");
        test.done(0, 0);
        test.type_and_log(0, 1, "9");
        assert_eq!(test.current(), Some((0, 2)));

        assert_eq!(test.done(0, 0), None);
        assert_eq!(test.current(), Some((0, 0)));
        assert_eq!(test.saved_set(0, 0), None);
        let set = test.set(0, 0);
        // All values stay as if typed, also reps logged from the target.
        assert_eq!(
            (set.reps, set.weight, set.rir),
            ("10".into(), "95".into(), Some(2))
        );

        test.done(0, 1);
        assert_eq!(test.set(0, 1).reps, "9");
        // Now nothing is logged with 95 kg.
        assert_eq!(test.weights(0), ["95", "95", "100"]);
    }

    #[test]
    fn reps_in_a_range_stay_typed_when_a_set_is_no_longer_logged() {
        let mut test = Test::start(vec![range(1)]);
        test.type_and_log(0, 0, "8");
        test.done(0, 0);
        assert_eq!(test.set(0, 0).reps, "8");
    }

    #[test]
    fn emptying_reps_logged_from_the_target_brings_the_target_back() {
        let mut test = Test::start(vec![exact(1)]);
        test.done(0, 0);
        test.type_text(0, 0, Field::Weight, "90");
        assert_eq!(test.set(0, 0).reps, "10");
        test.type_text(0, 0, Field::Reps, "");
        assert!(test.set(0, 0).can_log);
        test.done(0, 0);
        assert_eq!(test.saved_set(0, 0).unwrap().reps, 10);
    }

    #[test]
    fn values_logged_empty_do_not_go_back_to_the_plan() {
        let mut test = Test::start(vec![exact(1)]);
        test.type_text(0, 0, Field::Weight, "");
        test.log.set_rir(test.id(0, 0), None);
        test.done(0, 0);
        test.done(0, 0);
        let set = test.set(0, 0);
        assert!(!set.is_logged);
        assert_eq!((set.weight.as_str(), set.rir), ("", None));
    }

    #[test]
    fn a_logged_set_that_cannot_be_changed_does_not_become_current() {
        let mut test = Test::start(vec![exact(2)]);
        test.done(0, 0);
        test.storage.fails.set(true);
        test.done(0, 0);
        assert_eq!(test.current(), Some((0, 1)));
    }

    // Current set and folding

    #[test]
    fn the_first_set_is_current_and_only_its_exercise_open() {
        let test = Test::start(vec![exact(2), exact(2)]);
        assert_eq!(test.current(), Some((0, 0)));
        assert_eq!(test.open(), [true, false]);
    }

    #[test]
    fn logging_goes_to_the_first_set_not_logged_from_that_exercise_on() {
        let mut test = Test::start(vec![exact(2), exact(2), exact(2)]);
        test.done(1, 1);
        assert_eq!(test.current(), Some((1, 0)));
        assert_eq!(test.open(), [true, true, false]);
        test.done(1, 0);
        assert_eq!(test.current(), Some((2, 0)));
        assert_eq!(test.open(), [true, false, true]);
        test.done(2, 0);
        test.done(2, 1);
        assert_eq!(test.current(), Some((0, 0)));
        assert_eq!(test.open(), [true, false, false]);
        test.done(0, 0);
        test.done(0, 1);
        assert_eq!(test.current(), None);
        assert_eq!(test.open(), [false; 3]);
    }

    #[test]
    fn logging_the_last_exercise_continues_from_the_top() {
        let mut test = Test::start(vec![exact(1), exact(1), exact(1)]);
        test.done(2, 0);
        assert_eq!(test.current(), Some((0, 0)));
    }

    #[test]
    fn moving_to_a_folded_exercise_opens_it() {
        let mut test = Test::start(vec![exact(1), exact(1)]);
        let (first, second) = (test.exercise(0).id, test.exercise(1).id);
        test.log.toggle_fold(second);
        test.log.toggle_fold(first);
        assert_eq!(test.open(), [false, true]);
        test.done(1, 0);
        assert_eq!(test.open(), [true, false]);
    }

    #[test]
    fn reps_are_typed_next_only_in_the_same_exercise() {
        let mut test = Test::start(vec![range(3), range(1), exact(2)]);
        test.type_text(0, 0, Field::Reps, "9");
        assert_eq!(test.done(0, 0), Some(Field::Reps));
        test.type_text(0, 1, Field::Reps, "9");
        // Nothing is missing if it was typed before.
        test.type_text(0, 2, Field::Reps, "9");
        assert_eq!(test.done(0, 1), None);
        assert_eq!(test.done(0, 2), None);
        assert_eq!(test.current(), Some((1, 0)));
        test.type_text(1, 0, Field::Reps, "9");
        assert_eq!(test.done(1, 0), None);
        assert_eq!(test.done(2, 0), None);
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
        assert_eq!(test.saved_set(0, 1), None);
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

    // Adding and deleting

    #[test]
    fn an_added_set_becomes_current_only_when_nothing_is_waiting() {
        let mut test = Test::start(vec![exact(1), exact(1)]);
        test.add_set(1);
        assert!(test.is_stored());
        assert_eq!(test.current(), Some((0, 0)));
        test.done(0, 0);
        // The current set is logged.
        test.log.select(test.id(0, 0));
        test.add_set(0);
        assert_eq!(test.current(), Some((0, 1)));

        let mut test = Test::start(vec![exact(1)]);
        test.done(0, 0);
        assert_eq!(test.current(), None);
        test.add_set(0);
        assert_eq!(test.current(), Some((0, 1)));
        assert_eq!(test.open(), [true]);
    }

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
        test.add_set(0);
        assert_eq!(test.set(0, 0).number, 1);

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
            test.type_text(0, 0, Field::Weight, "95");
            test.log.set_rir(test.id(0, 0), Some(0));
            test.type_and_log(0, 0, "9");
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

        // A logged set never does.
        test.done(0, 0);
        test.log.delete_set(test.id(0, 0));
        test.log.undo_delete();
        assert_eq!(test.current(), None);
    }

    #[test]
    fn a_restored_exercise_is_open_as_before_or_if_it_gets_the_current_set() {
        let mut test = Test::start(vec![exact(1), exact(2)]);
        let first = test.exercise(0).id;
        test.log.toggle_fold(first);
        test.delete_exercise(0);
        test.log.undo_delete();
        assert_eq!(test.open(), [false, true]);

        // Folded when deleted, and nothing else to do.
        test.log.toggle_fold(first);
        test.done(1, 0);
        test.done(1, 1);
        test.log.select(test.id(1, 0));
        test.log.toggle_fold(first);
        test.delete_exercise(0);
        let Some(ExerciseRow::Removed { name, .. }) =
            test.log.workout().unwrap().exercises.into_iter().next()
        else {
            panic!("the deleted exercise does not show");
        };
        assert_eq!(name.as_deref(), Some("Bench press"));
        test.log.undo_delete();
        assert_eq!(test.current(), Some((0, 0)));
        assert!(test.exercise(0).is_open);
    }

    #[test]
    fn undo_restores_an_exercise_in_its_place_with_its_values() {
        let mut test = Test::start(vec![exact(1), exact(3), exact(1)]);
        let id = test.exercise(1).id;
        test.log.toggle_fold(id);
        test.type_and_log(1, 0, "9");
        test.type_text(1, 1, Field::Reps, "7");
        test.done(0, 0);
        test.done(2, 0);
        assert_eq!(test.current(), Some((1, 1)));
        let before = test.exercise(1);

        test.log.delete_exercise(id, false);
        test.log.confirm();
        assert_eq!(test.current(), None);
        let rows = test.log.workout().unwrap().exercises;
        let removed = rows
            .iter()
            .position(|row| matches!(row, ExerciseRow::Removed { .. }));
        assert_eq!((removed, rows.len()), (Some(1), 3));

        // Open as it was, with the first set that is not logged as current.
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
        let actions: [fn(&mut Test); 5] = [
            |test| test.type_and_log(0, 1, "9"),
            |test| assert_eq!(test.done(0, 0), None),
            |test| test.type_text(0, 0, Field::Reps, "8"),
            |test| test.add_set(0),
            |test| test.log.delete_set(test.id(0, 1)),
        ];
        for action in actions {
            let mut test = Test::start(vec![exact(4)]);
            test.done(0, 0);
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
    fn an_exercise_with_logged_sets_is_deleted_after_asking() {
        let mut test = Test::start(vec![exact(3), exact(1)]);
        test.done(0, 0);
        test.done(0, 1);
        let id = test.exercise(0).id;
        let question = Question::DeleteExercise {
            id,
            name: Some("Bench press".into()),
            logged: 2,
            repeats: false,
        };
        test.log.delete_exercise(id, false);
        assert_eq!(test.log.question(), Some(&question));
        test.log.cancel();
        assert_eq!(test.log.question(), None);
        assert_eq!(test.count(), 2);

        test.log.delete_exercise(id, false);
        test.log.confirm();
        assert_eq!(test.log.question(), None);
        assert_eq!(test.count(), 1);
        assert!(test.is_stored());
        test.log.undo_delete();
        assert_eq!(test.saved_set(0, 1), logged(10, Some(100_000), Some(2)));
        // Without logged sets it does not ask.
        test.delete_exercise(1);
        assert_eq!(test.log.question(), None);
        assert_eq!(test.count(), 1);
    }

    #[test]
    fn adding_deleting_and_undoing_that_cannot_be_stored_change_nothing() {
        let mut test = Test::start(vec![exact(2), exact(1)]);
        test.log.delete_set(test.id(0, 1));
        let before = test.log.workout();
        let (set, exercise) = (test.id(0, 0), test.exercise(1).id);
        test.storage.fails.set(true);

        test.log.undo_delete();
        assert_eq!(test.log.failure(), Some(Failure::Undo));
        test.log.add_set(exercise);
        assert_eq!(test.log.failure(), Some(Failure::AddSet(exercise)));
        test.log.delete_set(set);
        assert_eq!(test.log.failure(), Some(Failure::Set(set)));
        test.log.delete_exercise(exercise, false);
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

    // Finishing and discarding

    #[test]
    fn a_finished_workout_has_the_times_it_started_and_finished() {
        let mut test = Test::start(vec![exact(1)]);
        test.log.saved.open.as_mut().unwrap().started_at = 1_700_000_000;
        test.done(0, 0);
        let before = now();
        test.log.finish();
        let finished = &test.storage.saved.borrow().finished[0];
        assert_eq!(finished.workout.started_at, 1_700_000_000);
        assert!((before..=now()).contains(&finished.finished_at));
    }

    #[test]
    fn earlier_finished_workouts_are_kept_oldest_first() {
        let mut test = Test::start(vec![exact(1)]);
        let mut finished = Vec::new();
        for _ in 0..2 {
            finished.push(test.saved_open().id);
            test.done(0, 0);
            test.log.finish();
            test.log.start(&plan(vec![exact(1)]), |_| None);
        }
        let saved = |test: &Test| -> Vec<Uuid> {
            assert!(test.is_stored());
            let saved = test.storage.saved.borrow();
            saved.finished.iter().map(|f| f.workout.id).collect()
        };
        assert_eq!(saved(&test), finished);

        test.done(0, 0);
        test.storage.fails.set(true);
        test.log.finish();
        assert_eq!(test.log.failure(), Some(Failure::Finish));
        assert_eq!(saved(&test), finished);

        test.storage.fails.set(false);
        test.log.discard();
        test.log.confirm();
        assert_eq!(saved(&test), finished);
    }

    #[test]
    fn finishing_asks_only_about_sets_that_are_not_logged() {
        let mut test = Test::start(vec![exact(2), range(2), exact(1)]);
        let started = test.saved_open();
        assert!(!test.log.workout().unwrap().can_finish);
        test.log.finish();
        assert_eq!(test.log.question(), None);
        assert!(test.log.workout().is_some());

        test.type_and_log(1, 1, "11");
        test.type_text(1, 0, Field::Reps, "12");
        test.add_set(1);
        let view = test.log.workout().unwrap();
        assert!(view.can_finish && !view.all_logged);
        test.log.finish();
        let question = Question::Finish { not_logged: 5 };
        assert_eq!(test.log.question(), Some(&question));
        test.log.cancel();
        assert!(test.log.workout().is_some());

        test.log.finish();
        let before = now();
        test.log.confirm();
        assert_eq!(test.log.workout(), None);
        assert_eq!(finished(&test), Some("Finished Push day"));
        assert!(test.is_stored());

        let saved = test.storage.saved.borrow();
        let [finished] = saved.finished.as_slice() else {
            panic!("one workout should be finished");
        };
        assert!((before..=now()).contains(&finished.finished_at));
        let workout = &finished.workout;
        assert_eq!((workout.id, &workout.plan), (started.id, &started.plan));
        // Only the logged set is left.
        assert_eq!(workout.exercises.len(), 1);
        assert_eq!(workout.exercises[0].planned_id, started.plan[1].id);
        let [set] = workout.exercises[0].sets.as_slice() else {
            panic!("one set should be logged");
        };
        assert_eq!(set.planned_set, Some(1));
        assert_eq!(set.logged, logged(11, Some(20_000), None));
    }

    #[test]
    fn finishing_with_all_sets_logged_does_not_ask() {
        let mut test = Test::start(vec![exact(1)]);
        test.done(0, 0);
        assert!(test.log.workout().unwrap().all_logged);
        test.log.finish();
        assert_eq!(test.log.question(), None);
        assert_eq!(test.log.workout(), None);

        // Finished workouts are kept, and the message goes with the next start.
        test.log.start(&plan(vec![exact(1)]), |_| None);
        assert_eq!(finished(&test), None);
        test.done(0, 0);
        test.log.finish();
        assert_eq!(test.storage.saved.borrow().finished.len(), 2);
    }

    #[test]
    fn finishing_that_cannot_be_stored_keeps_the_workout_open() {
        let mut test = Test::start(vec![exact(2)]);
        test.done(0, 0);
        test.type_text(0, 1, Field::Reps, "9");
        let before = test.log.workout();
        test.log.finish();
        test.storage.fails.set(true);
        test.log.confirm();
        assert_eq!(test.log.question(), None);
        assert_eq!(test.log.failure(), Some(Failure::Finish));
        assert_eq!(test.log.workout(), before);
        assert_eq!(finished(&test), None);

        test.storage.fails.set(false);
        test.log.finish();
        test.log.confirm();
        assert_eq!(test.storage.saved.borrow().finished.len(), 1);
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
    fn discarding_asks_only_with_logged_sets_and_keeps_nothing() {
        let mut test = Test::start(vec![exact(2)]);
        test.log.discard();
        assert_eq!(test.log.workout(), None);
        assert_eq!(*test.storage.saved.borrow(), LoggedWorkouts::default());

        let mut test = Test::start(vec![exact(2)]);
        test.done(0, 0);
        test.log.discard();
        assert_eq!(test.log.question(), Some(&Question::Discard { logged: 1 }));
        test.log.cancel();
        assert!(test.log.workout().is_some());
        test.log.discard();
        test.storage.fails.set(true);
        test.log.confirm();
        assert_eq!(test.log.failure(), Some(Failure::Discard));
        assert!(test.log.workout().is_some());
        test.storage.fails.set(false);
        test.log.discard();
        test.log.confirm();
        assert_eq!(*test.storage.saved.borrow(), LoggedWorkouts::default());
        assert_eq!(finished(&test), None);
    }

    // In a mesocycle

    #[test]
    fn a_set_of_a_mesocycle_needs_a_rir() {
        let mut test = Test::start_in_mesocycle(vec![range(2), exact(1)]);
        let set = test.set(0, 0);
        assert!(set.needs_rir && !set.can_log && !set.shows_rir_error);
        test.log.select(test.id(1, 0));
        // Missing reps and a wrong weight come first, without that message.
        assert_eq!(test.done(0, 0), Some(Field::Reps));
        assert!(!test.set(0, 0).shows_rir_error);
        test.type_text(0, 0, Field::Reps, "9");
        test.type_text(0, 0, Field::Weight, ",");
        assert_eq!(test.done(0, 0), Some(Field::Weight));
        assert!(!test.set(0, 0).shows_rir_error);
        test.type_text(0, 0, Field::Weight, "");
        assert_eq!(test.done(0, 0), None);
        assert_eq!(test.saved_set(0, 0), None);
        assert_eq!(test.current(), Some((0, 0)));
        assert_eq!(test.log.rir_choices(), None);
        assert!(test.set(0, 0).shows_rir_error && !test.set(0, 1).shows_rir_error);
        // It goes when something else is missing at the next Done.
        test.type_text(0, 0, Field::Reps, "");
        assert_eq!(test.done(0, 0), Some(Field::Reps));
        assert!(!test.set(0, 0).shows_rir_error);
        test.type_text(0, 0, Field::Reps, "9");
        // The weight stays optional.
        test.log.set_rir(test.id(0, 0), Some(0));
        assert!(test.set(0, 0).can_log && !test.set(0, 0).shows_rir_error);
        test.done(0, 0);
        assert_eq!(test.saved_set(0, 0), logged(9, None, Some(0)));

        // The planned one is filled in.
        test.done(1, 0);
        assert_eq!(test.saved_set(1, 0).unwrap().rir, Some(2));
        // Also for an added set, unless there is none above it.
        test.log.delete_set(test.id(1, 0));
        test.add_set(1);
        test.type_text(1, 0, Field::Reps, "9");
        assert!(!test.set(1, 0).can_log);
    }

    #[test]
    fn a_set_in_the_deload_needs_a_rir_too() {
        let mut test = Test::start_in_mesocycle(vec![range(1)]);
        let open = test.log.saved.open.as_mut().unwrap();
        open.mesocycle.as_mut().unwrap().period = Period::Deload;
        test.type_text(0, 0, Field::Reps, "9");
        test.done(0, 0);
        assert_eq!(test.saved_set(0, 0), None);
        assert!(test.set(0, 0).shows_rir_error);
    }

    #[test]
    fn a_missing_rir_is_forgotten_when_deleting() {
        let mut test = Test::start_in_mesocycle(vec![range(2)]);
        test.type_text(0, 0, Field::Reps, "9");
        let deletions: [fn(&mut Test); 2] = [
            |test| test.log.delete_set(test.id(0, 0)),
            |test| test.delete_exercise(0),
        ];
        for delete in deletions {
            test.done(0, 0);
            assert!(test.set(0, 0).shows_rir_error);
            delete(&mut test);
            test.log.undo_delete();
            assert!(!test.set(0, 0).shows_rir_error);
            // What was typed is back.
            assert_eq!(test.set(0, 0).reps, "9");
        }
    }

    #[test]
    fn deleting_an_exercise_asks_whether_to_delete_it_next_time_too() {
        let mut test = Test::start_in_mesocycle(vec![exact(1), exact(1), exact(1)]);
        let deleted = |test: &Test| test.saved_open().mesocycle.unwrap().deleted;
        let removed = |test: &Test| {
            let rows = test.log.workout().unwrap().exercises.into_iter();
            let mut removed = rows.filter_map(|row| match row {
                ExerciseRow::Removed { for_the_rest, .. } => Some(for_the_rest),
                ExerciseRow::Exercise(_) => None,
            });
            removed.next()
        };
        test.done(0, 0);
        let id = test.exercise(0).id;
        let name = Some("Bench press".into());
        let next_time = Question::DeleteNextTime { id, name };

        // Back closes either question without deleting.
        test.log.delete_exercise(id, true);
        test.log.cancel();
        test.log.delete_exercise(id, true);
        test.log.confirm();
        assert_eq!(test.log.question(), Some(&next_time));
        test.log.cancel();
        assert_eq!((test.log.question(), test.count()), (None, 3));
        // So does the safe answer to the first one.
        test.log.delete_exercise(id, true);
        test.log.decline();
        assert_eq!((test.log.question(), test.count()), (None, 3));

        test.log.delete_exercise(id, true);
        test.log.confirm();
        test.log.decline();
        assert_eq!((test.log.question(), test.count()), (None, 2));
        assert_eq!((deleted(&test), removed(&test)), (vec![], Some(false)));
        test.log.undo_delete();

        test.log.delete_exercise(id, true);
        test.log.confirm();
        test.log.confirm();
        assert_eq!(test.count(), 2);
        assert_eq!((deleted(&test), removed(&test)), (vec![id], Some(true)));
        test.log.undo_delete();
        assert_eq!((deleted(&test), test.count()), (vec![], 3));

        // Without logged sets, only the second question.
        let second = test.exercise(1).id;
        test.log.delete_exercise(second, true);
        assert!(matches!(
            test.log.question(),
            Some(Question::DeleteNextTime { .. })
        ));
        test.storage.fails.set(true);
        test.log.confirm();
        assert_eq!(test.log.failure(), Some(Failure::DeleteExercise(second)));
        assert_eq!((deleted(&test), test.count()), (vec![], 3));
        // Neither if it doesn't come again.
        test.storage.fails.set(false);
        test.log.delete_exercise(second, false);
        assert_eq!((test.log.question(), test.count()), (None, 2));
        assert!(deleted(&test).is_empty());
    }

    #[test]
    fn undo_only_takes_back_the_exercise_deleted_last() {
        let mut test = Test::start_in_mesocycle(vec![exact(1), exact(1), exact(1)]);
        let ids = [test.exercise(1).id, test.exercise(2).id];
        for id in ids {
            test.log.delete_exercise(id, true);
            test.log.confirm();
        }
        let deleted = |test: &Test| test.saved_open().mesocycle.unwrap().deleted;
        assert_eq!(deleted(&test), ids);
        test.log.undo_delete();
        assert_eq!(deleted(&test), [ids[0]]);
    }

    // Coming back after the app was closed

    #[test]
    fn after_closing_the_app_only_typed_values_are_gone() {
        let mut test = Test::start(vec![exact(3), exact(2)]);
        test.type_and_log(0, 0, "9");
        test.log.delete_set(test.id(0, 1));
        test.add_set(1);
        test.type_text(0, 1, Field::Reps, "7");
        let ids = [test.id(0, 0), test.id(0, 1), test.id(1, 2)];

        test.reopen();
        assert_eq!([test.id(0, 0), test.id(0, 1), test.id(1, 2)], ids);
        assert_eq!(test.set(0, 0).reps, "9");
        assert_eq!(test.set(0, 1).reps, "");
        assert!(!test.exercise(0).sets.contains(&SetRow::Removed(2)));

        // A set that was logged before it was changed has its targets again.
        test.type_text(0, 0, Field::Weight, "90");
        test.reopen();
        let set = test.set(0, 0);
        assert!(!set.is_logged);
        assert_eq!((set.reps, set.weight), ("".into(), "100".into()));
    }

    #[test]
    fn after_closing_the_app_the_current_set_follows_the_one_logged_last() {
        let mut test = Test::start(vec![exact(2), exact(2), exact(2)]);
        test.done(2, 0);
        test.done(1, 0);
        test.reopen();
        assert_eq!(test.current(), Some((1, 1)));
        assert_eq!(test.open(), [false, true, false]);

        // The set logged last is no longer logged.
        test.done(1, 0);
        test.reopen();
        assert_eq!(test.current(), Some((0, 0)));
        assert_eq!(test.open(), [true, false, false]);

        // Or it is deleted.
        test.done(2, 1);
        test.log.delete_set(test.id(2, 1));
        test.reopen();
        assert_eq!(test.current(), Some((0, 0)));

        // Or it is the last of all.
        let mut test = Test::start(vec![exact(1)]);
        test.done(0, 0);
        test.reopen();
        assert_eq!(test.current(), None);
        assert_eq!(test.open(), [false]);
    }
}
