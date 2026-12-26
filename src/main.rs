use dioxus::prelude::*;

#[path = "../shared/mod.rs"]
mod shared;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
    }
}
