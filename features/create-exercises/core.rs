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
            list: loaded.unwrap_or_default(),
            storage: Box::new(storage),
        }
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn newest_first(&self) -> impl Iterator<Item = &Exercise> {
        self.list.iter().rev()
    }
}

/// The state of the create exercise form, for one visit to the screen.
#[derive(Debug, Default)]
pub struct ExerciseForm {
    name: String,
    muscle_group: Option<MuscleGroup>,
    equipment: Option<EquipmentType>,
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
    }

    pub fn set_muscle_group(&mut self, muscle_group: Option<MuscleGroup>) {
        self.muscle_group = muscle_group;
    }

    pub fn set_equipment(&mut self, equipment: Option<EquipmentType>) {
        self.equipment = equipment;
    }

    pub fn can_save(&self) -> bool {
        self.to_exercise().is_some()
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

    fn filled_form(name: &str) -> ExerciseForm {
        let mut form = ExerciseForm::default();
        form.set_name(name.into());
        form.set_muscle_group(Some(MuscleGroup::Chest));
        form.set_equipment(Some(EquipmentType::Barbell));
        form
    }

    #[test]
    fn every_field_is_required() {
        let blank_name = filled_form("  ");
        let mut no_muscle = filled_form("Bench press");
        no_muscle.set_muscle_group(None);
        let mut no_equipment = filled_form("Bench press");
        no_equipment.set_equipment(None);

        for mut form in [blank_name, no_muscle, no_equipment] {
            assert!(!form.can_save());
        }
    }

    #[test]
    fn starts_empty_when_loading_fails() {
        let storage = FakeStorage::default();
        storage.fails.set(true);
        let exercises = Exercises::load(storage);
        assert!(exercises.is_empty());
    }
}
