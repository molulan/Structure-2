//! A saved mesocycle, which can't be changed.

use dioxus::prelude::*;
use uuid::Uuid;

use super::Sets;
use crate::{
    create_exercises::core::Exercises,
    plan_mesocycle::core::{Planner, day_names, exercise_name, length},
    shared::ui::FullScreenPage,
};

#[component]
pub fn SavedPage(id: Uuid, on_close: EventHandler) -> Element {
    let planner = use_context::<Signal<Planner>>();
    let exercises = use_context::<Signal<Exercises>>();
    let state = planner.read();
    let exercises = exercises.read();
    let Some(mesocycle) = state.get(id) else {
        return rsx! {};
    };
    let names = day_names(&mesocycle.days);

    rsx! {
        FullScreenPage {
            class: "saved",
            title: mesocycle.name.clone(),
            back_to: "Plan",
            on_close,
            p { class: "detail", {length(mesocycle)} }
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
        }
    }
}
