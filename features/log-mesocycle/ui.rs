//! Renders Train, with the active mesocycle at the top. State and rules are in
//! `core`.

mod card;
mod page;
mod start;

use dioxus::prelude::*;
use uuid::Uuid;

pub use self::start::StartMesocyclePage;
use self::{card::ActiveCard, page::MesocyclePage};
use super::core::MesocycleLog;
use crate::{
    log_workout::{START, WorkoutPages, core::WorkoutLog, use_workout_pages},
    plan_mesocycle::{MesocycleCard, core::Planner, use_open_draft},
    shared::ui::{QuestionDialog, SuccessMessage, scroll_to_top},
};

/// Call once in the root component. `load` runs when the app starts.
pub fn use_mesocycle_log_provider(load: impl FnOnce() -> MesocycleLog) {
    use_context_provider(|| Signal::new(load()));
}

/// What covers Train, apart from the `WorkoutPages`.
#[derive(Clone, Copy, PartialEq)]
enum Page {
    /// Holds the id of a mesocycle in the library.
    Saved(Uuid),
    /// The active mesocycle.
    Active,
}

/// `is_current` is whether its tab shows. `on_plan` goes to the other tab.
#[component]
pub fn TrainScreen(is_current: bool, on_plan: EventHandler) -> Element {
    let mut log = use_context::<Signal<WorkoutLog>>();
    let mut mesocycles = use_context::<Signal<MesocycleLog>>();
    let mut page = use_signal(|| None);
    let workout_pages =
        use_workout_pages(move |()| mesocycles.peek().workout_finished(&mut log.write()));
    let has_page = move || page.read().is_some() || workout_pages.has_page();
    use_effect(use_reactive!(|(is_current,)| {
        // Also when a page or the other tab closes.
        let _ = (is_current, has_page());
        mesocycles.write().forget_failure();
        log.write().forget_failure();
    }));
    let show_train = move |()| {
        page.set(None);
        scroll_to_top();
    };

    let state = mesocycles.read();
    let workouts = log.read();
    let active = state.active_view(&workouts);
    rsx! {
        style { {include_str!("style.css")} }
        div { class: "screen train",
            main { class: "content", inert: if has_page() { "true" },
                h1 { class: "visually-hidden", "Train" }
                if state.shows_open_workout_apart(&workouts) && let Some(workout) = workouts.workout() {
                    div { class: "card apart",
                        card::OpenWorkout { name: workout.name.clone(), progress: workout.progress() }
                    }
                }
                if let Some(active) = &active {
                    h2 {
                        button {
                            r#type: "button",
                            class: "title",
                            onclick: move |_| page.set(Some(Page::Active)),
                            span { class: "name", {active.name.clone()} }
                            svg { view_box: "0 0 8 14", "aria-hidden": "true",
                                path { d: "M1 1l6 6-6 6" }
                            }
                            span { class: "detail", {active.detail.clone()} }
                        }
                    }
                } else {
                    NoMesocycle {}
                }
                Notes {}
                if let Some(active) = active {
                    ActiveCard { card: active.card }
                } else {
                    Library { on_open: move |id| page.set(Some(Page::Saved(id))), on_plan }
                }
                if workouts.open().is_none() {
                    button {
                        r#type: "button",
                        class: "button",
                        onclick: move |_| workout_pages.open_list(),
                        {START}
                    }
                }
            }
            match page() {
                Some(Page::Saved(id)) => rsx! {
                    // For the styles of the page of a saved mesocycle.
                    div { class: "plan",
                        StartMesocyclePage {
                            id,
                            back_to: "Train",
                            can_delete: false,
                            on_close: move |_| page.set(None),
                            on_started: show_train,
                        }
                    }
                },
                Some(Page::Active) => rsx! {
                    MesocyclePage { on_close: move |_| page.set(None) }
                },
                None => rsx! {},
            }
        }
        WorkoutPages {}
    }
}

/// The title of Train without an active mesocycle.
#[component]
fn NoMesocycle() -> Element {
    let planner = use_context::<Signal<Planner>>();
    rsx! {
        h2 { "No active mesocycle" }
        p { class: "detail",
            if planner.read().newest_first().next().is_some() {
                "Pick one to start."
            } else {
                "Plan one first, then start it here."
            }
        }
    }
}

/// What the user did last.
#[component]
fn Notes() -> Element {
    let log = use_context::<Signal<WorkoutLog>>();
    let log = log.read();

    rsx! {
        div { class: "notes", role: "status",
            if let Some(message) = log.message() {
                SuccessMessage { text: message.text.clone(), more: message.detail.clone() }
            }
        }
    }
}

/// The saved mesocycles to start one of. `on_open` gets the id of one.
#[component]
fn Library(on_open: EventHandler<Uuid>, on_plan: EventHandler) -> Element {
    let mut planner = use_context::<Signal<Planner>>();
    let open_draft = use_open_draft();
    let state = planner.read();
    let mut mesocycles = state.newest_first().peekable();

    rsx! {
        if mesocycles.peek().is_none() {
            button {
                r#type: "button",
                class: "button go",
                onclick: move |_| {
                    open_draft.call(());
                    on_plan.call(());
                },
                "Plan a mesocycle"
            }
        }
        // For the styles of the cards.
        ul { class: "plan", role: "list",
            for mesocycle in mesocycles {
                li { key: "{mesocycle.id}",
                    MesocycleCard {
                        mesocycle: mesocycle.clone(),
                        on_open: move |id| {
                            planner.write().open();
                            on_open.call(id);
                        },
                    }
                }
            }
        }
    }
}

/// Asks the question that is open. `on_confirm` has to do what it is about.
#[component]
fn AskQuestion(on_confirm: EventHandler) -> Element {
    let log = use_context::<Signal<WorkoutLog>>();
    let mut mesocycles = use_context::<Signal<MesocycleLog>>();
    let Some(text) = mesocycles.read().question_text(&log.read()) else {
        return rsx! {};
    };

    rsx! {
        QuestionDialog {
            title: text.title,
            detail: text.detail,
            cancel: text.cancel,
            confirm: text.confirm,
            is_destructive: false,
            on_cancel: move |_| mesocycles.write().cancel(),
            on_confirm,
        }
    }
}
