//! Renders the log a workout screen. State and rules are in `core`.

mod start;

use dioxus::prelude::*;

use self::start::StartPage;
use super::core::{Failure, WorkoutLog, WorkoutView};
use crate::shared::ui::ErrorMessage;

/// Call once in the root component. `load` runs when the app starts.
pub fn use_workout_log_provider(load: impl FnOnce() -> WorkoutLog) {
    use_context_provider(|| Signal::new(load()));
}

/// What only matters to the interface.
#[derive(Clone, Copy)]
struct Screen {
    log: Signal<WorkoutLog>,
}

/// `on_create_workout` should open the screen to create workouts.
#[component]
pub fn LogWorkoutScreen(on_create_workout: EventHandler) -> Element {
    let log = use_context::<Signal<WorkoutLog>>();
    use_context_provider(|| Screen { log });

    let state = log.read();
    rsx! {
        style { {include_str!("style.css")} }
        div { class: "log-workout",
            main {
                match state.workout() {
                    Some(workout) => rsx! {
                        OpenWorkout { workout }
                    },
                    None => rsx! {
                        StartPage { on_create_workout }
                    },
                }
            }
        }
    }
}

#[component]
fn OpenWorkout(workout: WorkoutView) -> Element {
    let Screen { mut log } = use_context();
    let failure = log.read().failure();

    rsx! {
        h1 { "{workout.name}" }
        button {
            r#type: "button",
            class: "discard",
            onclick: move |_| {
                log.write().discard();
                scroll_to_top_when_closed(log);
            },
            "Discard workout"
        }
        FailureMessage {
            shows: failure == Some(Failure::Discard),
            text: "Couldn’t discard this workout. Try again.",
        }
    }
}

/// A message below what was tapped that could not be stored. Shows in one place
/// at a time.
#[component]
fn FailureMessage(shows: bool, text: &'static str) -> Element {
    rsx! {
        div { role: "status",
            if shows {
                div {
                    id: "failure",
                    class: "error-message",
                    onmounted: |_| scroll_into_view("failure"),
                    ErrorMessage { text }
                }
            }
        }
    }
}

/// Scrolls no further than needed.
fn scroll_into_view(id: &str) {
    document::eval(&format!(
        "document.getElementById({id:?})?.scrollIntoView({{ block: 'nearest', behavior: 'smooth' }});"
    ));
}

/// Discarding closes the workout, unless it fails.
fn scroll_to_top_when_closed(log: Signal<WorkoutLog>) {
    if log.peek().workout().is_none() {
        scroll_to_top();
    }
}

fn scroll_to_top() {
    document::eval("scrollTo(0, 0)");
}
