//! The Back button and gesture on Android.
//!
//! `android/MainActivity.kt` catches Back. The web view's history can't be used
//! for it: Chromium skips entries that were added without a tap, such as after
//! a swipe, and going back restores the old scroll position.

use dioxus::prelude::*;

/// What is open, in the order it opened. Holds what closes it.
#[derive(Debug, PartialEq, Eq)]
struct OpenItems<T>(Vec<T>);

impl<T: PartialEq> OpenItems<T> {
    fn open(&mut self, item: T) {
        self.0.push(item);
    }

    /// Does nothing if the item isn't open.
    fn close(&mut self, item: &T) {
        self.0.retain(|other| other != item);
    }

    /// What going back closes.
    fn last(&self) -> Option<&T> {
        self.0.last()
    }
}

#[derive(Clone, Copy)]
struct Open(Signal<OpenItems<Callback>>);

/// Call once in the root component, before anything calls `use_back`.
pub fn use_back_provider() {
    let Open(open) = use_context_provider(|| Open(Signal::new(OpenItems(Vec::new()))));
    let is_open = use_memo(move || open.read().last().is_some());
    use_effect(move || {
        document::eval(&format!("window.androidBack?.setHandled({is_open});"));
    });
    use_future(move || async move {
        let mut presses = document::eval(
            "window.onAndroidBack = () => dioxus.send(true);
            await new Promise(() => {});",
        );
        while presses.recv::<bool>().await.is_ok() {
            let last = open.peek().last().copied();
            if let Some(close) = last {
                close.call(());
            }
        }
    });
}

/// Calls `on_back` when the user goes back while `is_open` returns true,
/// instead of leaving the app. `is_open` must read a signal if it can change.
///
/// Going back only closes what opened last.
pub fn use_back(is_open: impl Fn() -> bool + 'static, mut on_back: impl FnMut() + 'static) {
    let Open(mut open) = use_context();
    let close = use_callback(move |()| on_back());
    let mut remove = move || open.write().close(&close);
    let is_open = use_memo(is_open);
    use_effect(move || {
        if is_open() {
            open.write().open(close);
        } else {
            remove();
        }
    });
    use_drop(remove);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn going_back_closes_what_opened_last() {
        let mut items = OpenItems(Vec::new());
        assert_eq!(items.last(), None);
        for item in ["page", "list", "question"] {
            items.open(item);
            assert_eq!(items.last(), Some(&item));
        }
        for (item, below) in [
            ("question", Some(&"list")),
            ("list", Some(&"page")),
            ("page", None),
        ] {
            items.close(&item);
            assert_eq!(items.last(), below);
        }
    }

    #[test]
    fn closing_something_below_keeps_what_opened_last() {
        let mut items = OpenItems(vec!["page", "menu", "question"]);
        items.close(&"menu");
        items.close(&"menu");
        assert_eq!(items, OpenItems(vec!["page", "question"]));
        // Opening it again puts it on top.
        items.open("menu");
        assert_eq!(items.last(), Some(&"menu"));
    }
}
