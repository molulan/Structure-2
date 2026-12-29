//! Temporary: switches between the screens until the app has a main flow. See
//! `shared/decisions.md`.

use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Log,
    Plan,
    Workouts,
    Exercises,
}

impl Tab {
    const ALL: [Self; 4] = [Self::Log, Self::Plan, Self::Workouts, Self::Exercises];

    fn label(self) -> &'static str {
        match self {
            Tab::Log => "Log",
            Tab::Plan => "Plan",
            Tab::Workouts => "Workouts",
            Tab::Exercises => "Exercises",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Tab::Log => "M2.5 12l6 6 13-13",
            Tab::Plan => {
                "M5.5 5h14a2 2 0 0 1 2 2v11a2 2 0 0 1-2 2h-14a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2zM3.5 10.5h18M8.5 2.5v4.5M16.5 2.5v4.5"
            }
            Tab::Workouts => "M9.5 6h12M9.5 12h12M9.5 18h12M3.5 6h.1M3.5 12h.1M3.5 18h.1",
            Tab::Exercises => "M7.5 12h10M6.5 5v14M18.5 5v14M2 8v8M23 8v8",
        }
    }
}

/// Shows the screen of `tab` in `children`, with the tab bar below it.
#[component]
pub fn TabBar(tab: Signal<Tab>, children: Element) -> Element {
    let mut select = move |new_tab| {
        tab.set(new_tab);
        document::eval("scrollTo(0, 0)");
    };

    rsx! {
        style { {include_str!("tab_bar.css")} }
        div { class: "tabs",
            div { class: "tab-screen", {children} }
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
