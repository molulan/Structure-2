//! Asks before finishing early, discarding or deleting logged sets.

use dioxus::prelude::*;

use super::{Screen, scroll_to_top_when_closed};
use crate::log_workout::core::Question;

#[component]
pub fn QuestionDialog(question: Question) -> Element {
    let Screen { mut log, .. } = use_context();
    let text = question.text();
    let is_destructive = !matches!(question, Question::Finish { .. });

    rsx! {
        div { class: "backdrop",
            div {
                class: "dialog",
                role: "alertdialog",
                tabindex: -1,
                "aria-modal": "true",
                "aria-labelledby": "question-title",
                "aria-describedby": "question-detail",
                // Moves screen readers to it, and closes the keyboard.
                onmounted: |event: MountedEvent| async move {
                    let _ = event.set_focus(true).await;
                },
                h2 { id: "question-title", {text.title} }
                p { id: "question-detail", {text.detail} }
                button {
                    r#type: "button",
                    class: "keep",
                    onclick: move |_| log.write().cancel(),
                    {text.cancel}
                }
                button {
                    r#type: "button",
                    class: if is_destructive { "go-on destructive" } else { "go-on" },
                    onclick: move |_| {
                        log.write().confirm();
                        scroll_to_top_when_closed(log);
                    },
                    {text.confirm}
                }
            }
        }
    }
}
