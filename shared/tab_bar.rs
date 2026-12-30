//! Temporary: switches between the screens until the app has a main flow. See
//! `shared/decisions.md`.

use dioxus::prelude::*;

use super::ui::scroll_to_top;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Train,
    Plan,
    Workouts,
}

impl Tab {
    const ALL: [Self; 3] = [Self::Train, Self::Plan, Self::Workouts];

    fn label(self) -> &'static str {
        match self {
            Tab::Train => "Train",
            Tab::Plan => "Plan",
            Tab::Workouts => "Workouts",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Tab::Train => "M2.5 12l6 6 13-13",
            Tab::Plan => {
                "M5.5 5h14a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2h-14a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2zM3.5 10.5h18M8.5 2.5v4.5M16.5 2.5v4.5"
            }
            Tab::Workouts => "M9.5 6h12M9.5 12h12M9.5 18h12M3.5 6h.1M3.5 12h.1M3.5 18h.1",
        }
    }
}

/// `children` are a `TabScreen` for each tab.
#[component]
pub fn TabBar(tab: Signal<Tab>, children: Element) -> Element {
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
                        span { class: "icon",
                            svg { view_box: "0 0 25 24", "aria-hidden": "true",
                                path { d: item.icon() }
                            }
                        }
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
pub fn TabScreen(is_current: bool, children: Element) -> Element {
    rsx! {
        div { class: "tab-screen", class: if is_current { "current" }, {children} }
    }
}
