use dioxus::prelude::*;

#[path = "../features/create-exercises/mod.rs"]
mod create_exercises;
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
