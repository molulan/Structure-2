//! The card of the active mesocycle on Train.

use dioxus::prelude::*;
use uuid::Uuid;

use super::{AfterSkip, NEXT};
use crate::{
    log_mesocycle::core::{
        Card, DayView, Failure, ListedWorkout, MesocycleLog, NextWorkout, PeriodCard, Piece,
    },
    log_workout::{
        FailureMessage, NOT_SAVED, WorkoutScreen,
        core::{Failure as WorkoutFailure, WorkoutLog, exercise_name},
    },
    plan_mesocycle::Sets,
    shared::ui::{Check, scroll_to_top},
};

#[component]
pub fn ActiveCard(card: Card, after_skip: Signal<Option<AfterSkip>>) -> Element {
    match card {
        Card::Period(card) => rsx! {
            Period { card, after_skip }
        },
        Card::Complete {
            bar,
            detail,
            can_add_microcycle,
        } => rsx! {
            Complete { bar, detail, can_add_microcycle }
        },
    }
}

/// The current microcycle or deload.
#[component]
fn Period(card: PeriodCard, after_skip: Signal<Option<AfterSkip>>) -> Element {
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
                                Next { workout, after_skip }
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
                        Piece::Skipped => "skipped",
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
fn Next(workout: NextWorkout, after_skip: Signal<Option<AfterSkip>>) -> Element {
    let mut log = use_context::<Signal<WorkoutLog>>();
    let mut mesocycles = use_context::<Signal<MesocycleLog>>();
    if workout.is_open {
        return rsx! {
            OpenWorkout { name: workout.name, progress: workout.detail, after_skip }
        };
    }
    let name = workout.name.clone();
    let failure = mesocycles.read().failure();

    rsx! {
        div { class: "workout",
            div { class: "state",
                span { class: "detail", "Next workout" }
                button {
                    r#type: "button",
                    class: "link",
                    "aria-label": "Skip {workout.name}",
                    onclick: move |_| {
                        if mesocycles.write().skip(&mut log.write()) {
                            after_skip.set(Some(AfterSkip::Next(name.clone())));
                        }
                    },
                    "Skip"
                }
            }
            FailureMessage { shows: failure == Some(Failure::Skip), text: NOT_SAVED }
            WorkoutName { name: workout.name.clone(), state: "Next workout", after_skip }
            p { class: "detail", {workout.detail.clone()} }
            if workout.can_start {
                StartButton { id: workout.id, name: workout.name.clone(), class: "button go" }
            }
        }
    }
}

/// With `after_skip`, screen readers go here after skipping a workout, and read
/// that first.
#[component]
fn WorkoutName(
    name: String,
    state: &'static str,
    after_skip: Option<Signal<Option<AfterSkip>>>,
) -> Element {
    let skipped = after_skip.and_then(|after_skip| match &*after_skip.read() {
        Some(AfterSkip::Next(name)) => Some(name.clone()),
        _ => None,
    });
    rsx! {
        h3 {
            id: if after_skip.is_some() { NEXT },
            tabindex: -1,
            onblur: move |_| {
                if let Some(mut after_skip) = after_skip {
                    after_skip.set(None);
                }
            },
            if let Some(skipped) = skipped {
                span { class: "visually-hidden", "Skipped {skipped}. {state}: " }
            }
            {name}
        }
    }
}

/// The open workout, in the card of the mesocycle or in one of its own.
#[component]
pub fn OpenWorkout(
    name: String,
    /// How many sets are done.
    progress: String,
    #[props(default)] after_skip: Option<Signal<Option<AfterSkip>>>,
) -> Element {
    let pages = use_context::<WorkoutScreen>();
    const STATE: &str = "Workout in progress";

    rsx! {
        div { class: "workout",
            p { class: "detail", {STATE} }
            WorkoutName { name: name.clone(), state: STATE, after_skip }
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
fn Complete(bar: Vec<Piece>, detail: String, can_add_microcycle: bool) -> Element {
    let mut log = use_context::<Signal<WorkoutLog>>();
    let mut mesocycles = use_context::<Signal<MesocycleLog>>();
    let failure = mesocycles.read().failure();

    rsx! {
        div { class: "card complete",
            Bar { pieces: bar }
            h3 { "Mesocycle complete" }
            p { class: "detail", {detail} }
            button {
                r#type: "button",
                class: "button go",
                onclick: move |_| {
                    if mesocycles.write().finish(&mut log.write()) {
                        scroll_to_top();
                    }
                },
                "Finish mesocycle"
            }
            FailureMessage { shows: failure == Some(Failure::End), text: NOT_SAVED }
            if can_add_microcycle {
                AddMicrocycle {
                    onclick: move |_| {
                        if mesocycles.write().add_microcycle(&mut log.write()) {
                            scroll_to_top();
                        }
                    },
                }
                FailureMessage { shows: failure == Some(Failure::AddMicrocycle), text: NOT_SAVED }
            }
        }
    }
}

/// Also the last row of the card on the page of the mesocycle.
#[component]
pub fn AddMicrocycle(onclick: EventHandler) -> Element {
    rsx! {
        button { r#type: "button", class: "add-row", onclick: move |_| onclick.call(()),
            svg { view_box: "0 0 12 12", "aria-hidden": "true",
                path { d: "M1 6h10M6 1v10" }
            }
            "Add microcycle"
        }
    }
}
