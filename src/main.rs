use std::path::Path;

use dioxus::prelude::*;

#[path = "../features/create-exercises/mod.rs"]
mod create_exercises;
#[path = "../features/create-workouts/mod.rs"]
mod create_workouts;
#[path = "../shared/mod.rs"]
mod shared;

use create_exercises::{CreateExerciseScreen, core::Exercises, use_exercises_provider};
use create_workouts::{CreateWorkoutScreen, core::Workouts, use_workouts_provider};
use shared::{
    app_data::app_data_dir,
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

#[component]
fn App() -> Element {
    use_exercises_provider(|| Exercises::load(exercises_file(&app_data_dir())));
    use_workouts_provider(|| Workouts::load(workouts_file(&app_data_dir())));
    let mut tab = use_signal(|| Tab::Exercises);

    rsx! {
        SharedStyle {}
        TabBar { tab,
            match tab() {
                Tab::Exercises => rsx! {
                    CreateExerciseScreen {}
                },
                Tab::Workouts => rsx! {
                    CreateWorkoutScreen { on_create_exercise: move |_| tab.set(Tab::Exercises) }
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
    fn exercises_and_workouts_have_their_own_file() {
        let dir = TestDir::new();
        exercises_file(&dir.path("")).write("exercises").unwrap();
        workouts_file(&dir.path("")).write("workouts").unwrap();
        for name in ["exercises", "workouts"] {
            let file = JsonFile::new(dir.path(&format!("{name}.json")));
            assert_eq!(file.read::<String>().unwrap(), name);
        }
    }
}
