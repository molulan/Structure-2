//! Renders Plan. State and rules are in `core`.

mod draft;
mod reorder;
mod saved;
mod workout;

use dioxus::prelude::*;
use uuid::Uuid;

use self::{draft::DraftPage, saved::SavedPage};
use super::core::{Failure, Planner, count, length, workout_count};
use crate::{
    create_workouts::core::{describe, describe_aloud},
    shared::{
        data_model::{Mesocycle, SetGroup},
        list::Row,
        ui::{ErrorMessage, RemovedRow, SuccessMessage, scroll_into_view},
    },
};

const NOT_SAVED: &str = "Couldn’t save. Try again.";

/// Call once in the root component. `load` runs when the app starts.
pub fn use_planner_provider(load: impl FnOnce() -> Planner) {
    use_context_provider(|| Signal::new(load()));
}

/// What covers the list.
#[derive(Clone, Copy, PartialEq)]
enum Page {
    /// The mesocycle being built.
    Draft,
    /// Holds the id of a saved mesocycle.
    Saved(Uuid),
}

/// `is_current` is whether its tab shows.
#[component]
pub fn PlanScreen(is_current: bool) -> Element {
    let mut planner = use_context::<Signal<Planner>>();
    let mut page = use_signal(|| None);
    let open = move |new_page| {
        planner.write().open();
        page.set(Some(new_page));
    };
    let close = move |_| {
        planner.write().forget_failure();
        page.set(None);
    };
    use_effect(use_reactive!(|(is_current,)| {
        if !is_current {
            planner.write().forget_failure();
        }
    }));

    rsx! {
        style { {include_str!("style.css")} }
        div { class: "screen plan",
            main { class: "content", inert: if page.read().is_some() { "true" },
                h1 { "Plan" }
                Library { on_open: open }
            }
            match page() {
                Some(Page::Draft) => rsx! {
                    DraftPage { on_close: close }
                },
                Some(Page::Saved(id)) => rsx! {
                    SavedPage { id, on_close: close }
                },
                None => rsx! {},
            }
        }
    }
}

#[component]
fn Library(on_open: EventHandler<Page>) -> Element {
    let mut planner = use_context::<Signal<Planner>>();
    let scroll_to_message = use_scroll_to_message("undo-message");
    let state = planner.read();
    let rows = state.rows();
    let draft = state.draft();
    let is_unfinished = draft.unfinished().is_some();

    rsx! {
        div { class: "messages", role: "status",
            if state.library_load_failed() {
                ErrorMessage { text: "Couldn’t load your saved mesocycles." }
            }
            if state.unfinished_load_failed() {
                ErrorMessage { text: "Couldn’t load your unfinished mesocycle." }
            }
            if let Some(name) = state.saved() {
                SuccessMessage { text: "Saved {name}" }
            }
        }
        if is_unfinished {
            div { class: "card unfinished",
                p { class: "detail", "Not saved yet" }
                h2 {
                    match draft.name().trim() {
                        "" => "New mesocycle",
                        name => name,
                    }
                }
                button {
                    r#type: "button",
                    class: "button go",
                    onclick: move |_| on_open.call(Page::Draft),
                    "Continue"
                }
            }
        }
        if state.is_empty() {
            p { class: "detail", "You have no mesocycles yet." }
        }
        ul { class: "library", role: "list",
            for Row { item: mesocycle, removed } in &rows {
                li { key: "{mesocycle.id}",
                    if *removed {
                        div { class: "card",
                            RemovedRow {
                                name: mesocycle.name.clone(),
                                on_undo: move |_| {
                                    planner.write().undo_delete();
                                    scroll_to_message.call(());
                                },
                            }
                        }
                        Message {
                            id: "undo-message",
                            text: (state.failure() == Some(Failure::Undo)).then(|| NOT_SAVED.into()),
                        }
                    } else {
                        MesocycleCard { mesocycle: Mesocycle::clone(mesocycle), on_open }
                    }
                }
            }
        }
        if !is_unfinished {
            button {
                r#type: "button",
                class: if rows.iter().all(|row| row.removed) { "button go" } else { "button outlined" },
                onclick: move |_| on_open.call(Page::Draft),
                "New mesocycle"
            }
        }
    }
}

#[component]
fn MesocycleCard(mesocycle: Mesocycle, on_open: EventHandler<Page>) -> Element {
    let id = mesocycle.id;

    rsx! {
        button {
            r#type: "button",
            class: "card mesocycle",
            onclick: move |_| on_open.call(Page::Saved(id)),
            span { class: "text",
                span { class: "name", "{mesocycle.name}" }
                span { class: "detail",
                    {length(&mesocycle)}
                    " · "
                    {count(workout_count(&mesocycle.days), "workout")}
                }
            }
            svg { view_box: "0 0 8 14", "aria-hidden": "true",
                path { d: "M1 1l6 6-6 6" }
            }
        }
    }
}

/// A message below what was tapped, if there is one. Each has its own `id`,
/// because more than one can show.
#[component]
fn Message(id: &'static str, text: Option<String>) -> Element {
    rsx! {
        div { role: "status",
            if let Some(text) = text {
                div { id, class: "message-below",
                    ErrorMessage { text }
                }
            }
        }
    }
}

/// Gives what to call after a tap that shows the `Message` with this `id`, to
/// scroll to it. A message that is still there when a page opens doesn't
/// scroll.
fn use_scroll_to_message(id: &'static str) -> Callback {
    let mut taps = use_signal(|| 0);
    use_effect(move || {
        if taps() > 0 {
            scroll_into_view(id);
        }
    });
    use_callback(move |()| taps += 1)
}

/// A line for each group of sets.
#[component]
fn Sets(sets: Vec<SetGroup>) -> Element {
    rsx! {
        for group in sets {
            span { class: "detail sets",
                span { "aria-hidden": "true", {describe(&group)} }
                span { class: "visually-hidden", {describe_aloud(&group)} }
            }
        }
    }
}
