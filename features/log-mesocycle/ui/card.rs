//! The card of the active mesocycle on Train.

use dioxus::prelude::*;
use uuid::Uuid;

use crate::{
    log_mesocycle::core::{
        Card, DayView, ListedWorkout, MesocycleLog, NextWorkout, PeriodCard, Piece,
    },
    log_workout::{
        FailureMessage, WorkoutScreen,
        core::{Failure as WorkoutFailure, WorkoutLog, exercise_name},
    },
    plan_mesocycle::Sets,
    shared::ui::Check,
};

#[component]
pub fn ActiveCard(card: Card) -> Element {
    match card {
        Card::Period(card) => rsx! {
            Period { card }
        },
        Card::Complete { bar, detail } => rsx! {
            Complete { bar, detail }
        },
    }
}

/// The current microcycle or deload.
#[component]
fn Period(card: PeriodCard) -> Element {
    let log = use_context::<Signal<WorkoutLog>>();
    let mut mesocycles = use_context::<Signal<MesocycleLog>>();

    rsx! {
        div { class: "card",
            button {
                r#type: "button",
                class: "period",
                "aria-label": "{card.title}, {card.count_aloud}",
                "aria-expanded": if card.is_unfolded { "true" } else { "false" },
                onclick: move |_| mesocycles.write().toggle_card(&log.peek()),
                span { class: "name", {card.title} }
                span { class: "detail", {card.count} }
                Chevron { is_up: card.is_unfolded }
                Bar { pieces: card.bar }
            }
            ul { class: "days", role: "list",
                for day in card.days {
                    match day {
                        DayView::Rest(id) => rsx! {
                            li { key: "{id}", class: "rest", "Rest day" }
                        },
                        DayView::Next(workout) => rsx! {
                            li { key: "{workout.id}",
                                Next { workout }
                            }
                        },
                        DayView::Workout(workout) => rsx! {
                            li { key: "{workout.id}", id: row_id(workout.id),
                                Listed { workout: workout.clone() }
                            }
                        },
                    }
                }
            }
        }
    }
}

/// A piece for each workout. Screen readers get the count instead.
#[component]
fn Bar(pieces: Vec<Piece>) -> Element {
    let count = pieces.len();
    rsx! {
        span { class: "bar", "aria-hidden": "true", style: "--count: {count}",
            for piece in pieces {
                span {
                    class: match piece {
                        Piece::Done => "done",
                        Piece::Next => "next",
                        Piece::ToDo => "",
                    },
                }
            }
        }
    }
}

#[component]
fn Chevron(is_up: bool) -> Element {
    rsx! {
        svg { class: "chevron", view_box: "0 0 16 16", "aria-hidden": "true",
            path { d: if is_up { "M2 11l6-6 6 6" } else { "M2 5l6 6 6-6" } }
        }
    }
}

#[component]
fn Next(workout: NextWorkout) -> Element {
    if workout.is_open {
        return rsx! {
            OpenWorkout { name: workout.name, progress: workout.detail }
        };
    }

    rsx! {
        div { class: "workout",
            p { class: "detail", "Next workout" }
            h3 { {workout.name.clone()} }
            p { class: "detail", {workout.detail.clone()} }
            if workout.can_start {
                StartButton { id: workout.id, name: workout.name.clone(), class: "button go" }
            }
        }
    }
}

/// The open workout, in the card of the mesocycle or in one of its own.
#[component]
pub fn OpenWorkout(
    name: String,
    /// How many sets are done.
    progress: String,
) -> Element {
    let pages = use_context::<WorkoutScreen>();

    rsx! {
        div { class: "workout",
            p { class: "detail", "Workout in progress" }
            h3 { {name.clone()} }
            p { class: "detail", {progress} }
            button {
                r#type: "button",
                class: "button go",
                "aria-label": "Continue {name}",
                onclick: move |_| pages.open_workout(),
                "Continue"
            }
        }
    }
}

#[component]
fn StartButton(id: Uuid, name: String, class: &'static str) -> Element {
    let pages = use_context::<WorkoutScreen>();
    let mut log = use_context::<Signal<WorkoutLog>>();
    let mut mesocycles = use_context::<Signal<MesocycleLog>>();
    let failure = log.read().failure();

    rsx! {
        button {
            r#type: "button",
            class,
            "aria-label": "Start workout {name}",
            onclick: move |_| {
                mesocycles.write().start_workout(id, &mut log.write());
                if log.peek().open().is_some() {
                    pages.open_workout();
                }
            },
            "Start workout"
        }
        FailureMessage {
            shows: failure == Some(WorkoutFailure::Start(id)),
            text: "Couldn’t start this workout. Try again.",
        }
    }
}

/// A workout that isn't the next one.
#[component]
fn Listed(workout: ListedWorkout) -> Element {
    let mut mesocycles = use_context::<Signal<MesocycleLog>>();
    let id = workout.id;
    let is_unfolded = workout.exercises.is_some();
    let text = rsx! {
        span { class: "text",
            span { class: "name", {workout.name.clone()} }
            if let Some(detail) = workout.detail {
                span { class: "visually-hidden", ", " }
                span { class: "detail", {detail} }
            }
        }
    };
    if workout.is_done {
        return rsx! {
            div { class: "listed",
                {text}
                Check {}
                span { class: "visually-hidden", ", Done" }
            }
        };
    }

    rsx! {
        button {
            r#type: "button",
            class: "listed",
            "aria-expanded": if is_unfolded { "true" } else { "false" },
            onclick: move |_| mesocycles.write().toggle_workout(id),
            {text}
            Chevron { is_up: is_unfolded }
        }
        if let Some(exercises) = workout.exercises {
            div { class: "exercises", onmounted: move |_| show_all_of(&row_id(id)),
                for exercise in exercises {
                    h4 { key: "{exercise.id}", {exercise_name(exercise.name.as_deref())} }
                    Sets { sets: exercise.sets }
                }
                if workout.can_start {
                    StartButton { id, name: workout.name, class: "button outlined" }
                }
            }
        }
    }
}

fn row_id(workout: Uuid) -> String {
    format!("day-{workout}")
}

/// Scrolls until the bottom shows, but not so far that the top is out of sight.
fn show_all_of(id: &str) {
    document::eval(&format!(
        "const row = document.getElementById({id:?});
        const screen = row.closest('.tab-screen');
        const {{ top, bottom }} = row.getBoundingClientRect();
        const inset = parseFloat(getComputedStyle(row.closest('.content')).paddingTop);
        const below = bottom - screen.getBoundingClientRect().bottom;
        const above = top - screen.getBoundingClientRect().top - inset;
        if (below > 0) screen.scrollBy({{ top: Math.min(below, above), behavior: 'smooth' }});"
    ));
}

/// The mesocycle is complete.
#[component]
fn Complete(bar: Vec<Piece>, detail: String) -> Element {
    rsx! {
        div { class: "card complete",
            Bar { pieces: bar }
            h3 { "Mesocycle complete" }
            p { class: "detail", {detail} }
        }
    }
}
