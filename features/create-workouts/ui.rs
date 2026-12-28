//! Renders the create workout screen. State and rules are in `core`.

mod exercise_picker;
mod set_editor;

use dioxus::prelude::*;

use self::{exercise_picker::ExercisePickerPage, set_editor::SetEditorPage};
use super::core::{
    Direction, Entry, Row, SaveResult, WorkoutForm, Workouts, describe, describe_aloud,
};
use crate::{
    create_exercises::core::Exercises,
    shared::{
        back::use_back,
        ui::{ErrorMessage, SuccessMessage, TextField, close_keyboard},
    },
};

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
    EditSets(Entry),
    Discard,
}

/// `on_create_exercise` should open the screen to create exercises.
#[component]
pub fn CreateWorkoutScreen(on_create_exercise: EventHandler) -> Element {
    let mut workouts = use_context::<Signal<Workouts>>();
    let mut form = use_context::<Signal<WorkoutForm>>();
    let exercises = use_context::<Signal<Exercises>>();
    let mut page = use_signal(|| None);
    let close = move |_| page.set(None);
    use_back(move || page.read().is_some(), move || page.set(None));

    let save = move |_| {
        form.write().save(&mut workouts.write());
        close_keyboard();
        if let Some(SaveResult::Saved(_)) = form.read().save_result() {
            scroll_to_top();
        }
    };
    let discard = move |_| {
        form.write().discard();
        page.set(None);
        scroll_to_top();
    };

    rsx! {
        style { {include_str!("style.css")} }
        div { class: "create-workout",
            main { class: "content", inert: if page.read().is_some() { "true" },
                header {
                    h1 { "Create workout" }
                    if form.read().can_discard() {
                        button {
                            r#type: "button",
                            class: "link",
                            onclick: move |_| page.set(Some(Page::Discard)),
                            "Cancel"
                        }
                    }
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
                    if form.read().can_reorder() {
                        button {
                            r#type: "button",
                            class: "link",
                            onclick: move |_| {
                                let reordering = form.read().reordering();
                                form.write().set_reordering(!reordering);
                            },
                            if form.read().reordering() { "Done" } else { "Reorder" }
                        }
                    }
                }
                if form.read().reordering() {
                    ReorderList {}
                } else {
                    ExerciseCards { on_edit: move |entry| page.set(Some(Page::EditSets(entry))) }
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

                button {
                    r#type: "button",
                    class: "primary save",
                    disabled: !form.read().can_save(),
                    onclick: save,
                    "Save"
                }
                div { class: "status", role: "status",
                    match form.read().save_result() {
                        Some(SaveResult::Saved(name)) => rsx! {
                            SuccessMessage { text: "Saved {name}" }
                        },
                        Some(SaveResult::Failed) => rsx! {
                            ErrorMessage { text: "Couldn’t save. Try again." }
                        },
                        None => rsx! {},
                    }
                }
            }

            match page() {
                Some(Page::AddExercises) => rsx! {
                    ExercisePickerPage { on_close: close }
                },
                Some(Page::EditSets(entry)) => rsx! {
                    SetEditorPage { entry, on_close: close }
                },
                Some(Page::Discard) => rsx! {
                    DiscardDialog { on_keep: close, on_discard: discard }
                },
                None => rsx! {},
            }
        }
    }
}

#[component]
fn ExerciseCards(on_edit: EventHandler<Entry>) -> Element {
    let mut form = use_context::<Signal<WorkoutForm>>();

    rsx! {
        ul { role: "list",
            for Row { item: entry, removed } in form.read().rows() {
                li { key: "{entry.id}",
                    if removed {
                        RemovedRow {
                            name: "{entry.exercise.name}",
                            on_undo: move |_| form.write().undo_remove(),
                        }
                    } else {
                        ExerciseCard { entry: entry.clone(), on_edit }
                    }
                }
            }
        }
    }
}

#[component]
fn ExerciseCard(entry: Entry, on_edit: EventHandler<Entry>) -> Element {
    let mut form = use_context::<Signal<WorkoutForm>>();
    let Entry { id, exercise, sets } = &entry;
    let id = *id;
    let name = &exercise.name;

    rsx! {
        div { class: "card tappable",
            h3 { "{name}" }
            p { class: "detail", {exercise.details()} }
            div { class: "sets",
                div {
                    if sets.is_empty() {
                        p { class: "none", "No sets yet" }
                    }
                    for group in sets {
                        p {
                            span { "aria-hidden": "true", {describe(group)} }
                            span { class: "visually-hidden", {describe_aloud(group)} }
                        }
                    }
                }
                // Covers the whole card.
                button {
                    r#type: "button",
                    class: "link",
                    "aria-label": if sets.is_empty() { "Add sets to {name}" } else { "Edit sets of {name}" },
                    onclick: {
                        let entry = entry.clone();
                        move |_| on_edit.call(entry.clone())
                    },
                    if sets.is_empty() { "Add sets" } else { "Edit" }
                }
            }
            RemoveButton { label: "Remove {name}", onclick: move |_| form.write().remove(id) }
        }
    }
}

#[component]
fn RemoveButton(label: String, onclick: EventHandler) -> Element {
    rsx! {
        button {
            r#type: "button",
            class: "remove",
            "aria-label": label,
            onclick: move |_| onclick.call(()),
            svg { view_box: "0 0 16 16", "aria-hidden": "true",
                path { d: "M2 2l12 12M14 2l-12 12" }
            }
        }
    }
}

#[component]
fn RemovedRow(name: String, on_undo: EventHandler) -> Element {
    rsx! {
        div { class: "removed",
            span { role: "status", "Removed {name}" }
            button {
                r#type: "button",
                class: "link",
                "aria-label": "Undo removing {name}",
                onclick: move |_| on_undo.call(()),
                "Undo"
            }
        }
    }
}

#[component]
fn ReorderList() -> Element {
    let mut form = use_context::<Signal<WorkoutForm>>();
    let state = form.read();

    rsx! {
        ol { class: "reorder", role: "list",
            for (index, entry) in state.entries().iter().enumerate() {
                li {
                    key: "{entry.id}",
                    class: if state.last_moved() == Some(entry.id) { "moved" },
                    span { class: "number", "{index + 1}" }
                    span { class: "name", "{entry.exercise.name}" }
                    for (direction, label, icon) in [
                        (Direction::Up, "up", "M2 11l6-6 6 6"),
                        (Direction::Down, "down", "M2 5l6 6 6-6"),
                    ] {
                        button {
                            key: "{label}",
                            r#type: "button",
                            "aria-label": "Move {entry.exercise.name} {label}",
                            disabled: !state.can_move(entry.id, direction),
                            onclick: {
                                let id = entry.id;
                                move |_| form.write().move_entry(id, direction)
                            },
                            svg { view_box: "0 0 16 16", "aria-hidden": "true",
                                path { d: icon }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DiscardDialog(on_keep: EventHandler, on_discard: EventHandler) -> Element {
    rsx! {
        div { class: "backdrop",
            div {
                class: "dialog",
                role: "alertdialog",
                tabindex: -1,
                "aria-modal": "true",
                "aria-labelledby": "discard-title",
                "aria-describedby": "discard-detail",
                onmounted: focus,
                h2 { id: "discard-title", "Discard this workout?" }
                p { id: "discard-detail", class: "detail", "What you have filled in will be lost." }
                button {
                    r#type: "button",
                    class: "primary",
                    onclick: move |_| on_keep.call(()),
                    "Keep editing"
                }
                button {
                    r#type: "button",
                    class: "discard",
                    onclick: move |_| on_discard.call(()),
                    "Discard"
                }
            }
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

fn scroll_to_top() {
    document::eval("scrollTo(0, 0)");
}
