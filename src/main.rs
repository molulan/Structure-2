use dioxus::prelude::*;

#[path = "../features/create-exercises/mod.rs"]
mod create_exercises;
#[path = "../shared/mod.rs"]
mod shared;

use create_exercises::{
    CreateExerciseScreen, core::Exercises, storage::JsonFile, use_exercises_provider,
};
use shared::app_data::app_data_dir;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_exercises_provider(|| {
        Exercises::load(JsonFile::new(app_data_dir().join("exercises.json")))
    });

    rsx! {
        CreateExerciseScreen {}
    }
}
