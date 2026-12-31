//! The page of the active mesocycle.

use dioxus::prelude::*;

use crate::{
    log_mesocycle::core::{MesocycleLog, PeriodState},
    log_workout::core::WorkoutLog,
    shared::ui::{Check, FullScreenPage},
};

/// The id of the current microcycle or deload.
const CURRENT: &str = "current-period";

#[component]
pub fn MesocyclePage(on_close: EventHandler) -> Element {
    let log = use_context::<Signal<WorkoutLog>>();
    let mesocycles = use_context::<Signal<MesocycleLog>>();
    let state = mesocycles.read();
    let Some(page) = state.page_view(&log.read()) else {
        return rsx! {};
    };

    rsx! {
        FullScreenPage {
            class: "active",
            title: page.name,
            back_to: "Train",
            on_close,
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
            }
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
