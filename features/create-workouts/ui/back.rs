//! The Back button and gesture on Android.

use dioxus::{dioxus_core::Task, prelude::*};

/// Calls `on_back` when the user goes back while `is_open` returns true,
/// instead of leaving the app. `is_open` must read a signal.
///
/// Android goes back in the web view's history first, so this adds an entry
/// to it while something is open.
pub fn use_back(is_open: impl Fn() -> bool + 'static, on_back: impl FnMut() + Copy + 'static) {
    let is_open = use_memo(is_open);
    let mut waiting = use_signal(|| None::<Task>);

    use_effect(move || {
        let previous = waiting.write_unchecked().take();
        if let Some(task) = previous {
            task.cancel();
        }
        if !is_open() {
            document::eval("if (history.state === 'open') history.back();");
            return;
        }
        let mut on_back = on_back;
        let task = spawn(async move {
            let mut went_back = document::eval(
                "history.pushState('open', '');
                await new Promise(done => addEventListener('popstate', done, { once: true }));
                dioxus.send(true);",
            );
            if went_back.recv::<bool>().await.is_ok() {
                on_back();
            }
        });
        waiting.set(Some(task));
    });
}
