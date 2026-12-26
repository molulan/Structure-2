//! Keeps exercises in a JSON file.

use std::io;

use super::core::ExerciseStorage;
use crate::shared::{data_model::Exercise, json_file::JsonFile};

impl ExerciseStorage for JsonFile {
    fn load(&self) -> io::Result<Vec<Exercise>> {
        self.read()
    }

    fn save(&self, exercises: &[Exercise]) -> io::Result<()> {
        self.write(exercises)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::{
        data_model::{EquipmentType, MuscleGroup},
        json_file::test_dir::TestDir,
    };

    /// Fails if a change to the data model would lose people's exercises.
    #[test]
    fn reads_files_from_the_first_version() {
        let dir = TestDir::new();
        let storage = dir.file(
            "exercises.json",
            r#"[{"id":"67e55044-10b1-426f-9247-bb680e5fe0c8","name":"Bench press","primary_muscle_group":"Chest","equipment_type":"Barbell"}]"#,
        );
        let exercises = storage.load().unwrap();
        assert_eq!(exercises[0].name, "Bench press");
        assert_eq!(exercises[0].primary_muscle_group, MuscleGroup::Chest);
        assert_eq!(exercises[0].equipment_type, EquipmentType::Barbell);

        storage.save(&exercises).unwrap();
        assert_eq!(storage.load().unwrap(), exercises);
    }
}
