//! State and rules for creating exercises. Must not depend on a UI framework.

use std::io;

use uuid::Uuid;

use crate::shared::data_model::{EquipmentType, Exercise, MuscleGroup};

/// Where exercises are kept between app starts.
pub trait ExerciseStorage {
    /// Returns an empty list if nothing was saved yet. After an error, `save`
    /// must not destroy the data that could not be read.
    fn load(&self) -> io::Result<Vec<Exercise>>;

    /// Replaces everything saved before. After an error, the previous data
    /// must still be there.
    fn save(&self, exercises: &[Exercise]) -> io::Result<()>;
}

/// All exercises, oldest first. Always matches what is in storage.
pub struct Exercises {
    list: Vec<Exercise>,
    load_failed: bool,
    storage: Box<dyn ExerciseStorage>,
}

impl Exercises {
    /// Starts empty if the saved exercises cannot be read.
    pub fn load(storage: impl ExerciseStorage + 'static) -> Self {
        let loaded = storage.load();
        if let Err(error) = &loaded {
            tracing::error!("Could not load exercises: {error}");
        }
        Self {
            load_failed: loaded.is_err(),
            list: loaded.unwrap_or_default(),
            storage: Box::new(storage),
        }
    }

    /// Whether exercises saved earlier are missing because they could not be read.
    pub fn load_failed(&self) -> bool {
        self.load_failed
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn all(&self) -> &[Exercise] {
        &self.list
    }

    /// The exercise with that `id`, if it is known.
    pub fn get(&self, id: Uuid) -> Option<&Exercise> {
        self.list.iter().find(|exercise| exercise.id == id)
    }

    pub fn newest_first(&self) -> impl Iterator<Item = &Exercise> {
        self.list.iter().rev()
    }

    /// Adds the exercise only if it could be stored.
    fn add(&mut self, exercise: Exercise) -> io::Result<()> {
        self.list.push(exercise);
        let result = self.storage.save(&self.list);
        if result.is_err() {
            self.list.pop();
        }
        result
    }
}

/// The result of the last save, to show until a field is changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveResult {
    /// Holds the name of the exercise.
    Saved(String),
    Failed,
}

/// The state of the create exercise form, for one visit to the screen.
#[derive(Debug, Default)]
pub struct ExerciseForm {
    name: String,
    muscle_group: Option<MuscleGroup>,
    equipment: Option<EquipmentType>,
    save_result: Option<SaveResult>,
    new_exercise: Option<Uuid>,
}

impl ExerciseForm {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn muscle_group(&self) -> Option<MuscleGroup> {
        self.muscle_group
    }

    pub fn equipment(&self) -> Option<EquipmentType> {
        self.equipment
    }

    pub fn set_name(&mut self, name: String) {
        self.name = name;
        self.save_result = None;
    }

    pub fn set_muscle_group(&mut self, muscle_group: Option<MuscleGroup>) {
        self.muscle_group = muscle_group;
        self.save_result = None;
    }

    pub fn set_equipment(&mut self, equipment: Option<EquipmentType>) {
        self.equipment = equipment;
        self.save_result = None;
    }

    pub fn can_save(&self) -> bool {
        self.to_exercise().is_some()
    }

    /// Adds the exercise to `exercises` and clears the fields. Keeps the fields
    /// if storing fails. Does nothing while a field is missing.
    pub fn save(&mut self, exercises: &mut Exercises) {
        let Some(exercise) = self.to_exercise() else {
            return;
        };
        let (id, name) = (exercise.id, exercise.name.clone());
        if let Err(error) = exercises.add(exercise) {
            tracing::error!("Could not save exercise: {error}");
            self.save_result = Some(SaveResult::Failed);
            return;
        }
        *self = Self {
            save_result: Some(SaveResult::Saved(name)),
            new_exercise: Some(id),
            ..Self::default()
        };
    }

    pub fn save_result(&self) -> Option<&SaveResult> {
        self.save_result.as_ref()
    }

    /// The id of the exercise saved last.
    pub fn new_exercise(&self) -> Option<Uuid> {
        self.new_exercise
    }

    /// The exercise to save, or `None` while a field is missing.
    fn to_exercise(&self) -> Option<Exercise> {
        let name = self.name.trim();
        if name.is_empty() {
            return None;
        }
        Some(Exercise {
            id: Uuid::new_v4(),
            name: name.to_string(),
            primary_muscle_group: self.muscle_group?,
            equipment_type: self.equipment?,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };

    use super::*;

    #[derive(Clone, Default)]
    struct FakeStorage {
        saved: Rc<RefCell<Vec<Exercise>>>,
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

    impl ExerciseStorage for FakeStorage {
        fn load(&self) -> io::Result<Vec<Exercise>> {
            self.check()?;
            Ok(self.saved.borrow().clone())
        }

        fn save(&self, exercises: &[Exercise]) -> io::Result<()> {
            self.check()?;
            *self.saved.borrow_mut() = exercises.to_vec();
            Ok(())
        }
    }

    fn no_exercises() -> Exercises {
        Exercises::load(FakeStorage::default())
    }

    fn names(exercises: &Exercises) -> Vec<&str> {
        exercises.newest_first().map(|e| e.name.as_str()).collect()
    }

    fn saved(name: &str) -> SaveResult {
        SaveResult::Saved(name.into())
    }

    fn filled_form(name: &str) -> ExerciseForm {
        let mut form = ExerciseForm::default();
        form.set_name(name.into());
        form.set_muscle_group(Some(MuscleGroup::Chest));
        form.set_equipment(Some(EquipmentType::Barbell));
        form
    }

    #[test]
    fn saving_adds_the_exercise_with_a_trimmed_name() {
        let mut exercises = no_exercises();
        filled_form("  Bench press ").save(&mut exercises);
        assert_eq!(exercises.len(), 1);
        let exercise = &exercises.list[0];
        assert_eq!(exercise.name, "Bench press");
        assert_eq!(exercise.primary_muscle_group, MuscleGroup::Chest);
        assert_eq!(exercise.equipment_type, EquipmentType::Barbell);
        assert_eq!(exercises.get(exercise.id), Some(exercise));
        assert_eq!(exercises.get(Uuid::new_v4()), None);
    }

    #[test]
    fn every_field_is_required() {
        let blank_name = filled_form("  ");
        let mut no_muscle = filled_form("Bench press");
        no_muscle.set_muscle_group(None);
        let mut no_equipment = filled_form("Bench press");
        no_equipment.set_equipment(None);

        for mut form in [blank_name, no_muscle, no_equipment] {
            let mut exercises = no_exercises();
            assert!(!form.can_save());
            form.save(&mut exercises);
            assert_eq!(form.save_result(), None);
            assert!(exercises.is_empty());
        }
    }

    #[test]
    fn saving_clears_the_fields() {
        let mut form = filled_form("Bench press");
        assert!(form.can_save());
        form.save(&mut no_exercises());
        assert_eq!(form.name(), "");
        assert_eq!(form.muscle_group(), None);
        assert_eq!(form.equipment(), None);
        assert!(!form.can_save());
    }

    #[test]
    fn changing_any_field_hides_the_result_but_not_the_highlight() {
        let changes: [fn(&mut ExerciseForm); 3] = [
            |form| form.set_name("R".into()),
            |form| form.set_muscle_group(Some(MuscleGroup::Back)),
            |form| form.set_equipment(Some(EquipmentType::Cable)),
        ];
        for change in changes {
            let storage = FakeStorage::default();
            let mut exercises = Exercises::load(storage.clone());
            let mut form = filled_form("Bench press");
            assert_eq!(form.save_result(), None);
            form.save(&mut exercises);
            assert_eq!(form.save_result(), Some(&saved("Bench press")));
            change(&mut form);
            assert_eq!(form.save_result(), None);
            assert_eq!(form.new_exercise(), Some(exercises.list[0].id));

            storage.fails.set(true);
            let mut form = filled_form("Row");
            form.save(&mut exercises);
            assert_eq!(form.save_result(), Some(&SaveResult::Failed));
            change(&mut form);
            assert_eq!(form.save_result(), None);
        }
    }

    #[test]
    fn saved_exercises_are_loaded_again_newest_first() {
        let storage = FakeStorage::default();
        let mut exercises = Exercises::load(storage.clone());
        filled_form("First").save(&mut exercises);
        filled_form("Second").save(&mut exercises);

        let loaded = Exercises::load(storage);
        assert_eq!(names(&loaded), ["Second", "First"]);
        assert_eq!(loaded.list, exercises.list);
        assert_ne!(loaded.list[0].id, loaded.list[1].id);
    }

    #[test]
    fn a_failed_save_keeps_the_form_and_adds_nothing() {
        let storage = FakeStorage::default();
        let mut exercises = Exercises::load(storage.clone());
        let mut form = filled_form("Bench press");

        storage.fails.set(true);
        form.save(&mut exercises);
        assert!(exercises.is_empty());
        assert_eq!(form.name(), "Bench press");
        assert!(form.can_save());
        assert_eq!(form.save_result(), Some(&SaveResult::Failed));

        storage.fails.set(false);
        form.save(&mut exercises);
        assert_eq!(form.save_result(), Some(&saved("Bench press")));
        assert_eq!(names(&exercises), ["Bench press"]);
    }

    #[test]
    fn starts_empty_when_loading_fails() {
        let storage = FakeStorage::default();
        assert!(!Exercises::load(storage.clone()).load_failed());

        storage.fails.set(true);
        let mut exercises = Exercises::load(storage.clone());
        assert!(exercises.is_empty());
        assert!(exercises.load_failed());

        // The ones saved earlier are still missing.
        storage.fails.set(false);
        filled_form("Bench press").save(&mut exercises);
        assert_eq!(names(&exercises), ["Bench press"]);
        assert!(exercises.load_failed());
    }
}
