//! The list to choose a workout from.

use dioxus::prelude::*;
use uuid::Uuid;

use super::{FailureMessage, Page, START, Screen};
use crate::{
    create_exercises::core::Exercises,
    create_workouts::core::{WorkoutForm, Workouts},
    log_workout::core::{Failure, NewWorkout, exercise_name},
    shared::{
        data_model::Workout,
        ui::{ContinueCard, ErrorMessage, FullScreenPage, SuccessMessage},
    },
};

/// `saved` is the name of the workout that was just created.
#[component]
pub fn StartPage(saved: Option<String>) -> Element {
    let screen: Screen = use_context();
    let workouts = use_context::<Signal<Workouts>>();
    let exercises = use_context::<Signal<Exercises>>();
    let workouts = workouts.read();
    let form = use_context::<Signal<WorkoutForm>>();
    let form = form.read();
    let new_workout = NewWorkout::new(
        !workouts.is_empty(),
        workouts.load_failed(),
        form.can_discard(),
    );
    let create = move || screen.open(Some(Page::CreateWorkout));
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
                }
                if exercises.read().load_failed() {
                    ErrorMessage { text: "Couldn’t load your saved exercises." }
                }
                if let Some(name) = saved {
                    SuccessMessage { text: "Saved {name}" }
                }
                if new_workout == (NewWorkout::First { tells_why: true }) {
                    p { class: "detail", "You need a workout first." }
                }
            }
            match new_workout {
                NewWorkout::Continue => rsx! {
                    ContinueCard { state: "Not saved yet", name: form.title(), on_continue: move |_| create() }
                },
                NewWorkout::First { .. } => rsx! {
                    button { r#type: "button", class: "button go", onclick: move |_| create(), "New workout" }
                },
                NewWorkout::Another => rsx! {
                    div { class: "summary",
                        p { class: "detail",
                            match workouts.len() {
                                1 => rsx! { "1 workout" },
                                count => rsx! { "{count} workouts" },
                            }
                        }
                        button { r#type: "button", class: "link", onclick: move |_| create(), "New workout" }
                    }
                },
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
