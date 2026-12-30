//! The list to choose a workout from.

use dioxus::prelude::*;
use uuid::Uuid;

use super::{FailureMessage, Page, START, Screen};
use crate::{
    create_exercises::core::Exercises,
    create_workouts::core::Workouts,
    log_workout::core::{Failure, exercise_name},
    shared::{
        data_model::Workout,
        ui::{ErrorMessage, FullScreenPage},
    },
};

#[component]
pub fn StartPage(on_create_workout: EventHandler) -> Element {
    let screen: Screen = use_context();
    let workouts = use_context::<Signal<Workouts>>();
    let exercises = use_context::<Signal<Exercises>>();
    let workouts = workouts.read();
    let is_empty = workouts.newest_first().next().is_none();
    let log = screen.log.read();

    rsx! {
        FullScreenPage {
            class: "start-workout",
            title: START,
            back_to: "Train",
            on_close: move |_| screen.open(None),
            div { class: "notes", role: "status",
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
}

#[component]
fn WorkoutCard(workout: Workout) -> Element {
    let screen: Screen = use_context();
    let mut log = screen.log;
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
                    screen.open(Some(Page::Workout));
                }
            },
            span { class: "name", {name} }
            span { class: "detail", {names} }
        }
    }
}
