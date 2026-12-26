//! Interface pieces used by more than one screen.

use dioxus::prelude::*;

/// Render once, before the screens.
#[component]
pub fn SharedStyle() -> Element {
    rsx! {
        style { {include_str!("style.css")} }
    }
}

#[component]
pub fn SuccessMessage(text: String) -> Element {
    rsx! {
        p { class: "message",
            svg { view_box: "0 0 16 16", "aria-hidden": "true",
                path { d: "M1 8l5 5 9-10" }
            }
            span { {text} }
        }
    }
}

#[component]
pub fn ErrorMessage(text: &'static str) -> Element {
    rsx! {
        p { class: "message error",
            svg { view_box: "0 0 16 16", "aria-hidden": "true",
                circle { cx: "8", cy: "8", r: "7" }
                path { d: "M8 4.5v4M8 11.4v.1" }
            }
            span { {text} }
        }
    }
}

pub fn close_keyboard() {
    document::eval("document.activeElement?.blur()");
}
