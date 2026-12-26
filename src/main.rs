use dioxus::prelude::*;

#[path = "../features/create-exercises/mod.rs"]
mod create_exercises;
#[path = "../features/create-workouts/mod.rs"]
mod create_workouts;
#[path = "../shared/mod.rs"]
mod shared;

use create_exercises::{CreateExerciseScreen, core::Exercises, use_exercises_provider};
use shared::{app_data::app_data_dir, json_file::JsonFile, ui::SharedStyle};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_exercises_provider(|| {
        Exercises::load(JsonFile::new(app_data_dir().join("exercises.json")))
    });

    rsx! {
        SharedStyle {}
        CreateExerciseScreen {}
    }
}
