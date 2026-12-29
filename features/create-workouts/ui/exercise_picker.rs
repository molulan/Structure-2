//! The list to choose exercises from.

use dioxus::prelude::*;
use uuid::Uuid;

use crate::{
    create_exercises::core::Exercises,
    create_workouts::core::ExercisePicker,
    shared::{
        data_model::{EquipmentType, Exercise, MuscleGroup},
        ui::{FullScreenPage, PickerField, TextField},
    },
};

/// `in_workout` are the ids of the exercises already in the workout. `on_add`
/// gets the ones to add to it, in that order.
#[component]
pub fn ExercisePickerPage(
    in_workout: Vec<Uuid>,
    on_add: EventHandler<Vec<Exercise>>,
    on_close: EventHandler,
) -> Element {
    let exercises = use_context::<Signal<Exercises>>();
    let mut picker =
        use_signal(|| ExercisePicker::new(exercises.peek().all().to_vec(), in_workout));

    let add = move |_| {
        on_add.call(picker.read().selected());
        on_close.call(());
    };

    let state = picker.read();
    let shown = state.shown();
    let count = state.selected_count();
    let button = rsx! {
        button { r#type: "button", class: "button go", disabled: count == 0, onclick: add,
            match count {
                0 => rsx! { "Add exercises" },
                1 => rsx! { "Add 1 exercise" },
                _ => rsx! { "Add {count} exercises" },
            }
        }
    };

    rsx! {
        style { {include_str!("exercise_picker.css")} }
        FullScreenPage { class: "add-exercises", title: "Add exercises", on_close, footer: button,
            div { class: "card",
                div { class: "search",
                    svg { view_box: "0 0 18 18", "aria-hidden": "true",
                        circle { cx: "7", cy: "7", r: "6" }
                        path { d: "M11.5 11.5l5 5" }
                    }
                    TextField {
                        id: "exercise-search",
                        class: "field",
                        placeholder: "Search exercises",
                        aria_label: "Search exercises",
                        autocapitalize: "none",
                        text: state.search(),
                        on_text: move |search| picker.write().set_search(search),
                    }
                }
                div { class: "filters halves",
                    Filter {
                        id: "filter-muscle-group",
                        name: "Muscle group",
                        labels: state.muscle_groups().map(MuscleGroup::label).collect::<Vec<_>>(),
                        picked: state.muscle_group().map(MuscleGroup::label),
                        on_pick: move |label: String| {
                            picker.write().set_muscle_group(MuscleGroup::from_label(&label));
                        },
                    }
                    Filter {
                        id: "filter-equipment",
                        name: "Equipment",
                        labels: state.equipment_types().map(EquipmentType::label).collect::<Vec<_>>(),
                        picked: state.equipment().map(EquipmentType::label),
                        on_pick: move |label: String| {
                            picker.write().set_equipment(EquipmentType::from_label(&label));
                        },
                    }
                }
            }
            div { class: if shown.is_empty() { "summary nothing" } else { "summary" },
                p { class: "detail", role: "status",
                    match shown.len() {
                        0 => rsx! { "No exercises found." },
                        1 => rsx! { "1 exercise" },
                        count => rsx! { "{count} exercises" },
                    }
                }
            }
            if !shown.is_empty() {
                ul { class: "card card-rows", role: "list",
                    for exercise in shown.iter().copied() {
                        li { key: "{exercise.id}",
                            ExerciseRow { exercise: exercise.clone(), picker }
                        }
                    }
                }
            }
        }
    }
}

/// Shows its `name` until something is picked. `on_pick` gets an empty label to
/// show everything again.
#[component]
fn Filter(
    id: &'static str,
    name: &'static str,
    labels: Vec<&'static str>,
    picked: Option<&'static str>,
    on_pick: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: if picked.is_some() { "filter picked" } else { "filter" },
            span { "aria-hidden": "true", {picked.unwrap_or(name)} }
            if picked.is_none() {
                svg { view_box: "0 0 16 16", "aria-hidden": "true",
                    path { d: "M2 5l6 6 6-6" }
                }
            }
            // Covers the filter, and can't be seen.
            PickerField {
                id,
                class: "",
                none: "All",
                aria_label: name,
                labels,
                picked: picked.unwrap_or_default(),
                on_pick,
            }
            if picked.is_some() {
                button {
                    r#type: "button",
                    "aria-label": "Clear {name}",
                    onclick: move |_| on_pick.call(String::new()),
                    svg { view_box: "0 0 16 16", "aria-hidden": "true",
                        path { d: "M2 2l12 12M14 2l-12 12" }
                    }
                }
            }
        }
    }
}

#[component]
fn ExerciseRow(exercise: Exercise, picker: Signal<ExercisePicker>) -> Element {
    let id = exercise.id;
    let number = picker.read().number(id);

    rsx! {
        button {
            r#type: "button",
            class: "row",
            "aria-pressed": if number.is_some() { "true" } else { "false" },
            onclick: move |_| picker.write().toggle(id),
            span { class: "text",
                span { class: "name", "{exercise.name}" }
                span { class: "detail",
                    {exercise.details()}
                    if picker.read().is_in_workout(id) { " · In workout" }
                }
            }
            span { class: "number",
                if let Some(number) = number { "{number}" }
            }
        }
    }
}
