//! Renders the create exercise screen. State and rules are in `core`.

use dioxus::prelude::*;
use uuid::Uuid;

use super::core::{ExerciseForm, Exercises, SaveResult};
use crate::shared::{
    data_model::{EquipmentType, MuscleGroup},
    ui::{ErrorMessage, PickerField, SuccessMessage, TextField, close_keyboard},
};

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

    rsx! {
        style { {include_str!("style.css")} }
        main { class: "screen content create-exercise",
            h1 { "Create exercise" }
            // Not a <form>: the keyboard's Done key would submit it.
            label { class: "label", r#for: "exercise-name", "Name" }
            TextField {
                id: "exercise-name",
                class: "field",
                placeholder: "For example, Bench press",
                autocapitalize: "sentences",
                text: form.read().name(),
                on_text: move |name| form.write().set_name(name),
            }

            label { class: "label", r#for: "exercise-muscle-group", "Primary muscle group" }
            PickerField {
                id: "exercise-muscle-group",
                labels: MuscleGroup::ALL.iter().map(|group| group.label()).collect::<Vec<_>>(),
                picked: form.read().muscle_group().map_or("", MuscleGroup::label),
                on_pick: move |label: String| {
                    form.write().set_muscle_group(MuscleGroup::from_label(&label));
                },
            }

            label { class: "label", r#for: "exercise-equipment", "Equipment type" }
            PickerField {
                id: "exercise-equipment",
                labels: EquipmentType::ALL.iter().map(|equipment| equipment.label()).collect::<Vec<_>>(),
                picked: form.read().equipment().map_or("", EquipmentType::label),
                on_pick: move |label: String| {
                    form.write().set_equipment(EquipmentType::from_label(&label));
                },
            }

            button {
                r#type: "button",
                class: "button go save",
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
                    span { class: "detail", "{exercises.len()}" }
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
                ul { class: "rows", role: "list",
                    for exercise in exercises.newest_first() {
                        li {
                            key: "{exercise.id}",
                            class: if new_exercise == Some(exercise.id) { "row new" } else { "row" },
                            span { class: "text",
                                span { class: "name", "{exercise.name}" }
                                span { class: "detail", {exercise.details()} }
                            }
                        }
                    }
                }
            }
        }
    }
}
