use std::path::Path;

use dioxus::prelude::*;

#[path = "../features/create-exercises/mod.rs"]
mod create_exercises;
#[path = "../features/create-workouts/mod.rs"]
mod create_workouts;
#[path = "../features/log-workout/mod.rs"]
mod log_workout;
#[path = "../features/plan-mesocycle/mod.rs"]
mod plan_mesocycle;
#[path = "../shared/mod.rs"]
mod shared;

use create_exercises::{CreateExerciseScreen, core::Exercises, use_exercises_provider};
use create_workouts::{CreateWorkoutScreen, core::Workouts, use_workouts_provider};
use log_workout::{LogWorkoutScreen, core::WorkoutLog, use_workout_log_provider};
use plan_mesocycle::{MesocycleFiles, PlanScreen, core::Planner, use_planner_provider};
use shared::{
    app_data::app_data_dir,
    back::use_back_provider,
    json_file::JsonFile,
    tab_bar::{Tab, TabBar},
    ui::SharedStyle,
};

fn main() {
    dioxus::launch(App);
}

fn exercises_file(dir: &Path) -> JsonFile {
    JsonFile::new(dir.join("exercises.json"))
}

fn workouts_file(dir: &Path) -> JsonFile {
    JsonFile::new(dir.join("workouts.json"))
}

fn logged_workouts_file(dir: &Path) -> JsonFile {
    JsonFile::new(dir.join("logged-workouts.json"))
}

fn mesocycle_files(dir: &Path) -> MesocycleFiles {
    MesocycleFiles {
        library: JsonFile::new(dir.join("mesocycles.json")),
        unfinished: JsonFile::new(dir.join("unfinished-mesocycle.json")),
    }
}

#[component]
fn App() -> Element {
    use_back_provider();
    use_exercises_provider(|| Exercises::load(exercises_file(&app_data_dir())));
    use_workouts_provider(|| Workouts::load(workouts_file(&app_data_dir())));
    use_workout_log_provider(|| WorkoutLog::load(logged_workouts_file(&app_data_dir())));
    use_planner_provider(|| Planner::load(mesocycle_files(&app_data_dir())));
    let mut tab = use_signal(|| Tab::Log);

    rsx! {
        SharedStyle {}
        TabBar { tab,
            match tab() {
                Tab::Log => rsx! {
                    LogWorkoutScreen { on_create_workout: move |_| tab.set(Tab::Workouts) }
                },
                Tab::Plan => rsx! {
                    PlanScreen {}
                },
                Tab::Workouts => rsx! {
                    CreateWorkoutScreen {}
                },
                Tab::Exercises => rsx! {
                    CreateExerciseScreen {}
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::json_file::test_dir::TestDir;

    /// The names must also stay the same, or saved data is no longer found.
    #[test]
    fn everything_has_its_own_file() {
        let dir = TestDir::new();
        exercises_file(&dir.path("")).write("exercises").unwrap();
        workouts_file(&dir.path("")).write("workouts").unwrap();
        let logged_workouts = logged_workouts_file(&dir.path(""));
        logged_workouts.write("logged-workouts").unwrap();
        let mesocycles = mesocycle_files(&dir.path(""));
        mesocycles.library.write("mesocycles").unwrap();
        let unfinished = mesocycles.unfinished;
        unfinished.write("unfinished-mesocycle").unwrap();
        for name in [
            "exercises",
            "workouts",
            "logged-workouts",
            "mesocycles",
            "unfinished-mesocycle",
        ] {
            let file = JsonFile::new(dir.path(&format!("{name}.json")));
            assert_eq!(file.read::<String>().unwrap(), name);
        }
    }
}
