//! The list to choose exercises from.

use dioxus::prelude::*;

use super::FullScreenPage;
use crate::{
    create_exercises::core::Exercises,
    create_workouts::core::{ExercisePicker, WorkoutForm},
    shared::{data_model::Exercise, ui::TextField},
};

#[component]
pub fn ExercisePickerPage(on_close: EventHandler) -> Element {
    let mut form = use_context::<Signal<WorkoutForm>>();
    let exercises = use_context::<Signal<Exercises>>();
    let mut picker =
        use_signal(|| ExercisePicker::new(exercises.peek().all().to_vec(), form.peek().entries()));

    let add = move |_| {
        form.write().add_exercises(picker.read().selected());
        on_close.call(());
    };

    let count = picker.read().selected_count();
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
        FullScreenPage { title: "Add exercises", on_cancel: on_close, footer: button,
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
                    text: picker.read().search(),
                    on_text: move |search| picker.write().set_search(search),
                }
            }
            for (group, exercises) in picker.read().groups() {
                section { key: "{group.label()}", class: "muscle-group",
                    h2 { {group.label()} }
                    ul { class: "rows", role: "list",
                        for exercise in exercises {
                            li { key: "{exercise.id}",
                                ExerciseRow { exercise: exercise.clone(), picker }
                            }
                        }
                    }
                }
            }
            p { class: "detail no-matches", role: "status",
                if picker.read().groups().is_empty() { "No exercises found." }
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
                    {exercise.equipment_type.label()}
                    if picker.read().is_in_workout(id) { " · In workout" }
                }
            }
            span { class: "number",
                if let Some(number) = number { "{number}" }
            }
        }
    }
}
