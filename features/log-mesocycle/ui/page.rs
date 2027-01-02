//! The page of the active mesocycle.

use dioxus::prelude::*;

use super::card::AddMicrocycle;
use crate::{
    log_mesocycle::core::{Failure, MesocycleLog, PeriodState, Question},
    log_workout::{FailureMessage, NOT_SAVED, core::WorkoutLog},
    shared::ui::{Check, FullScreenPage, keep_in_place},
};

/// The id of the row with "Add microcycle", and its key.
const ADD: &str = "add-microcycle";
/// The id of the current microcycle or deload.
const CURRENT: &str = "current-period";

#[component]
pub fn MesocyclePage(on_close: EventHandler, on_ended: EventHandler) -> Element {
    let mut log = use_context::<Signal<WorkoutLog>>();
    let mut mesocycles = use_context::<Signal<MesocycleLog>>();
    let state = mesocycles.read();
    let Some(page) = state.page_view(&log.read()) else {
        return rsx! {};
    };
    let failure = state.failure();

    rsx! {
        FullScreenPage {
            class: "active",
            title: page.name,
            back_to: "Train",
            on_close,
            is_covered: state.question() == Some(&Question::End),
            p { class: "detail", {page.length} }
            ul { class: "card card-rows", role: "list", onmounted: |_| show_current(),
                for period in page.periods {
                    li {
                        key: "{period.name}",
                        id: if matches!(period.state, PeriodState::Current(_)) { CURRENT },
                        class: "row",
                        class: if period.state == PeriodState::Later { "later" },
                        span { class: "text",
                            span { class: "name", {period.name} }
                            if let PeriodState::Over(count) | PeriodState::Current(count) = &period.state {
                                span { class: "visually-hidden", ", " }
                                span { class: "detail", {count.clone()} }
                            }
                        }
                        if matches!(period.state, PeriodState::Over(_)) {
                            Check {}
                        }
                    }
                }
                if page.can_add_microcycle {
                    li { key: "{ADD}", id: ADD,
                        AddMicrocycle {
                            onclick: move |_| {
                                keep_in_place(ADD, move || {
                                    mesocycles.write().add_microcycle(&mut log.write())
                                })
                            },
                        }
                        FailureMessage {
                            shows: failure == Some(Failure::AddMicrocycle),
                            text: NOT_SAVED,
                        }
                    }
                }
            }
            button {
                r#type: "button",
                class: "button end",
                onclick: move |_| {
                    if mesocycles.write().end(&mut log.write()) {
                        on_ended.call(());
                    }
                },
                "End mesocycle"
            }
            FailureMessage { shows: failure == Some(Failure::End), text: NOT_SAVED }
        }
    }
}

/// Only scrolls if it is out of sight.
fn show_current() {
    document::eval(&format!(
        "const row = document.getElementById({CURRENT:?});
        const screen = row?.closest('.scroll').getBoundingClientRect();
        if (row?.getBoundingClientRect().bottom > screen?.bottom) {{
            row.scrollIntoView({{ block: 'center' }});
        }}"
    ));
}
