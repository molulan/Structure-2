//! A set of an open exercise, with fields if it is the current one.

use dioxus::prelude::*;

use super::{FailureMessage, NOT_SAVED, Screen, Swipe, field_id};
use crate::{
    log_workout::core::{Failure, Field, NumberText, SetView},
    shared::{
        ui::{ErrorMessage, TextField},
        weight::WEIGHT_ERROR,
    },
};

#[component]
pub fn SetItem(set: SetView) -> Element {
    let Screen {
        mut log,
        mut swiped,
        ..
    } = use_context();
    let SetView { id, number, .. } = set;
    let failure = log.read().failure();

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
                }
            }
        }
        div { id: "error-{id}", role: "status",
            if set.shows_weight_error {
                div { class: "error-message", ErrorMessage { text: WEIGHT_ERROR } }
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
