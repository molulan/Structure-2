//! A set of an open exercise, with fields if it is the current one.

use dioxus::prelude::*;

use super::{FailureMessage, NOT_SAVED, Screen, Swipe, field_id, scroll_into_view, set_id};
use crate::{
    log_workout::core::{EMPTY, Failure, Field, NumberText, RirChoices, SetView},
    shared::{
        ui::{Check, ErrorMessage, TextField, close_keyboard},
        weight::WEIGHT_ERROR,
    },
};

#[component]
pub fn SetItem(set: SetView) -> Element {
    let Screen {
        mut log,
        mut swiped,
        mut focus,
        ..
    } = use_context();
    let SetView { id, number, .. } = set;
    let failure = log.read().failure();
    let choices = log.read().rir_choices().filter(|_| set.is_current);

    // With its messages, which can be out of sight. Not if the user went on to
    // another set.
    let show = move || {
        let log = log.peek();
        if log.current() == Some(id) || log.failure() == Some(Failure::Set(id)) {
            scroll_into_view(&set_id(id));
        }
    };
    let done = move |_| {
        let next = log.write().done(id);
        // Nothing else scrolls if the message already showed.
        show();
        let Some(field) = next else {
            close_keyboard();
            return;
        };
        let current = log.peek().current();
        focus.set(current.map(|current| (current, field)));
    };

    rsx! {
        Swipe {
            id,
            name: "set {number}",
            on_delete: move |_| {
                swiped.set(None);
                log.write().delete_set(id);
            },
            div {
                class: if set.is_current { "set current" } else { "set" },
                role: "group",
                "aria-label": "Set {number}",
                "aria-current": if set.is_current { "step" },
                span { class: "number", "aria-hidden": "true", "{number}" }
                div { class: "values",
                    NumberValue {
                        set: set.clone(),
                        field: Field::Reps,
                        typed: set.reps.clone(),
                        text: set.reps_text(),
                    }
                    NumberValue {
                        set: set.clone(),
                        field: Field::Weight,
                        typed: set.weight.clone(),
                        text: set.weight_text(),
                    }
                    Rir { set: set.clone(), is_open: choices.is_some() }
                }
                button {
                    r#type: "button",
                    class: if set.can_log { "done ready" } else { "done" },
                    "aria-label": "Set {number} done",
                    "aria-pressed": if set.is_logged { "true" } else { "false" },
                    // Keeps the keyboard open when reps are typed next.
                    onmousedown: |event| event.prevent_default(),
                    onclick: done,
                    if set.is_logged {
                        Check {}
                    } else {
                        span { class: "circle" }
                    }
                }
            }
        }
        if let Some(choices) = choices {
            RirPicker { set: set.clone(), choices }
        }
        div { id: "error-{id}", role: "status",
            if set.shows_weight_error {
                div {
                    class: "error-message",
                    onmounted: move |_| show(),
                    ErrorMessage { text: WEIGHT_ERROR }
                }
            }
            if set.shows_rir_error {
                div {
                    class: "error-message",
                    onmounted: move |_| show(),
                    ErrorMessage { text: "Pick a RIR." }
                }
            }
        }
        FailureMessage { shows: failure == Some(Failure::Set(id)), text: NOT_SAVED }
    }
}

/// A field in the current set, and otherwise a button to make it that.
#[component]
fn NumberValue(set: SetView, field: Field, typed: String, text: NumberText) -> Element {
    let Screen {
        mut log, mut focus, ..
    } = use_context();
    let id = set.id;
    let shown = match typed.as_str() {
        "" => text.placeholder.clone(),
        _ => typed.clone(),
    };
    let class = match field {
        Field::Reps => "reps",
        Field::Weight => "weight",
    };

    if !set.is_current {
        return rsx! {
            button {
                r#type: "button",
                class: "value {class}",
                "aria-label": text.aloud,
                onclick: move |_| {
                    log.write().select(id);
                    focus.set(Some((id, field)));
                },
                {shown}
                Unit { text: text.unit }
            }
        };
    }

    let is_weight = field == Field::Weight;
    let has_error = is_weight && set.shows_weight_error;
    let state = match () {
        _ if has_error => "invalid",
        _ if is_weight && set.weight_is_filled_in => "muted",
        _ => "",
    };
    rsx! {
        // Tapping the unit also goes to the field.
        label { class: "value {class} {state}",
            // As wide as its text, so the unit is right behind it.
            span { class: "input", "data-text": "{shown}",
                TextField {
                    id: field_id(id, field),
                    inputmode: match field {
                        Field::Reps => "numeric",
                        Field::Weight => "decimal",
                    },
                    placeholder: text.placeholder,
                    aria_label: text.field_aloud,
                    aria_invalid: if has_error { "true" },
                    aria_describedby: if has_error { "error-{id}" },
                    text: typed,
                    on_text: move |text: String| log.write().set_text(id, field, &text),
                    on_leave: move |_| {
                        if field == Field::Weight {
                            log.write().leave_weight(id);
                        }
                    },
                    select_on_focus: true,
                }
            }
            Unit { text: text.unit }
        }
    }
}

#[component]
fn Unit(text: &'static str) -> Element {
    rsx! {
        if !text.is_empty() {
            span { class: "unit", "aria-hidden": "true", {text} }
        }
    }
}

#[component]
fn Rir(set: SetView, is_open: bool) -> Element {
    let Screen { mut log, .. } = use_context();
    let id = set.id;

    rsx! {
        button {
            r#type: "button",
            class: "value rir",
            class: if is_open {
                "open"
            } else if set.shows_rir_error {
                "invalid"
            },
            "aria-describedby": if set.shows_rir_error { "error-{id}" },
            "aria-label": set.rir_aloud(),
            "aria-expanded": if is_open { "true" } else { "false" },
            onclick: move |_| {
                close_keyboard();
                log.write().choose_rir(id);
            },
            match set.rir {
                Some(rir) => rsx! {
                    Unit { text: "RIR" }
                    span { class: if set.rir_is_filled_in { "muted" }, "{rir}" }
                },
                None => rsx! {
                    span { class: "muted", {EMPTY} }
                },
            }
        }
    }
}

#[component]
fn RirPicker(set: SetView, choices: RirChoices) -> Element {
    let Screen { mut log, .. } = use_context();
    let id = set.id;
    let other = choices.other();
    let switch = rsx! {
        button {
            r#type: "button",
            class: if other == RirChoices::From6To10 { "choice" } else { "choice low" },
            "aria-label": other.aloud(),
            onclick: move |_| log.write().show_rir_choices(other),
            {other.label()}
        }
    };

    rsx! {
        div { class: "rir-anchor",
            div {
                id: "rir-choices",
                class: "rir-choices",
                role: "group",
                "aria-labelledby": "rir-question",
                onmounted: |_| scroll_into_view("rir-choices"),
                div { class: "question",
                    span { id: "rir-question", "How many reps did you have left?" }
                    if !set.needs_rir {
                        button {
                            r#type: "button",
                            "aria-pressed": if set.rir.is_none() { "true" } else { "false" },
                            onclick: move |_| log.write().set_rir(id, None),
                            "None"
                        }
                    }
                }
                div { class: "choices",
                    if choices == RirChoices::From0To5 {
                        {switch.clone()}
                    }
                    for &rir in choices.values() {
                        button {
                            key: "{rir}",
                            r#type: "button",
                            class: "choice rir-{rir}",
                            "aria-pressed": if set.rir == Some(rir) { "true" } else { "false" },
                            onclick: move |_| log.write().set_rir(id, Some(rir)),
                            "{rir}"
                        }
                    }
                    if choices == RirChoices::From6To10 {
                        {switch}
                    }
                }
            }
        }
    }
}
