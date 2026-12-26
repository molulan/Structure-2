//! State and rules for creating exercises. Must not depend on a UI framework.

use uuid::Uuid;

use crate::shared::data_model::{EquipmentType, Exercise, MuscleGroup};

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
    use super::*;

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
}
