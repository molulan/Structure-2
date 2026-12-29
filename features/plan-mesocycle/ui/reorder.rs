//! Changing the order of a list. It ends when the page closes.

use dioxus::prelude::*;
use uuid::Uuid;

use crate::shared::list::{Direction, Reordering};

/// The heading of what can be reordered. `children` show below it.
#[component]
pub fn Heading(
    text: &'static str,
    can_reorder: bool,
    reordering: Signal<Reordering>,
    children: Element,
) -> Element {
    rsx! {
        header { class: "section",
            h2 { {text} }
            if can_reorder {
                button {
                    r#type: "button",
                    class: "link",
                    onclick: move |_| {
                        let is_on = reordering.peek().is_on();
                        reordering.write().set(!is_on);
                    },
                    if reordering.read().is_on() { "Done" } else { "Reorder" }
                }
            }
        }
        {children}
    }
}

/// `name` is what they move.
#[component]
pub fn MoveButtons(
    id: Uuid,
    name: String,
    can_move_up: bool,
    can_move_down: bool,
    reordering: Signal<Reordering>,
    on_move: EventHandler<Direction>,
) -> Element {
    rsx! {
        for (direction, can_move, label, icon) in [
            (Direction::Up, can_move_up, "up", "M1 11l7-7 7 7"),
            (Direction::Down, can_move_down, "down", "M1 5l7 7 7-7"),
        ] {
            button {
                key: "{label}",
                r#type: "button",
                class: "move",
                "aria-label": "Move {name} {label}",
                disabled: !can_move,
                onclick: move |_| {
                    on_move.call(direction);
                    reordering.write().moved(id);
                },
                svg { view_box: "0 0 16 16", "aria-hidden": "true",
                    path { d: icon }
                }
            }
        }
    }
}
