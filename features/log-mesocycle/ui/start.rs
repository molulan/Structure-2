//! The page of a saved mesocycle, with the button to start it.

use dioxus::prelude::*;
use uuid::Uuid;

use super::AskQuestion;
use crate::{
    create_exercises::core::Exercises,
    log_mesocycle::core::{Failure, MesocycleLog, Question},
    log_workout::core::WorkoutLog,
    plan_mesocycle::{SavedPage, core::Planner},
    shared::ui::ErrorMessage,
};

/// `back_to` is the name of the page below it. `on_started` has to show Train.
#[component]
pub fn StartMesocyclePage(
    id: Uuid,
    back_to: &'static str,
    can_delete: bool,
    on_close: EventHandler,
    on_started: EventHandler,
) -> Element {
    let mut log = use_context::<Signal<WorkoutLog>>();
    let mut mesocycles = use_context::<Signal<MesocycleLog>>();
    let planner = use_context::<Signal<Planner>>();
    let exercises = use_context::<Signal<Exercises>>();
    use_drop(move || mesocycles.write().forget_failure());

    let start = move |_| {
        // Cloned, because closing this page changes the planner.
        let Some(mesocycle) = planner.peek().get(id).cloned() else {
            return;
        };
        let name = |id| {
            let exercises = exercises.peek();
            exercises.get(id).map(|exercise| exercise.name.clone())
        };
        let is_started = mesocycles.write().start(&mesocycle, name, &mut log.write());
        if is_started {
            on_started.call(());
        }
    };
    let state = mesocycles.read();
    let is_asking = matches!(state.question(), Some(Question::Start(_)));

    rsx! {
        SavedPage {
            id,
            back_to,
            can_delete,
            on_close,
            is_covered: is_asking,
            footer: rsx! {
                button { r#type: "button", class: "button go", onclick: start, "Start mesocycle" }
                div { class: "not-started", role: "status",
                    if state.failure() == Some(Failure::Start) {
                        ErrorMessage { text: "Couldn’t start this mesocycle. Try again." }
                    }
                }
            },
        }
        if is_asking {
            AskQuestion {
                on_confirm: move |_| {
                    if mesocycles.write().confirm(&mut log.write()) {
                        on_started.call(());
                    }
                },
            }
        }
    }
}
