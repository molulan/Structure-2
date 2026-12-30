//! Renders the create exercise screen. State and rules are in `core`.

use dioxus::prelude::*;
use uuid::Uuid;

use super::core::{ExerciseForm, Exercises, SaveResult};
use crate::shared::{
    data_model::{EquipmentType, Exercise, MuscleGroup},
    ui::{ErrorMessage, FullScreenPage, PickerField, SuccessMessage, TextField, close_keyboard},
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
            NameField { form }

            label { class: "label", r#for: "exercise-muscle-group", "Primary muscle group" }
            MuscleGroupField { form }

            label { class: "label", r#for: "exercise-equipment", "Equipment type" }
            EquipmentField { form }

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
        form.write().save(&mut exercises.write());
        close_keyboard();
        let new_exercise = form.peek().new_exercise();
        let new_exercise = new_exercise.and_then(|id| exercises.peek().get(id).cloned());
        if let Some(exercise) = new_exercise {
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
                if form.read().save_result() == Some(&SaveResult::Failed) {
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
