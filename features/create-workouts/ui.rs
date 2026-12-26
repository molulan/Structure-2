//! Renders the create workout screen. State and rules are in `core`.

mod back;
mod exercise_picker;

use dioxus::prelude::*;

use self::{back::use_back, exercise_picker::ExercisePickerPage};
use super::core::{Entry, WorkoutForm, Workouts};
use crate::{create_exercises::core::Exercises, shared::ui::TextField};

/// Call once in the root component, so the form stays filled in when leaving
/// the screen. `load` runs when the app starts.
pub fn use_workouts_provider(load: impl FnOnce() -> Workouts) {
    use_context_provider(|| Signal::new(load()));
    use_context_provider(|| Signal::new(WorkoutForm::default()));
}

/// What covers the form.
#[derive(Clone, PartialEq)]
enum Page {
    AddExercises,
}

/// `on_create_exercise` should open the screen to create exercises.
#[component]
pub fn CreateWorkoutScreen(on_create_exercise: EventHandler) -> Element {
    let mut form = use_context::<Signal<WorkoutForm>>();
    let exercises = use_context::<Signal<Exercises>>();
    let mut page = use_signal(|| None);
    let close = move |_| page.set(None);
    use_back(move || page.read().is_some(), move || page.set(None));

    rsx! {
        style { {include_str!("style.css")} }
        div { class: "create-workout",
            main { class: "content", inert: if page.read().is_some() { "true" },
                header {
                    h1 { "Create workout" }
                }

                // Not a <form>: the keyboard's Done key would submit it.
                label { r#for: "workout-name", "Name" }
                TextField {
                    id: "workout-name",
                    placeholder: "For example, Push day",
                    autocapitalize: "sentences",
                    text: form.read().name(),
                    on_text: move |name| form.write().set_name(name),
                }

                header { class: "exercises",
                    h2 { "Exercises" }
                }
                ExerciseCards {}
                if exercises.read().is_empty() {
                    p { class: "detail", "You need at least one exercise first." }
                    button {
                        r#type: "button",
                        class: "secondary",
                        onclick: move |_| on_create_exercise.call(()),
                        "Create an exercise"
                    }
                } else {
                    button {
                        r#type: "button",
                        class: "secondary add",
                        onclick: move |_| page.set(Some(Page::AddExercises)),
                        "Add exercises"
                    }
                }
            }

            match page() {
                Some(Page::AddExercises) => rsx! {
                    ExercisePickerPage { on_close: close }
                },
                None => rsx! {},
            }
        }
    }
}

#[component]
fn ExerciseCards() -> Element {
    let form = use_context::<Signal<WorkoutForm>>();

    rsx! {
        ul { role: "list",
            for entry in form.read().entries() {
                li { key: "{entry.id}",
                    ExerciseCard { entry: entry.clone() }
                }
            }
        }
    }
}

#[component]
fn ExerciseCard(entry: Entry) -> Element {
    let exercise = &entry.exercise;
    let name = &exercise.name;

    rsx! {
        div { class: "card",
            h3 { "{name}" }
            p { class: "detail", {exercise.details()} }
            p { class: "none", "No sets yet" }
        }
    }
}

/// A screen that covers the form, with a title, Cancel and a fixed `footer`.
#[component]
fn FullScreenPage(
    title: String,
    on_cancel: EventHandler,
    footer: Element,
    children: Element,
) -> Element {
    rsx! {
        div {
            class: "page",
            role: "dialog",
            "aria-modal": "true",
            "aria-labelledby": "page-title",
            div { class: "scroll",
                div { class: "content",
                    header {
                        h1 { id: "page-title", tabindex: -1, onmounted: focus, {title} }
                        button {
                            r#type: "button",
                            class: "link",
                            onclick: move |_| on_cancel.call(()),
                            "Cancel"
                        }
                    }
                    {children}
                }
            }
            footer {
                div { class: "content", {footer} }
            }
        }
    }
}

/// Moves screen readers to what just opened, and closes the keyboard.
async fn focus(event: MountedEvent) {
    let _ = event.set_focus(true).await;
}
