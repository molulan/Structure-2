//! Keeps exercises in a JSON file.

use std::{
    fs::{self, File},
    io::{self, Write},
    path::PathBuf,
};

use super::core::ExerciseStorage;
use crate::shared::data_model::Exercise;

pub struct JsonFile {
    path: PathBuf,
}

impl JsonFile {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl ExerciseStorage for JsonFile {
    /// A file that cannot be read is renamed to `.unreadable`, so the next
    /// save does not overwrite it.
    fn load(&self) -> io::Result<Vec<Exercise>> {
        let result = match fs::read(&self.path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => Err(error),
            Ok(json) => serde_json::from_slice(&json).map_err(io::Error::from),
        };
        if result.is_err() {
            fs::rename(&self.path, self.path.with_extension("unreadable"))?;
        }
        result
    }

    /// Writes a second file and swaps it in, so a crash halfway cannot
    /// damage the saved exercises.
    fn save(&self, exercises: &[Exercise]) -> io::Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        let new_path = self.path.with_extension("new");
        let mut file = File::create(&new_path)?;
        file.write_all(&serde_json::to_vec(exercises)?)?;
        file.sync_all()?;
        fs::rename(&new_path, &self.path)
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::shared::data_model::{EquipmentType, MuscleGroup};

    /// A folder that does not exist yet and is removed after the test.
    struct TestDir(PathBuf);

    impl TestDir {
        fn new() -> Self {
            Self(std::env::temp_dir().join(format!("structure-{}", Uuid::new_v4())))
        }

        fn storage(&self) -> JsonFile {
            JsonFile::new(self.0.join("exercises.json"))
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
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

    #[test]
    fn is_empty_before_the_first_save() {
        assert_eq!(TestDir::new().storage().load().unwrap(), []);
    }

    #[test]
    fn loads_what_was_saved_last() {
        let dir = TestDir::new();
        let mut exercises = vec![exercise("Bench press")];
        dir.storage().save(&exercises).unwrap();
        exercises.push(exercise("Développé \"couché\" 🏋️"));
        dir.storage().save(&exercises).unwrap();
        assert_eq!(dir.storage().load().unwrap(), exercises);
    }

    /// Fails if a change to the data model would lose people's exercises.
    #[test]
    fn reads_files_from_the_first_version() {
        let dir = TestDir::new();
        fs::create_dir_all(&dir.0).unwrap();
        fs::write(
            dir.0.join("exercises.json"),
            r#"[{"id":"67e55044-10b1-426f-9247-bb680e5fe0c8","name":"Bench press","primary_muscle_group":"Chest","equipment_type":"Barbell"}]"#,
        )
        .unwrap();
        let exercises = dir.storage().load().unwrap();
        assert_eq!(exercises[0].name, "Bench press");
        assert_eq!(exercises[0].primary_muscle_group, MuscleGroup::Chest);
    }

    #[test]
    fn an_unreadable_file_is_kept() {
        let dir = TestDir::new();
        fs::create_dir_all(&dir.0).unwrap();
        fs::write(dir.0.join("exercises.json"), "not json").unwrap();

        assert!(dir.storage().load().is_err());
        dir.storage().save(&[exercise("Bench press")]).unwrap();

        assert_eq!(dir.storage().load().unwrap().len(), 1);
        let kept = fs::read_to_string(dir.0.join("exercises.unreadable")).unwrap();
        assert_eq!(kept, "not json");
    }
}
