//! The Back button and gesture on Android.

use dioxus::prelude::*;

/// Calls `on_back` when the user goes back while `is_open` returns true,
/// instead of leaving the app. `is_open` must read a signal.
///
/// `android/MainActivity.kt` catches Back. The web view's history can't be used
/// for it: Chromium skips entries that were added without a tap, such as after
/// a swipe, and going back restores the old scroll position.
pub fn use_back(is_open: impl Fn() -> bool + 'static, on_back: impl FnMut() + Copy + 'static) {
    let is_open = use_memo(is_open);
    use_effect(move || {
        document::eval(&format!("window.androidBack?.setHandled({is_open});"));
    });
    use_future(move || async move {
        let mut on_back = on_back;
        let mut presses = document::eval(
            "window.onAndroidBack = () => dioxus.send(true);
            await new Promise(() => {});",
        );
        while presses.recv::<bool>().await.is_ok() {
            on_back();
        }
    });
}
