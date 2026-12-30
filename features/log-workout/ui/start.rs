//! The list to choose a workout from.

use dioxus::prelude::*;
use uuid::Uuid;

use super::{FailureMessage, Screen, scroll_to_top};
use crate::{
    create_exercises::core::Exercises,
    create_workouts::core::Workouts,
    log_workout::core::{Failure, exercise_name},
    shared::{
        data_model::Workout,
        ui::{ErrorMessage, SuccessMessage},
    },
};

#[component]
pub fn StartPage(on_create_workout: EventHandler) -> Element {
    let Screen { log, .. } = use_context();
    let workouts = use_context::<Signal<Workouts>>();
    let exercises = use_context::<Signal<Exercises>>();
    let workouts = workouts.read();
    let is_empty = workouts.newest_first().next().is_none();
    let log = log.read();

    rsx! {
        h1 { "Start a workout" }
        div { class: "notes", role: "status",
            if let Some(name) = log.finished() {
                SuccessMessage { text: "Finished {name}" }
            }
            if workouts.load_failed() {
                ErrorMessage { text: "Couldn’t load your saved workouts." }
            } else if is_empty {
                p { "You need a workout first." }
            }
            if exercises.read().load_failed() {
                ErrorMessage { text: "Couldn’t load your saved exercises." }
            }
        }
        if is_empty {
            button {
                r#type: "button",
                class: "button outlined create",
                onclick: move |_| on_create_workout.call(()),
                "Create a workout"
            }
        }
        ul { class: "workouts", role: "list",
            for workout in workouts.newest_first() {
                li { key: "{workout.id}",
                    WorkoutCard { workout: workout.clone() }
                    FailureMessage {
                        shows: log.failure() == Some(Failure::Start(workout.id)),
                        text: "Couldn’t start this workout. Try again.",
                    }
                }
            }
        }
    }
}

#[component]
fn WorkoutCard(workout: Workout) -> Element {
    let Screen { mut log, .. } = use_context();
    let exercises = use_context::<Signal<Exercises>>();
    let find_name = move |id: Uuid| {
        let exercises = exercises.read();
        exercises.get(id).map(|exercise| exercise.name.clone())
    };
    let names = workout.exercises.iter();
    let names: Vec<_> = names
        .map(|exercise| exercise_name(find_name(exercise.exercise_id).as_deref()))
        .collect();
    let names = names.join(", ");
    let name = workout.name.clone();

    rsx! {
        button {
            r#type: "button",
            class: "card start",
            onclick: move |_| {
                log.write().start(&workout, find_name);
                if log.peek().workout().is_some() {
                    scroll_to_top();
                }
            },
            span { class: "name", {name} }
            span { class: "detail", {names} }
        }
    }
}
