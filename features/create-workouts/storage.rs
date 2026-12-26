//! Keeps workouts in a JSON file.

use std::io;

use super::core::WorkoutStorage;
use crate::shared::{data_model::Workout, json_file::JsonFile};

impl WorkoutStorage for JsonFile {
    fn load(&self) -> io::Result<Vec<Workout>> {
        self.read()
    }

    fn save(&self, workouts: &[Workout]) -> io::Result<()> {
        self.write(workouts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::{data_model::RepTarget, json_file::test_dir::TestDir};

    /// Fails if a change to the data model would lose people's workouts.
    #[test]
    fn reads_files_from_the_first_version() {
        let dir = TestDir::new();
        let storage = dir.file(
            "workouts.json",
            r#"[{
                "id": "67e55044-10b1-426f-9247-bb680e5fe0c8",
                "name": "Push day",
                "exercises": [{
                    "id": "0d1c5c39-2f0a-4b7e-9f64-3a4b6b1f6c11",
                    "exercise_id": "8abf140f-538e-4d56-8439-f9abc79739eb",
                    "sets": [
                        {"count": 3, "reps": {"Range": {"lowest": 3, "highest": 6}}, "weight_grams": 100000, "rir": 2},
                        {"count": 1, "reps": {"Exact": 10}, "weight_grams": null, "rir": null},
                        {"count": 2, "reps": "Amrap", "weight_grams": null, "rir": null}
                    ]
                }]
            }]"#,
        );
        let workouts = storage.load().unwrap();
        assert_eq!(workouts[0].name, "Push day");
        let sets = &workouts[0].exercises[0].sets;
        let range = RepTarget::Range {
            lowest: 3,
            highest: 6,
        };
        assert_eq!(sets[0].reps, range);
        assert_eq!(sets[0].count, 3);
        assert_eq!(sets[0].weight_grams, Some(100_000));
        assert_eq!(sets[0].rir, Some(2));
        assert_eq!(sets[1].reps, RepTarget::Exact(10));
        assert_eq!(sets[1].weight_grams, None);
        assert_eq!(sets[1].rir, None);
        assert_eq!(sets[2].reps, RepTarget::Amrap);

        storage.save(&workouts).unwrap();
        assert_eq!(storage.load().unwrap(), workouts);
    }
}
