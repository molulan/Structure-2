//! State and rules for creating workouts. Must not depend on a UI framework.

mod exercise_picker;
mod set_editor;
mod set_text;

use std::io;

use uuid::Uuid;

pub use self::{
    exercise_picker::ExercisePicker,
    set_editor::{Field, GroupDraft, RepTargetKind, SetEditor},
    set_text::{describe, describe_aloud},
};
use crate::shared::data_model::{Exercise, SetGroup, Workout, WorkoutExercise};

/// Where workouts are kept between app starts.
pub trait WorkoutStorage {
    /// Returns an empty list if nothing was saved yet. After an error, `save`
    /// must not destroy the data that could not be read.
    fn load(&self) -> io::Result<Vec<Workout>>;

    /// Replaces everything saved before. After an error, the previous data
    /// must still be there.
    fn save(&self, workouts: &[Workout]) -> io::Result<()>;
}

/// All workouts, oldest first. Always matches what is in storage.
pub struct Workouts {
    list: Vec<Workout>,
    load_failed: bool,
    storage: Box<dyn WorkoutStorage>,
}

impl Workouts {
    /// Starts empty if the saved workouts cannot be read.
    pub fn load(storage: impl WorkoutStorage + 'static) -> Self {
        let loaded = storage.load();
        if let Err(error) = &loaded {
            tracing::error!("Could not load workouts: {error}");
        }
        Self {
            load_failed: loaded.is_err(),
            list: loaded.unwrap_or_default(),
            storage: Box::new(storage),
        }
    }

    /// Whether workouts saved earlier are missing because they could not be read.
    pub fn load_failed(&self) -> bool {
        self.load_failed
    }

    pub fn newest_first(&self) -> impl Iterator<Item = &Workout> {
        self.list.iter().rev()
    }

    /// Adds the workout only if it could be stored.
    fn add(&mut self, workout: Workout) -> io::Result<()> {
        self.list.push(workout);
        let result = self.storage.save(&self.list);
        if result.is_err() {
            self.list.pop();
        }
        result
    }
}

/// The result of the last save, to show until the form is changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveResult {
    /// Holds the name of the workout.
    Saved(String),
    Failed,
}

/// An exercise in the form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Differs from the id of the exercise, which can be in the form twice.
    pub id: Uuid,
    pub exercise: Exercise,
    /// Empty until the user adds sets. Always complete after that.
    pub sets: Vec<SetGroup>,
}

/// Something that was removed, and the place to put it back.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Removed<T> {
    index: usize,
    item: T,
}

impl<T> Removed<T> {
    fn take_from(list: &mut Vec<T>, index: usize) -> Self {
        Self {
            index,
            item: list.remove(index),
        }
    }

    fn put_back(self, list: &mut Vec<T>) {
        list.insert(self.index, self.item);
    }
}

/// An item of a list to show, or what was removed last in its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row<'a, T> {
    pub item: &'a T,
    pub removed: bool,
}

fn rows<'a, T>(list: &'a [T], removed: Option<&'a Removed<T>>) -> Vec<Row<'a, T>> {
    let shown = list.iter().map(|item| Row {
        item,
        removed: false,
    });
    let mut rows: Vec<_> = shown.collect();
    if let Some(Removed { index, item }) = removed {
        let removed = true;
        rows.insert(*index, Row { item, removed });
    }
    rows
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
}

/// The state of the create workout form.
#[derive(Debug, Default)]
pub struct WorkoutForm {
    name: String,
    entries: Vec<Entry>,
    removed: Option<Removed<Entry>>,
    reordering: bool,
    last_moved: Option<Uuid>,
    save_result: Option<SaveResult>,
}

impl WorkoutForm {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn set_name(&mut self, name: String) {
        self.name = name;
        self.changed();
    }

    /// Adds the exercises to the end, without sets.
    pub fn add_exercises(&mut self, exercises: Vec<Exercise>) {
        if exercises.is_empty() {
            return;
        }
        self.entries
            .extend(exercises.into_iter().map(|exercise| Entry {
                id: Uuid::new_v4(),
                exercise,
                sets: Vec::new(),
            }));
        self.changed();
    }

    pub fn set_sets(&mut self, entry: Uuid, sets: Vec<SetGroup>) {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == entry)
            && entry.sets != sets
        {
            entry.sets = sets;
            self.changed();
        }
    }

    pub fn remove(&mut self, entry: Uuid) {
        if let Some(index) = self.position(entry) {
            self.changed();
            self.removed = Some(Removed::take_from(&mut self.entries, index));
        }
    }

    /// The exercises, with the one removed last while that can be undone.
    pub fn rows(&self) -> Vec<Row<'_, Entry>> {
        rows(&self.entries, self.removed.as_ref())
    }

    pub fn undo_remove(&mut self) {
        if let Some(removed) = self.removed.take() {
            removed.put_back(&mut self.entries);
            self.changed();
        }
    }

    pub fn can_reorder(&self) -> bool {
        self.entries.len() > 1
    }

    pub fn reordering(&self) -> bool {
        self.reordering
    }

    pub fn set_reordering(&mut self, reordering: bool) {
        self.reordering = reordering && self.can_reorder();
        self.last_moved = None;
    }

    pub fn can_move(&self, entry: Uuid, direction: Direction) -> bool {
        self.destination(entry, direction).is_some()
    }

    pub fn move_entry(&mut self, entry: Uuid, direction: Direction) {
        if let Some((from, to)) = self.destination(entry, direction) {
            self.entries.swap(from, to);
            self.changed();
            self.last_moved = Some(entry);
        }
    }

    /// The exercise moved last since reordering started.
    pub fn last_moved(&self) -> Option<Uuid> {
        self.last_moved
    }

    /// Whether there is anything to discard.
    pub fn can_discard(&self) -> bool {
        !self.name.is_empty() || !self.entries.is_empty()
    }

    pub fn discard(&mut self) {
        *self = Self::default();
    }

    pub fn can_save(&self) -> bool {
        !self.name.trim().is_empty()
            && !self.entries.is_empty()
            && self.entries.iter().all(|entry| !entry.sets.is_empty())
    }

    /// Adds the workout to `workouts` and empties the form. Keeps the form if
    /// storing fails. Does nothing while something is missing.
    pub fn save(&mut self, workouts: &mut Workouts) {
        if !self.can_save() {
            return;
        }
        let name = self.name.trim().to_string();
        let result = workouts.add(Workout {
            id: Uuid::new_v4(),
            name: name.clone(),
            exercises: self.entries.iter().map(to_workout_exercise).collect(),
        });
        if let Err(error) = result {
            tracing::error!("Could not save workout: {error}");
            self.save_result = Some(SaveResult::Failed);
            return;
        }
        *self = Self {
            save_result: Some(SaveResult::Saved(name)),
            ..Self::default()
        };
    }

    pub fn save_result(&self) -> Option<&SaveResult> {
        self.save_result.as_ref()
    }

    /// Hides what only shows until the next change.
    fn changed(&mut self) {
        self.removed = None;
        self.save_result = None;
    }

    fn position(&self, entry: Uuid) -> Option<usize> {
        self.entries.iter().position(|e| e.id == entry)
    }

    /// The current and next index, or `None` at the end of the list.
    fn destination(&self, entry: Uuid, direction: Direction) -> Option<(usize, usize)> {
        let from = self.position(entry)?;
        let to = match direction {
            Direction::Up => from.checked_sub(1)?,
            Direction::Down => from + 1,
        };
        (to < self.entries.len()).then_some((from, to))
    }
}

fn to_workout_exercise(entry: &Entry) -> WorkoutExercise {
    WorkoutExercise {
        id: entry.id,
        exercise_id: entry.exercise.id,
        sets: entry.sets.clone(),
    }
}

#[cfg(test)]
mod tests {
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };

    use super::*;
    use crate::shared::data_model::{EquipmentType, MuscleGroup, RepTarget};

    #[derive(Clone, Default)]
    struct FakeStorage {
        saved: Rc<RefCell<Vec<Workout>>>,
        fails: Rc<Cell<bool>>,
    }

    impl FakeStorage {
        fn check(&self) -> io::Result<()> {
            if self.fails.get() {
                return Err(io::Error::other("storage failed"));
            }
            Ok(())
        }
    }

    impl WorkoutStorage for FakeStorage {
        fn load(&self) -> io::Result<Vec<Workout>> {
            self.check()?;
            Ok(self.saved.borrow().clone())
        }

        fn save(&self, workouts: &[Workout]) -> io::Result<()> {
            self.check()?;
            *self.saved.borrow_mut() = workouts.to_vec();
            Ok(())
        }
    }

    fn exercise(name: &str) -> Exercise {
        Exercise {
            id: Uuid::new_v4(),
            name: name.into(),
            primary_muscle_group: MuscleGroup::Chest,
            equipment_type: EquipmentType::Barbell,
        }
    }

    fn sets(count: u8) -> Vec<SetGroup> {
        vec![SetGroup {
            count,
            reps: RepTarget::Exact(10),
            weight_grams: None,
            rir: None,
        }]
    }

    /// A form that can be saved.
    fn filled_form(name: &str, exercises: &[&str]) -> WorkoutForm {
        let mut form = WorkoutForm::default();
        form.set_name(name.into());
        form.add_exercises(exercises.iter().map(|name| exercise(name)).collect());
        for index in 0..form.entries.len() {
            form.set_sets(form.entries[index].id, sets(3));
        }
        form
    }

    fn names(form: &WorkoutForm) -> Vec<&str> {
        let names = form.entries().iter().map(|e| e.exercise.name.as_str());
        names.collect()
    }

    #[test]
    fn saving_stores_the_workout_and_empties_the_form() {
        let storage = FakeStorage::default();
        let mut workouts = Workouts::load(storage.clone());
        let mut form = filled_form("  Push day ", &["Bench press", "Push-up"]);
        form.set_reordering(true);
        let entries = form.entries.clone();
        assert!(form.can_save());
        form.save(&mut workouts);

        assert_eq!(
            form.save_result(),
            Some(&SaveResult::Saved("Push day".into()))
        );
        assert_eq!(form.name(), "");
        assert!(form.entries().is_empty());
        assert!(!form.reordering());
        assert!(!form.can_save());
        assert!(!form.can_discard());

        let saved = storage.saved.borrow();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].name, "Push day");
        let expected = entries.iter().map(|entry| WorkoutExercise {
            id: entry.id,
            exercise_id: entry.exercise.id,
            sets: sets(3),
        });
        assert_eq!(saved[0].exercises, expected.collect::<Vec<_>>());
        assert_eq!(saved[0].exercises.len(), 2);
    }

    #[test]
    fn the_name_is_only_trimmed_when_saving() {
        let mut form = WorkoutForm::default();
        form.set_name(" Push ".into());
        assert_eq!(form.name(), " Push ");
    }

    #[test]
    fn a_name_an_exercise_and_all_sets_are_required() {
        let no_exercises = filled_form("Push day", &[]);
        let blank_name = filled_form("  ", &["Bench press"]);
        let mut no_sets = filled_form("Push day", &["Bench press"]);
        no_sets.add_exercises(vec![exercise("Push-up")]);

        for mut form in [no_exercises, blank_name, no_sets] {
            let storage = FakeStorage::default();
            assert!(!form.can_save());
            form.save(&mut Workouts::load(storage.clone()));
            assert_eq!(form.save_result(), None);
            assert!(storage.saved.borrow().is_empty());
        }
    }

    #[test]
    fn saved_workouts_are_kept_when_adding_more() {
        let storage = FakeStorage::default();
        filled_form("Push day", &["Bench press"]).save(&mut Workouts::load(storage.clone()));
        filled_form("Pull day", &["Seated row"]).save(&mut Workouts::load(storage.clone()));

        let saved = storage.saved.borrow();
        assert_eq!(saved[0].name, "Push day");
        assert_eq!(saved[1].name, "Pull day");
        assert_ne!(saved[0].id, saved[1].id);
    }

    #[test]
    fn a_failed_save_keeps_the_form_and_adds_nothing() {
        let storage = FakeStorage::default();
        let mut workouts = Workouts::load(storage.clone());
        let mut form = filled_form("Push day", &["Bench press"]);
        let entries = form.entries.clone();

        storage.fails.set(true);
        form.save(&mut workouts);
        assert_eq!(form.save_result(), Some(&SaveResult::Failed));
        assert_eq!(form.name(), "Push day");
        assert_eq!(form.entries, entries);
        assert!(form.can_save());
        assert!(workouts.list.is_empty());

        storage.fails.set(false);
        form.save(&mut workouts);
        assert_eq!(workouts.list.len(), 1);
    }

    #[test]
    fn a_failed_save_keeps_undo() {
        let storage = FakeStorage::default();
        let mut workouts = Workouts::load(storage.clone());
        let mut form = filled_form("Push day", &["Bench press", "Push-up"]);
        form.remove(form.entries[0].id);

        storage.fails.set(true);
        form.save(&mut workouts);
        assert_eq!(form.save_result(), Some(&SaveResult::Failed));
        form.undo_remove();
        assert_eq!(names(&form), ["Bench press", "Push-up"]);

        form.remove(form.entries[0].id);
        storage.fails.set(false);
        form.save(&mut workouts);
        assert!(form.rows().is_empty());
    }

    #[test]
    fn starts_empty_when_loading_fails() {
        let storage = FakeStorage::default();
        assert!(!Workouts::load(storage.clone()).load_failed());
        storage.fails.set(true);
        let mut workouts = Workouts::load(storage.clone());
        assert!(workouts.load_failed());
        assert_eq!(workouts.newest_first().count(), 0);

        // The ones saved earlier are still missing.
        storage.fails.set(false);
        filled_form("Push day", &["Bench press"]).save(&mut workouts);
        assert!(workouts.load_failed());
        assert_eq!(workouts.newest_first().count(), 1);
    }

    #[test]
    fn lists_the_newest_workout_first() {
        let mut workouts = Workouts::load(FakeStorage::default());
        for name in ["Push day", "Pull day"] {
            filled_form(name, &["Bench press"]).save(&mut workouts);
        }
        let names: Vec<_> = workouts.newest_first().map(|w| w.name.as_str()).collect();
        assert_eq!(names, ["Pull day", "Push day"]);
    }

    #[test]
    fn every_change_hides_the_save_result_and_undo() {
        let changes: [fn(&mut WorkoutForm); 5] = [
            |form| form.set_name("Pull day".into()),
            |form| form.add_exercises(vec![exercise("Seated row")]),
            |form| form.set_sets(form.entries[0].id, sets(5)),
            |form| form.move_entry(form.entries[0].id, Direction::Down),
            |form| form.discard(),
        ];
        for change in changes {
            let mut form = filled_form("Push day", &["Bench press", "Push-up", "Dip"]);
            form.remove(form.entries[2].id);
            form.save_result = Some(SaveResult::Failed);
            change(&mut form);
            assert_eq!(form.save_result(), None);
            assert_eq!(form.removed, None);
        }
    }

    #[test]
    fn removing_and_undoing_hide_the_save_result() {
        let mut form = filled_form("Push day", &["Bench press", "Push-up"]);
        form.save_result = Some(SaveResult::Failed);
        form.remove(form.entries[0].id);
        assert_eq!(form.save_result(), None);

        form.save_result = Some(SaveResult::Failed);
        form.undo_remove();
        assert_eq!(form.save_result(), None);
    }

    #[test]
    fn looking_without_changing_keeps_the_save_result_and_undo() {
        let mut form = filled_form("Push day", &["Bench press", "Push-up", "Dip"]);
        form.remove(form.entries[2].id);
        form.save_result = Some(SaveResult::Failed);

        form.set_sets(form.entries[0].id, sets(3));
        form.add_exercises(Vec::new());
        form.set_reordering(true);
        form.set_reordering(false);
        assert!(form.save_result().is_some());
        assert!(form.removed.is_some());
    }

    #[test]
    fn the_same_exercise_can_be_added_again_with_its_own_sets() {
        let bench_press = exercise("Bench press");
        let mut form = WorkoutForm::default();
        form.add_exercises(vec![bench_press.clone()]);
        form.add_exercises(vec![exercise("Push-up"), bench_press]);
        assert_eq!(names(&form), ["Bench press", "Push-up", "Bench press"]);
        assert!(form.entries.iter().all(|entry| entry.sets.is_empty()));
        assert_ne!(form.entries[0].id, form.entries[2].id);

        form.set_sets(form.entries[2].id, sets(3));
        assert!(form.entries[0].sets.is_empty());
        assert_eq!(form.entries[2].sets, sets(3));
    }

    #[test]
    fn undo_restores_the_exercise_in_its_place_with_its_sets() {
        let mut form = filled_form("Push day", &["Bench press", "Push-up", "Dip"]);
        let entries = form.entries.clone();
        for index in 0..3 {
            form.remove(entries[index].id);
            assert_eq!(form.entries.len(), 2);
            let rows = form.rows();
            let shown: Vec<_> = rows.iter().map(|row| row.item).collect();
            assert_eq!(shown, entries.iter().collect::<Vec<_>>());
            let removed = rows.iter().position(|row| row.removed);
            assert_eq!(removed, Some(index));
            assert_eq!(rows.iter().filter(|row| row.removed).count(), 1);

            form.undo_remove();
            assert_eq!(form.entries, entries);
            assert!(form.rows().iter().all(|row| !row.removed));
        }
    }

    #[test]
    fn only_the_last_removal_can_be_undone() {
        let mut form = filled_form("Push day", &["Bench press", "Push-up", "Dip"]);
        form.remove(form.entries[0].id);
        form.remove(form.entries[0].id);
        form.undo_remove();
        form.undo_remove();
        assert_eq!(names(&form), ["Push-up", "Dip"]);
    }

    #[test]
    fn reordering_moves_one_place_and_stops_at_the_ends() {
        let mut form = filled_form("Push day", &["Bench press", "Push-up", "Dip"]);
        let dip = form.entries[2].id;
        form.set_reordering(true);
        assert_eq!(form.last_moved(), None);
        assert!(!form.can_move(dip, Direction::Down));

        form.move_entry(dip, Direction::Down);
        assert_eq!(form.last_moved(), None);
        form.move_entry(dip, Direction::Up);
        assert_eq!(names(&form), ["Bench press", "Dip", "Push-up"]);
        assert_eq!(form.last_moved(), Some(dip));
        form.move_entry(dip, Direction::Up);
        assert_eq!(names(&form), ["Dip", "Bench press", "Push-up"]);
        assert!(!form.can_move(dip, Direction::Up));
        form.move_entry(dip, Direction::Down);
        assert_eq!(names(&form), ["Bench press", "Dip", "Push-up"]);

        form.set_reordering(false);
        assert_eq!(form.last_moved(), None);
    }

    #[test]
    fn reordering_needs_two_exercises() {
        let mut form = filled_form("Push day", &["Bench press"]);
        form.set_reordering(true);
        assert!(!form.reordering());
        form.add_exercises(vec![exercise("Push-up")]);
        form.set_reordering(true);
        assert!(form.reordering());
    }

    #[test]
    fn there_is_something_to_discard_after_adding_a_name_or_exercise() {
        let mut form = WorkoutForm::default();
        assert!(!form.can_discard());
        form.set_name("Push day".into());
        assert!(form.can_discard());
        form.discard();
        assert!(!form.can_discard());
        form.add_exercises(vec![exercise("Push-up")]);
        assert!(form.can_discard());
    }

    #[test]
    fn discarding_empties_the_form_and_stops_reordering() {
        let mut form = filled_form("Push day", &["Bench press", "Push-up"]);
        form.set_reordering(true);
        form.discard();
        assert_eq!(form.name(), "");
        assert!(form.rows().is_empty());
        assert!(!form.reordering());
    }
}
