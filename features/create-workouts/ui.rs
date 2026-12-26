//! Renders the create workout screen. State and rules are in `core`.

use dioxus::prelude::*;

use super::core::{WorkoutForm, Workouts};

/// Call once in the root component, so the form stays filled in when leaving
/// the screen. `load` runs when the app starts.
pub fn use_workouts_provider(load: impl FnOnce() -> Workouts) {
    use_context_provider(|| Signal::new(load()));
    use_context_provider(|| Signal::new(WorkoutForm::default()));
}

#[component]
pub fn CreateWorkoutScreen() -> Element {
    rsx! {
        style { {include_str!("style.css")} }
        div { class: "create-workout",
            main { class: "content",
                h1 { "Create workout" }
            }
        }
    }
}
