//! An exercise of the open workout, open or folded.

use dioxus::prelude::*;

use super::{FailureMessage, NOT_SAVED, Screen, Swipe};
use crate::log_workout::core::{ExerciseView, Failure, exercise_name};

#[component]
pub fn ExerciseCard(exercise: ExerciseView) -> Element {
    let Screen {
        mut log,
        mut swiped,
    } = use_context();
    let id = exercise.id;
    let name = exercise_name(exercise.name.as_deref());
    let failure = log.read().failure();

    rsx! {
        Swipe {
            id,
            name: name.clone(),
            on_delete: move |_| {
                swiped.set(None);
                log.write().delete_exercise(id);
            },
            h2 {
                button {
                    r#type: "button",
                    class: "header",
                    "aria-expanded": if exercise.is_open { "true" } else { "false" },
                    onclick: move |_| log.write().toggle_fold(id),
                    svg { class: "chevron", view_box: "0 0 16 16", "aria-hidden": "true",
                        path { d: if exercise.is_open { "M3 5.5l5 5 5-5" } else { "M5.5 3l5 5-5 5" } }
                    }
                    span { class: "text",
                        span { class: "name", {name} }
                        if exercise.is_open {
                            span { class: "count", {exercise.count()} }
                        } else {
                            for line in exercise.summary() {
                                span { class: "detail",
                                    if let Some(aloud) = line.aloud {
                                        span { "aria-hidden": "true", {line.shown} }
                                        span { class: "visually-hidden", {aloud} }
                                    } else {
                                        {line.shown}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        FailureMessage {
            shows: failure == Some(Failure::DeleteExercise(id)),
            text: NOT_SAVED,
        }
    }
}
