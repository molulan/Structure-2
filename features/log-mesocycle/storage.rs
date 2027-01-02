//! Keeps started mesocycles in a JSON file.

use std::io;

use super::core::StartedMesocycleStorage;
use crate::shared::{data_model::StartedMesocycle, json_file::JsonFile};

impl StartedMesocycleStorage for JsonFile {
    fn load(&self) -> io::Result<Vec<StartedMesocycle>> {
        self.read()
    }

    fn save(&self, mesocycles: &[StartedMesocycle]) -> io::Result<()> {
        self.write(mesocycles)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::json_file::test_dir::TestDir;

    /// Fails if a change to the data model would lose people's mesocycles.
    #[test]
    fn reads_files_from_the_first_version() {
        let dir = TestDir::new();
        let json = r#"[{
            "id": "67e55044-10b1-426f-9247-bb680e5fe0c8",
            "mesocycle_id": "0d1c5c39-2f0a-4b7e-9f64-3a4b6b1f6c11",
            "name": "Strength block",
            "started_at": 1767225600,
            "ended_at": null,
            "microcycles": 7,
            "deload": true,
            "deload_after": 6,
            "days": [
                {"Workout": {
                    "id": "0d1c5c39-2f0a-4b7e-9f64-3a4b6b1f6c12",
                    "name": "Workout 1",
                    "exercises": [{
                        "id": "8abf140f-538e-4d56-8439-f9abc79739eb",
                        "exercise_id": "a3bb189e-8bf9-4888-9912-ace4e6543002",
                        "name": "Dip",
                        "sets": [{"count": 3, "reps": "Amrap", "weight_grams": null, "rir": 2}]
                    }]
                }},
                {"Rest": "0d1c5c39-2f0a-4b7e-9f64-3a4b6b1f6c13"}
            ],
            "skipped": [
                {"period": {"Microcycle": 2}, "workout_id": "0d1c5c39-2f0a-4b7e-9f64-3a4b6b1f6c12"},
                {"period": "Deload", "workout_id": "0d1c5c39-2f0a-4b7e-9f64-3a4b6b1f6c12"}
            ]
        }]"#;
        let storage = dir.file("started-mesocycles.json", json);
        let mesocycles = storage.load().unwrap();
        // Every value is still there, under the same name.
        let json: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(serde_json::to_value(&mesocycles).unwrap(), json);

        storage.save(&mesocycles).unwrap();
        assert_eq!(storage.load().unwrap(), mesocycles);
    }
}
