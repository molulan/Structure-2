//! Renders the create exercise screen. State and rules are in `core`.

use dioxus::prelude::*;
use uuid::Uuid;

use super::core::{ExerciseForm, Exercises, SaveResult};
use crate::shared::data_model::{EquipmentType, MuscleGroup};

/// Call once in the root component. `load` runs when the app starts.
/// Other features then read the exercises with
/// `use_context::<Signal<Exercises>>()`.
pub fn use_exercises_provider(load: impl FnOnce() -> Exercises) {
    use_context_provider(|| Signal::new(load()));
}

#[component]
pub fn CreateExerciseScreen() -> Element {
    let mut exercises = use_context::<Signal<Exercises>>();
    let mut form = use_signal(ExerciseForm::default);

    let save = move |_| {
        form.write().save(&mut exercises.write());
        close_keyboard();
    };

    let muscle_group = form.read().muscle_group().map_or("", MuscleGroup::label);
    let equipment = form.read().equipment().map_or("", EquipmentType::label);

    rsx! {
        style { {include_str!("style.css")} }
        main { class: "create-exercise",
            h1 { "Create exercise" }
            // Not a <form>: the keyboard's Done key would submit it.
            div { class: "fields",
                label { r#for: "exercise-name", "Name" }
                input {
                    id: "exercise-name",
                    r#type: "text",
                    placeholder: "For example, Bench press",
                    autocomplete: "off",
                    autocapitalize: "sentences",
                    "autocorrect": "off",
                    "enterkeyhint": "done",
                    value: "{form.read().name()}",
                    oninput: move |event| form.write().set_name(event.value()),
                    onkeydown: move |event| {
                        if event.key() == Key::Enter {
                            close_keyboard();
                        }
                    },
                }

                label { r#for: "exercise-muscle-group", "Primary muscle group" }
                select {
                    id: "exercise-muscle-group",
                    class: if muscle_group.is_empty() { "empty" },
                    value: muscle_group,
                    onchange: move |event| {
                        form.write().set_muscle_group(MuscleGroup::from_label(&event.value()));
                    },
                    option { value: "", "Select" }
                    for group in MuscleGroup::ALL {
                        option { value: group.label(), {group.label()} }
                    }
                }

                label { r#for: "exercise-equipment", "Equipment type" }
                select {
                    id: "exercise-equipment",
                    class: if equipment.is_empty() { "empty" },
                    value: equipment,
                    onchange: move |event| {
                        form.write().set_equipment(EquipmentType::from_label(&event.value()));
                    },
                    option { value: "", "Select" }
                    for equipment in EquipmentType::ALL {
                        option { value: equipment.label(), {equipment.label()} }
                    }
                }

                button { r#type: "button", disabled: !form.read().can_save(), onclick: save, "Save" }
            }
            div { class: "status", role: "status",
                match form.read().save_result() {
                    Some(SaveResult::Saved(name)) => rsx! {
                        p { class: "message",
                            svg { view_box: "0 0 16 16", "aria-hidden": "true",
                                path { d: "M1 8l5 5 9-10" }
                            }
                            span { "Saved {name}" }
                        }
                    },
                    Some(SaveResult::Failed) => rsx! {
                        ErrorMessage { text: "Couldn’t save. Try again." }
                    },
                    None => rsx! {},
                }
            }
            ExerciseList { new_exercise: form.read().new_exercise() }
        }
    }
}

/// All exercises, newest first. The one with id `new_exercise` is tinted briefly.
#[component]
fn ExerciseList(new_exercise: Option<Uuid>) -> Element {
    let exercises = use_context::<Signal<Exercises>>();
    let exercises = exercises.read();

    rsx! {
        section {
            header {
                h2 { "Your exercises" }
                if !exercises.is_empty() {
                    span { "{exercises.len()}" }
                }
            }
            if exercises.load_failed() {
                div { class: "load-error",
                    ErrorMessage { text: "Couldn’t load your saved exercises." }
                    p { class: "detail", "New exercises you save will be kept." }
                }
            } else if exercises.is_empty() {
                p { class: "detail", "Exercises you save appear here." }
            }
            if !exercises.is_empty() {
                ul { role: "list",
                    for exercise in exercises.newest_first() {
                        li {
                            key: "{exercise.id}",
                            class: if new_exercise == Some(exercise.id) { "new" },
                            span { class: "name", "{exercise.name}" }
                            span { class: "detail",
                                "{exercise.primary_muscle_group.label()} · {exercise.equipment_type.label()}"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ErrorMessage(text: &'static str) -> Element {
    rsx! {
        p { class: "message error",
            svg { view_box: "0 0 16 16", "aria-hidden": "true",
                circle { cx: "8", cy: "8", r: "7" }
                path { d: "M8 4.5v4M8 11.4v.1" }
            }
            span { {text} }
        }
    }
}

fn close_keyboard() {
    document::eval("document.activeElement?.blur()");
}
