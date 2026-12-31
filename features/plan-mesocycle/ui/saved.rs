//! A saved mesocycle, which can't be changed.

use dioxus::prelude::*;
use uuid::Uuid;

use super::{Message, NOT_SAVED, Sets, use_scroll_to_message};
use crate::{
    create_exercises::core::Exercises,
    plan_mesocycle::core::{
        Failure, Planner, count, day_names, exercise_name, length, workout_count,
    },
    shared::ui::{FullScreenPage, QuestionDialog},
};

/// `back_to` is the name of the page below it.
#[component]
pub fn SavedPage(
    id: Uuid,
    back_to: &'static str,
    can_delete: bool,
    on_close: EventHandler,
    /// Stays below what scrolls.
    footer: Element,
    /// Whether a question about it is open.
    is_covered: bool,
) -> Element {
    let mut planner = use_context::<Signal<Planner>>();
    let exercises = use_context::<Signal<Exercises>>();
    let mut is_asking = use_signal(|| false);
    let scroll_to_message = use_scroll_to_message("delete-message");
    let state = planner.read();
    let exercises = exercises.read();
    let Some(mesocycle) = state.get(id) else {
        return rsx! {};
    };
    let names = day_names(&mesocycle.days);
    let workouts = count(workout_count(&mesocycle.days), "workout");

    rsx! {
        FullScreenPage {
            class: "saved",
            title: mesocycle.name.clone(),
            back_to,
            on_close,
            is_covered: is_covered || is_asking(),
            footer,
            p { class: "detail", {length(mesocycle.microcycles, mesocycle.deload)} }
            ol { role: "list",
                for (day, name) in mesocycle.days.iter().zip(names) {
                    if let Some(workout) = day.workout() {
                        li { key: "{day.id()}", class: "card",
                            h2 { {name} }
                            for exercise in &workout.exercises {
                                h3 { key: "{exercise.id}", {exercise_name(&exercises, exercise.exercise_id)} }
                                Sets { sets: exercise.sets.clone() }
                            }
                        }
                    } else {
                        li { key: "{day.id()}", class: "card rest", {name} }
                    }
                }
            }
            if can_delete {
                button {
                    r#type: "button",
                    class: "button destructive delete",
                    onclick: move |_| {
                        planner.write().forget_failure_of(Failure::Delete);
                        is_asking.set(true);
                    },
                    "Delete mesocycle"
                }
                Message {
                    id: "delete-message",
                    text: (state.failure() == Some(Failure::Delete)).then(|| NOT_SAVED.into()),
                }
            }
        }
        if is_asking() {
            QuestionDialog {
                title: "Delete {mesocycle.name}?",
                detail: "Its {workouts} will be deleted too.",
                cancel: "Keep mesocycle",
                confirm: "Delete mesocycle",
                is_destructive: true,
                on_cancel: move |_| is_asking.set(false),
                on_confirm: move |_| {
                    is_asking.set(false);
                    if planner.write().delete(id) {
                        on_close.call(());
                    } else {
                        scroll_to_message.call(());
                    }
                },
            }
        }
    }
}
