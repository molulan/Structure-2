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

    /// Fails if a muscle group or equipment type is renamed or removed in the
    /// code, because saved exercises use these names.
    #[test]
    fn reads_every_saved_muscle_group_and_equipment_type() {
        let groups = [
            ("Chest", MuscleGroup::Chest),
            ("Back", MuscleGroup::Back),
            ("Shoulders", MuscleGroup::Shoulders),
            ("Biceps", MuscleGroup::Biceps),
            ("Triceps", MuscleGroup::Triceps),
            ("Quads", MuscleGroup::Quads),
            ("Hamstrings", MuscleGroup::Hamstrings),
            ("Glutes", MuscleGroup::Glutes),
            ("Calves", MuscleGroup::Calves),
            ("Core", MuscleGroup::Core),
        ];
        let equipment_types = [
            ("Barbell", EquipmentType::Barbell),
            ("Dumbbell", EquipmentType::Dumbbell),
            ("Kettlebell", EquipmentType::Kettlebell),
            ("Machine", EquipmentType::Machine),
            ("Cable", EquipmentType::Cable),
            ("Bodyweight", EquipmentType::Bodyweight),
            ("Other", EquipmentType::Other),
        ];
        // A new one belongs in the lists above.
        assert_eq!(groups.map(|(_, group)| group), MuscleGroup::ALL);
        assert_eq!(
            equipment_types.map(|(_, equipment)| equipment),
            EquipmentType::ALL
        );

        let dir = TestDir::new();
        let load = |group: &str, equipment: &str| {
            let json = format!(
                r#"[{{"id":"67e55044-10b1-426f-9247-bb680e5fe0c8","name":"Row","primary_muscle_group":"{group}","equipment_type":"{equipment}"}}]"#
            );
            dir.file("exercises.json", &json).load().unwrap().remove(0)
        };
        for (name, group) in groups {
            assert_eq!(load(name, "Barbell").primary_muscle_group, group);
        }
        for (name, equipment) in equipment_types {
            assert_eq!(load("Chest", name).equipment_type, equipment);
        }
    }
}
