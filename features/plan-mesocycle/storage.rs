//! Keeps the saved mesocycles and the unfinished one in a JSON file each.

use std::io;

use super::core::{MesocycleStorage, Unfinished};
use crate::shared::{data_model::Mesocycle, json_file::JsonFile};

pub struct MesocycleFiles {
    pub library: JsonFile,
    pub unfinished: JsonFile,
}

impl MesocycleStorage for MesocycleFiles {
    fn load_library(&self) -> io::Result<Vec<Mesocycle>> {
        self.library.read()
    }

    fn save_library(&self, mesocycles: &[Mesocycle]) -> io::Result<()> {
        self.library.write(mesocycles)
    }

    fn load_unfinished(&self) -> io::Result<Option<Unfinished>> {
        self.unfinished.read()
    }

    fn save_unfinished(&self, unfinished: Option<&Unfinished>) -> io::Result<()> {
        self.unfinished.write(&unfinished)
    }
}

#[cfg(test)]
mod tests {
    use serde::Serialize;

    use super::*;
    use crate::shared::{
        data_model::{Day, RepTarget},
        json_file::test_dir::TestDir,
    };

    const DAYS: &str = r#"[
        {"Workout": {
            "id": "0d1c5c39-2f0a-4b7e-9f64-3a4b6b1f6c11",
            "name": "",
            "exercises": [{
                "id": "0d1c5c39-2f0a-4b7e-9f64-3a4b6b1f6c12",
                "exercise_id": "8abf140f-538e-4d56-8439-f9abc79739eb",
                "sets": [{"count": 3, "reps": "Amrap", "weight_grams": null, "rir": 2}]
            }]
        }},
        {"Rest": "0d1c5c39-2f0a-4b7e-9f64-3a4b6b1f6c13"}
    ]"#;

    fn files(dir: &TestDir) -> MesocycleFiles {
        MesocycleFiles {
            library: JsonFile::new(dir.path("library.json")),
            unfinished: JsonFile::new(dir.path("unfinished.json")),
        }
    }

    fn check_days(days: &[Day]) {
        let [Day::Workout(workout), Day::Rest(_)] = days else {
            panic!("{days:?}");
        };
        let sets = &workout.exercises[0].sets[0];
        assert_eq!((sets.count, sets.reps), (3, RepTarget::Amrap));
        assert_eq!((sets.weight_grams, sets.rir), (None, Some(2)));
    }

    /// Every value must still be there after reading, under the same name.
    fn check_all_is_read(data: &impl Serialize, json: &str) {
        let json: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(serde_json::to_value(data).unwrap(), json);
    }

    /// Fails if a change to the data model would lose people's mesocycles.
    #[test]
    fn reads_saved_mesocycles_from_the_first_version() {
        let dir = TestDir::new();
        let json = format!(
            r#"[{{"id": "67e55044-10b1-426f-9247-bb680e5fe0c8", "name": "Strength block",
                "microcycles": 6, "deload": true, "days": {DAYS}}}]"#
        );
        dir.file("library.json", &json);
        let files = files(&dir);
        let library = files.load_library().unwrap();
        assert_eq!(library[0].name, "Strength block");
        assert_eq!((library[0].microcycles, library[0].deload), (6, true));
        check_days(&library[0].days);
        check_all_is_read(&library, &json);

        files.save_library(&library).unwrap();
        assert_eq!(files.load_library().unwrap(), library);
    }

    #[test]
    fn reads_an_unfinished_mesocycle_from_the_first_version() {
        let dir = TestDir::new();
        let json = format!(
            r#"{{"id": "67e55044-10b1-426f-9247-bb680e5fe0c8", "name": "Strength block",
                "microcycles": "6", "deload": false, "days": {DAYS}}}"#
        );
        dir.file("unfinished.json", &json);
        let files = files(&dir);
        let unfinished = files.load_unfinished().unwrap();
        check_days(&unfinished.as_ref().unwrap().days);
        check_all_is_read(&unfinished, &json);

        files.save_unfinished(None).unwrap();
        assert_eq!(files.load_unfinished().unwrap(), None);
        files.save_unfinished(unfinished.as_ref()).unwrap();
        assert_eq!(files.load_unfinished().unwrap(), unfinished);
    }

    #[test]
    fn neither_file_is_loaded_if_it_cannot_be_read() {
        let dir = TestDir::new();
        dir.file("library.json", "not json");
        dir.file("unfinished.json", "not json");
        let files = files(&dir);
        assert!(files.load_library().is_err());
        assert!(files.load_unfinished().is_err());
    }
}
