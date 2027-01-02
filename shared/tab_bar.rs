//! The tabs at the bottom. What belongs in each is in `shared/decisions.md`, and
//! how they look and work in `shared/design-system/feature.md`.

use dioxus::prelude::*;

use super::{back::use_back, ui::scroll_to_top};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Train,
    Plan,
}

impl Tab {
    const ALL: [Self; 2] = [Self::Train, Self::Plan];

    fn label(self) -> &'static str {
        match self {
            Tab::Train => "Train",
            Tab::Plan => "Plan",
        }
    }
}

/// `children` are a `TabScreen` for each tab.
#[component]
pub fn TabBar(tab: Signal<Tab>, children: Element) -> Element {
    use_back(
        move || *tab.read() != Tab::Train,
        move || tab.set(Tab::Train),
    );
    let mut select = move |new_tab| {
        if new_tab == *tab.peek() {
            scroll_to_top();
        } else {
            tab.set(new_tab);
        }
    };

    rsx! {
        style { {include_str!("tab_bar.css")} }
        div { class: "tabs",
            div { class: "tab-screens", {children} }
            nav { class: "tab-bar", "aria-label": "Screens",
                for item in Tab::ALL {
                    button {
                        key: "{item.label()}",
                        r#type: "button",
                        "aria-current": if tab() == item { "page" },
                        onclick: move |_| select(item),
                        {item.label()}
                    }
                }
            }
        }
    }
}

/// Stays rendered while another tab is current, so that it keeps its place and
/// what is open.
#[component]
pub fn TabScreen(tab: Tab, is_current: bool, children: Element) -> Element {
    rsx! {
        div {
            id: "tab-{tab.label()}",
            class: "tab-screen",
            class: if is_current { "current" },
            {children}
        }
    }
}

/// Also if the tab isn't current yet.
pub fn scroll_tab_to_top(tab: Tab) {
    let id = format!("tab-{}", tab.label());
    document::eval(&format!("document.getElementById({id:?}).scrollTo(0, 0);"));
}
