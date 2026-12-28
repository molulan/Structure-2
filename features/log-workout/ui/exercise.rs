//! An exercise of the open workout, open or folded.

use dioxus::prelude::*;

use super::{DeletedRow, FailureMessage, NOT_SAVED, REMOVED, Screen, Swipe, set::SetItem};
use crate::{
    log_workout::core::{ExerciseView, Failure, SetRow, exercise_name},
    shared::ui::close_keyboard,
};

#[component]
pub fn ExerciseCard(exercise: ExerciseView) -> Element {
    let Screen {
        mut log,
        mut swiped,
        ..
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
                    if exercise.is_done() && !exercise.is_open {
                        Check {}
                    }
                }
            }
        }
        FailureMessage {
            shows: failure == Some(Failure::DeleteExercise(id)),
            text: NOT_SAVED,
        }
        if exercise.is_open {
            ul { role: "list",
                for row in exercise.sets {
                    match row {
                        SetRow::Set(set) => rsx! {
                            li { key: "{set.id}",
                                SetItem { set }
                            }
                        },
                        SetRow::Removed(number) => rsx! {
                            li { key: "{REMOVED}",
                                DeletedRow { name: "set {number}" }
                            }
                        },
                    }
                }
            }
            button {
                r#type: "button",
                class: "add",
                onclick: move |_| {
                    log.write().add_set(id);
                    close_keyboard();
                },
                svg { view_box: "0 0 16 16", "aria-hidden": "true",
                    path { d: "M2.5 8h11M8 2.5v11" }
                }
                "Add set"
            }
            FailureMessage { shows: failure == Some(Failure::AddSet(id)), text: NOT_SAVED }
        }
    }
}

/// The green mark for what is done.
#[component]
pub fn Check() -> Element {
    rsx! {
        svg { class: "check", view_box: "0 0 28 28", "aria-hidden": "true",
            circle { cx: "14", cy: "14", r: "14" }
            path { d: "M9 14.5l3.5 3.5 7-8" }
        }
    }
}
