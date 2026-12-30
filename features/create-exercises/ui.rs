//! Renders the page to create an exercise. State and rules are in `core`.

use dioxus::prelude::*;

use super::core::{ExerciseForm, Exercises};
use crate::shared::{
    data_model::{EquipmentType, Exercise, MuscleGroup},
    ui::{ErrorMessage, FullScreenPage, PickerField, TextField, close_keyboard},
};

/// Call once in the root component. `load` runs when the app starts.
/// Other features then read the exercises with
/// `use_context::<Signal<Exercises>>()`.
pub fn use_exercises_provider(load: impl FnOnce() -> Exercises) {
    use_context_provider(|| Signal::new(load()));
}

/// Covers the screen to create one exercise, for another feature. `name` is
/// filled in. `on_saved` gets the exercise once it is stored.
#[component]
pub fn NewExercisePage(
    name: String,
    on_saved: EventHandler<Exercise>,
    on_close: EventHandler,
) -> Element {
    let mut exercises = use_context::<Signal<Exercises>>();
    let mut form = use_signal(|| {
        let mut form = ExerciseForm::default();
        form.set_name(name);
        form
    });

    let save = move |_| {
        let saved = form.write().save(&mut exercises.write());
        close_keyboard();
        if let Some(exercise) = saved {
            on_saved.call(exercise);
        }
    };

    rsx! {
        style { {include_str!("style.css")} }
        FullScreenPage { class: "new-exercise", title: "New exercise", on_close,
            div { class: "card card-rows",
                div { class: "field-row",
                    label { r#for: "exercise-name", "Name" }
                    NameField { form }
                }
                div { class: "field-row",
                    label { r#for: "exercise-muscle-group", "Primary muscle group" }
                    MuscleGroupField { form }
                }
                div { class: "field-row",
                    label { r#for: "exercise-equipment", "Equipment type" }
                    EquipmentField { form }
                }
            }
            button {
                r#type: "button",
                class: "button go save",
                disabled: !form.read().can_save(),
                onclick: save,
                "Save"
            }
            div { role: "status",
                if form.read().save_failed() {
                    ErrorMessage { text: "Couldn’t save. Try again." }
                }
            }
        }
    }
}

/// Told where exercises are added, for as long as `Exercises::load_failed`.
#[component]
pub fn ExercisesNotLoaded() -> Element {
    rsx! {
        ErrorMessage {
            text: "Couldn’t load your saved exercises.",
            detail: "New exercises you save will be kept.",
        }
    }
}

/// For another feature, in the place of its button to add exercises while
/// there are none.
#[component]
pub fn FirstExercise(on_create: EventHandler) -> Element {
    let exercises = use_context::<Signal<Exercises>>();

    rsx! {
        if exercises.read().load_failed() {
            ExercisesNotLoaded {}
        } else {
            p { class: "detail", "You need at least one exercise first." }
        }
        button {
            r#type: "button",
            class: "button outlined first-exercise",
            onclick: move |_| on_create.call(()),
            "New exercise"
        }
    }
}

#[component]
fn NameField(form: Signal<ExerciseForm>) -> Element {
    rsx! {
        TextField {
            id: "exercise-name",
            class: "field",
            placeholder: "E.g. Bench press",
            autocapitalize: "sentences",
            text: form.read().name(),
            on_text: move |name| form.write().set_name(name),
        }
    }
}

#[component]
fn MuscleGroupField(form: Signal<ExerciseForm>) -> Element {
    rsx! {
        PickerField {
            id: "exercise-muscle-group",
            labels: MuscleGroup::ALL.iter().map(|group| group.label()).collect::<Vec<_>>(),
            picked: form.read().muscle_group().map_or("", MuscleGroup::label),
            on_pick: move |label: String| {
                form.write().set_muscle_group(MuscleGroup::from_label(&label));
            },
        }
    }
}

#[component]
fn EquipmentField(form: Signal<ExerciseForm>) -> Element {
    rsx! {
        PickerField {
            id: "exercise-equipment",
            labels: EquipmentType::ALL.iter().map(|equipment| equipment.label()).collect::<Vec<_>>(),
            picked: form.read().equipment().map_or("", EquipmentType::label),
            on_pick: move |label: String| {
                form.write().set_equipment(EquipmentType::from_label(&label));
            },
        }
    }
}
