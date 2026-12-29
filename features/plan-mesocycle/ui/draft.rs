//! The overview of the mesocycle being built.

use dioxus::prelude::*;

use super::{Message, use_scroll_to_message};
use crate::{
    plan_mesocycle::core::{
        DayRow, Draft, Failure, Planner, Problem, WRONG_MICROCYCLES, count, workout_count,
    },
    shared::ui::{ErrorMessage, FullScreenPage, QuestionDialog, TextField},
};

/// The key of the row with the buttons to add a day.
const ADD: &str = "add";

/// What covers the overview.
#[derive(Clone, Copy, PartialEq)]
enum Page {
    /// Asks before discarding the mesocycle.
    Discard,
}

#[component]
pub fn DraftPage(on_close: EventHandler) -> Element {
    let mut planner = use_context::<Signal<Planner>>();
    let mut page = use_signal(|| None);
    let close = move |_| page.set(None);
    use_keeping_at_the_end(planner);

    let scroll_to_failed_discard = use_scroll_to_message("discard-message");
    let mut discard = move || {
        page.set(None);
        if planner.write().discard() {
            on_close.call(());
        } else {
            scroll_to_failed_discard.call(());
        }
    };
    let ask_to_discard = move |_| {
        if planner.peek().draft().unfinished().is_some() {
            planner.write().forget_failure_of(Failure::Discard);
            page.set(Some(Page::Discard));
        } else {
            discard();
        }
    };

    let state = planner.read();
    let draft = state.draft();
    let failure = |failure, text: &str| (state.failure() == Some(failure)).then(|| text.into());

    rsx! {
        FullScreenPage {
            class: "building",
            title: "New mesocycle",
            back_to: "Plan",
            on_close,
            is_covered: page.read().is_some(),
            footer: not_kept(&state),
            Fields {}
            header { class: "section",
                h2 { "Microcycle" }
            }
            if draft.days().is_empty() {
                p { class: "detail", "The workouts and rest days that repeat." }
            } else {
                p { class: "detail",
                    {count(draft.days().len(), "day")}
                    " · "
                    {count(workout_count(draft.days()), "workout")}
                }
            }
            ul { class: "card card-rows", role: "list",
                for row in draft.day_rows() {
                    li { key: "{row.day.id()}",
                        div { class: "row",
                            DayText { row }
                        }
                    }
                }
                li { key: "{ADD}", id: "add-day", class: "halves",
                    for (text, add) in [
                        ("Workout", Draft::add_workout as fn(&mut Draft)),
                        ("Rest day", Draft::add_rest_day),
                    ] {
                        button {
                            key: "{text}",
                            r#type: "button",
                            class: "add-row",
                            "aria-label": "Add {text}",
                            disabled: !draft.can_add_day(),
                            onclick: move |_| add_day(planner, add),
                            svg { view_box: "0 0 12 12", "aria-hidden": "true",
                                path { d: "M1 6h10M6 1v10" }
                            }
                            {text}
                        }
                    }
                }
            }
            button {
                r#type: "button",
                class: "button destructive discard",
                onclick: ask_to_discard,
                "Discard mesocycle"
            }
            Message {
                id: "discard-message",
                text: failure(Failure::Discard, "Couldn’t discard this mesocycle. Try again."),
            }
        }
        match page() {
            Some(Page::Discard) => rsx! {
                QuestionDialog {
                    title: "Discard this mesocycle?",
                    detail: "What you have filled in will be lost.",
                    cancel: "Keep editing",
                    confirm: "Discard",
                    is_destructive: true,
                    on_cancel: close,
                    on_confirm: move |_| discard(),
                }
            },
            None => rsx! {},
        }
    }
}

/// The name, the length and the deload.
#[component]
fn Fields() -> Element {
    let mut planner = use_context::<Signal<Planner>>();
    let keep_soon = use_keep_soon(planner);
    let state = planner.read();
    let draft = state.draft();
    let wrong = draft.is_marked(Problem::WrongMicrocycles);

    rsx! {
        div { class: "card card-rows",
            div { class: "field-row",
                label { r#for: "mesocycle-name", "Name" }
                TextField {
                    id: "mesocycle-name",
                    class: "field",
                    placeholder: "E.g. Strength block",
                    autocapitalize: "sentences",
                    text: draft.name(),
                    on_text: move |name| {
                        planner.write().type_in(|draft| draft.set_name(name));
                        keep_soon.call(());
                    },
                }
            }
            div { class: "field-row",
                label { r#for: "microcycles", "Microcycles" }
                TextField {
                    id: "microcycles",
                    class: if wrong { "field number invalid" } else { "field number" },
                    aria_invalid: if wrong { "true" },
                    aria_describedby: if wrong { "microcycles-error" },
                    inputmode: "numeric",
                    text: draft.microcycles(),
                    on_text: move |text: String| {
                        planner.write().type_in(|draft| draft.set_microcycles(&text));
                        keep_soon.call(());
                    },
                    on_leave: move |_| planner.write().change(Draft::leave_microcycles),
                }
                if wrong {
                    div { id: "microcycles-error", class: "field-error", role: "status",
                        ErrorMessage { text: WRONG_MICROCYCLES }
                    }
                }
            }
            div { class: "field-row",
                span { "aria-hidden": "true", "Deload afterwards" }
                div { class: "segments", role: "group", "aria-label": "Deload afterwards",
                    for (deload, text) in [(true, "Yes"), (false, "No")] {
                        button {
                            key: "{text}",
                            r#type: "button",
                            "aria-pressed": if draft.deload() == deload { "true" } else { "false" },
                            onclick: move |_| planner.write().change(|draft| draft.set_deload(deload)),
                            {text}
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DayText(row: DayRow) -> Element {
    if row.day.workout().is_none() {
        return rsx! {
            span { class: "text rest", {row.name} }
        };
    };

    rsx! {
        span { class: "text",
            span { class: "name", {row.name} }
            span { class: "detail", "No exercises yet" }
        }
    }
}

/// Keeps the buttons to add a day in place by scrolling, so that they can be
/// tapped again.
fn add_day(mut planner: Signal<Planner>, add: fn(&mut Draft)) {
    spawn(async move {
        let mut script = document::eval(
            "const buttons = document.getElementById('add-day');
            const top = buttons.getBoundingClientRect().top;
            const added = new Promise(resolve => {
                new MutationObserver((_, observer) => {
                    observer.disconnect();
                    resolve();
                }).observe(buttons.parentElement, { childList: true });
            });
            dioxus.send(true);
            await added;
            buttons.closest('.scroll').scrollBy(0, buttons.getBoundingClientRect().top - top);",
        );
        let _ = script.recv::<bool>().await;
        planner.write().change(add);
    });
}

/// The warning at the bottom of the page while the draft can't be stored.
fn not_kept(planner: &Planner) -> Option<Element> {
    planner.keep_failed().then(|| {
        rsx! {
            div { class: "not-kept", role: "status",
                ErrorMessage { text: "Couldn’t keep this. It may be lost when the app closes." }
            }
        }
    })
}

/// Gives what to call after typing. Stores the draft half a second later, with
/// everything typed until then.
fn use_keep_soon(mut planner: Signal<Planner>) -> Callback {
    let mut is_waiting = use_signal(|| false);
    use_callback(move |()| {
        if is_waiting.replace(true) {
            return;
        }
        spawn(async move {
            let _ = document::eval("await new Promise(done => setTimeout(done, 500));").await;
            is_waiting.set(false);
            planner.write().keep();
        });
    })
}

/// Stores what was typed last when the page closes.
fn use_keeping_at_the_end(mut planner: Signal<Planner>) {
    use_drop(move || planner.write().keep());
}
