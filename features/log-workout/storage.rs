//! Keeps logged workouts in a JSON file.

use std::io;

use super::core::LoggedWorkoutStorage;
use crate::shared::{data_model::LoggedWorkouts, json_file::JsonFile};

impl LoggedWorkoutStorage for JsonFile {
    fn load(&self) -> io::Result<LoggedWorkouts> {
        self.read()
    }

    fn save(&self, workouts: &LoggedWorkouts) -> io::Result<()> {
        self.write(workouts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::{
        data_model::{LoggedSet, RepTarget},
        json_file::test_dir::TestDir,
    };

    /// Fails if a change to the data model would lose what people logged.
    #[test]
    fn reads_files_from_the_first_version() {
        let dir = TestDir::new();
        let storage = dir.file(
            "logged-workouts.json",
            r#"{
                "open": {
                    "id": "67e55044-10b1-426f-9247-bb680e5fe0c8",
                    "workout_id": "0d1c5c39-2f0a-4b7e-9f64-3a4b6b1f6c11",
                    "name": "Push day",
                    "started_at": 1767225600,
                    "plan": [{
                        "id": "8abf140f-538e-4d56-8439-f9abc79739eb",
                        "exercise_id": "a3bb189e-8bf9-4888-9912-ace4e6543002",
                        "name": null,
                        "sets": [{"count": 1, "reps": "Amrap", "weight_grams": null, "rir": 2}]
                    }],
                    "exercises": [{
                        "planned_id": "8abf140f-538e-4d56-8439-f9abc79739eb",
                        "sets": [
                            {"id": "16fd2706-8baf-433b-82eb-8c7fada847da", "planned_set": 0, "logged": null},
                            {
                                "id": "6fa459ea-ee8a-4ca4-894e-db77e160355e",
                                "planned_set": null,
                                "logged": {"reps": 12, "weight_grams": 22500, "rir": 1}
                            }
                        ]
                    }],
                    "last_logged": "6fa459ea-ee8a-4ca4-894e-db77e160355e"
                },
                "finished": [{
                    "id": "7d444840-9dc0-41d1-b245-5ffdce74fad2",
                    "workout_id": "0d1c5c39-2f0a-4b7e-9f64-3a4b6b1f6c11",
                    "name": "Pull day",
                    "started_at": 1767000000,
                    "plan": [],
                    "exercises": [],
                    "last_logged": null,
                    "finished_at": 1767003600
                }]
            }"#,
        );
        let workouts = storage.load().unwrap();
        let open = workouts.open.as_ref().unwrap();
        assert_eq!(open.name, "Push day");
        assert_eq!(open.started_at, 1_767_225_600);
        assert_eq!(open.plan[0].name, None);
        assert_eq!(open.plan[0].sets[0].reps, RepTarget::Amrap);
        let sets = &open.exercises[0].sets;
        assert_eq!((sets[0].planned_set, sets[0].logged), (Some(0), None));
        // Added before the targets of added sets were stored.
        assert_eq!((sets[1].planned_set, &sets[1].added_target), (None, &None));
        let logged = LoggedSet {
            reps: 12,
            weight_grams: Some(22_500),
            rir: Some(1),
        };
        assert_eq!(sets[1].logged, Some(logged));
        assert_eq!(open.last_logged, Some(sets[1].id));
        // Logged before there were mesocycles.
        assert_eq!(open.mesocycle, None);
        assert_eq!(workouts.finished[0].workout.mesocycle, None);
        assert_eq!(workouts.finished[0].workout.name, "Pull day");
        assert_eq!(workouts.finished[0].finished_at, 1_767_003_600);

        storage.save(&workouts).unwrap();
        assert_eq!(storage.load().unwrap(), workouts);
    }

    #[test]
    fn reads_workouts_of_a_mesocycle_from_the_first_version() {
        let dir = TestDir::new();
        let json = r#"{
            "open": {
                "id": "67e55044-10b1-426f-9247-bb680e5fe0c8",
                "workout_id": "0d1c5c39-2f0a-4b7e-9f64-3a4b6b1f6c11",
                "name": "Push day",
                "started_at": 1767225600,
                "plan": [],
                "exercises": [{
                    "planned_id": "8abf140f-538e-4d56-8439-f9abc79739eb",
                    "sets": [{
                        "id": "16fd2706-8baf-433b-82eb-8c7fada847da",
                        "planned_set": null,
                        "added_target": {"count": 1, "reps": {"Exact": 8}, "weight_grams": 22500, "rir": 2},
                        "logged": null
                    }]
                }],
                "last_logged": null,
                "mesocycle": {
                    "id": "a3bb189e-8bf9-4888-9912-ace4e6543002",
                    "period": "Deload",
                    "deleted": ["8abf140f-538e-4d56-8439-f9abc79739ec"]
                }
            },
            "finished": [{
                "id": "7d444840-9dc0-41d1-b245-5ffdce74fad2",
                "workout_id": "0d1c5c39-2f0a-4b7e-9f64-3a4b6b1f6c11",
                "name": "Pull day",
                "started_at": 1767000000,
                "plan": [],
                "exercises": [],
                "last_logged": null,
                "mesocycle": {
                    "id": "a3bb189e-8bf9-4888-9912-ace4e6543002",
                    "period": {"Microcycle": 3},
                    "deleted": ["8abf140f-538e-4d56-8439-f9abc79739eb"]
                },
                "finished_at": 1767003600
            }]
        }"#;
        let storage = dir.file("logged-workouts.json", json);
        let workouts = storage.load().unwrap();
        // Every value is still there, under the same name.
        let json: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(serde_json::to_value(&workouts).unwrap(), json);

        storage.save(&workouts).unwrap();
        assert_eq!(storage.load().unwrap(), workouts);
    }
}
