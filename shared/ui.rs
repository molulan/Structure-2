//! Interface pieces used by more than one screen.

use dioxus::prelude::*;
use uuid::Uuid;

use super::back::use_back;

/// Render once, before the screens.
#[component]
pub fn SharedStyle() -> Element {
    rsx! {
        style { {include_str!("style.css")} }
    }
}

#[component]
pub fn SuccessMessage(
    text: String,
    /// On a line of its own.
    #[props(default)]
    more: Option<String>,
) -> Element {
    rsx! {
        p { class: "message",
            span { class: "icon", "aria-hidden": "true",
                svg { view_box: "0 0 16 16",
                    path { d: "M1 8l5 5 9-10" }
                }
            }
            span {
                {text}
                if let Some(more) = more {
                    br {}
                    {more}
                }
            }
        }
    }
}

/// The green mark for what is done.
#[component]
pub fn Check() -> Element {
    rsx! {
        svg { class: "check", view_box: "0 0 28 28", "aria-hidden": "true",
            circle { cx: "14", cy: "14", r: "14" }
            path { d: "M9 14.5l3.5 3.5 7-8" }
        }
    }
}

#[component]
pub fn ErrorMessage(
    #[props(into)] text: String,
    /// What it means, on a line of its own.
    #[props(default)]
    detail: Option<&'static str>,
) -> Element {
    rsx! {
        p { class: "message error",
            span { class: "icon", "aria-hidden": "true",
                svg { view_box: "0 0 16 16",
                    circle { cx: "8", cy: "8", r: "7" }
                    path { d: "M8 4.5v4M8 11.4v.1" }
                }
            }
            span {
                {text}
                if let Some(detail) = detail {
                    span { class: "detail", {detail} }
                }
            }
        }
    }
}

/// Takes the place of what was removed. `name` is what that was.
#[component]
pub fn RemovedRow(
    name: String,
    /// On a line of its own.
    #[props(default)]
    detail: Option<&'static str>,
    on_undo: EventHandler,
) -> Element {
    rsx! {
        div { class: "removed",
            span { role: "status",
                "Removed {name}"
                if let Some(detail) = detail {
                    span { class: "detail", {detail} }
                }
            }
            button {
                r#type: "button",
                class: "link",
                "aria-label": "Undo removing {name}",
                onclick: move |_| on_undo.call(()),
                "Undo"
            }
        }
    }
}

/// Covers the screen until `on_close`, also with Back, with "Cancel" at the
/// top. `footer` stays below what scrolls. `class` is for the styles of the
/// feature.
///
/// With `back_to`, the name of the page below it, the top has a way back there
/// instead of "Cancel".
#[component]
pub fn FullScreenPage(
    class: &'static str,
    title: String,
    on_close: EventHandler,
    #[props(default)] back_to: Option<&'static str>,
    #[props(default)] footer: Option<Element>,
    /// Whether another page is open on top of it.
    #[props(default)]
    is_covered: bool,
    /// While this is false, the page can't be seen but stays rendered, so that
    /// it is where it was left when it opens again.
    #[props(default = true)]
    is_open: bool,
    children: Element,
) -> Element {
    let title_id = use_hook(|| format!("title-{}", Uuid::new_v4()));
    let is_shown = use_memo(use_reactive!(|(is_open,)| is_open));
    use_back(move || *is_shown.read(), move || on_close.call(()));
    use_effect({
        let title_id = title_id.clone();
        move || {
            if is_shown() {
                focus_in_place(&title_id);
            }
        }
    });

    rsx! {
        div {
            class: "page {class}",
            class: if !is_open { "closed" },
            role: "dialog",
            "aria-modal": if is_open { "true" },
            "aria-label": title.clone(),
            inert: if is_covered { "true" },
            div { class: "scroll",
                div { class: "content",
                    if let Some(back_to) = back_to {
                        button {
                            r#type: "button",
                            class: "link back",
                            onclick: move |_| on_close.call(()),
                            svg { view_box: "0 0 10 16", "aria-hidden": "true",
                                path { d: "M8 1l-7 7 7 7" }
                            }
                            {back_to}
                        }
                    }
                    header {
                        h1 { id: "{title_id}", tabindex: -1, {title.clone()} }
                        if back_to.is_none() {
                            button {
                                r#type: "button",
                                class: "link",
                                onclick: move |_| on_close.call(()),
                                "Cancel"
                            }
                        }
                    }
                    {children}
                }
            }
            if let Some(footer) = footer {
                footer {
                    div { class: "content", {footer} }
                }
            }
        }
    }
}

/// Covers the screen to ask before something that can't be undone. The first
/// button is the safe answer, and the same as Back unless there is `on_back`.
#[component]
pub fn QuestionDialog(
    title: String,
    detail: String,
    cancel: String,
    confirm: String,
    /// Whether confirming deletes or discards something.
    is_destructive: bool,
    on_cancel: EventHandler,
    on_confirm: EventHandler,
    #[props(default)] on_back: Option<EventHandler>,
) -> Element {
    use_back(|| true, move || on_back.unwrap_or(on_cancel).call(()));
    // Also when another question takes its place.
    let shown = title.clone();
    use_effect(use_reactive!(|(shown,)| {
        let _ = shown;
        focus_in_place("question");
    }));

    rsx! {
        div { class: "backdrop",
            div {
                id: "question",
                class: "dialog",
                role: "alertdialog",
                tabindex: -1,
                "aria-modal": "true",
                "aria-labelledby": "question-title",
                "aria-describedby": "question-detail",
                h2 { id: "question-title", {title} }
                p { id: "question-detail", class: "detail", {detail} }
                button {
                    r#type: "button",
                    class: "button filled",
                    onclick: move |_| on_cancel.call(()),
                    {cancel}
                }
                button {
                    r#type: "button",
                    class: if is_destructive { "button destructive" } else { "button" },
                    onclick: move |_| on_confirm.call(()),
                    {confirm}
                }
            }
        }
    }
}

/// "···" on a row, which opens a menu with `children`, a `MenuItem` for each
/// thing that can be done with it. The row needs `position: relative`. `name`
/// is what the row is about.
#[component]
pub fn RowMenu(name: String, children: Element) -> Element {
    let mut is_open = use_signal(|| false);
    use_back(move || *is_open.read(), move || is_open.set(false));
    let id = use_hook(|| format!("menu-{}", Uuid::new_v4()));

    rsx! {
        button {
            r#type: "button",
            class: "more",
            "aria-label": "More for {name}",
            "aria-expanded": if is_open() { "true" } else { "false" },
            onclick: move |_| is_open.set(true),
            svg { view_box: "0 0 16 16", "aria-hidden": "true",
                path { d: "M2 8h.01M8 8h.01M14 8h.01" }
            }
        }
        if is_open() {
            // Catches taps next to the menu.
            div { class: "menu-cover", onclick: move |_| is_open.set(false) }
            div {
                id: "{id}",
                class: "card card-rows menu",
                role: "group",
                "aria-label": "More for {name}",
                tabindex: -1,
                onmounted: {
                    let id = id.clone();
                    move |_| place_menu(&id)
                },
                onclick: move |_| is_open.set(false),
                {children}
            }
        }
    }
}

/// Opens the menu above "···" if there is no room below it. It can't be seen
/// before that.
fn place_menu(id: &str) {
    document::eval(&format!(
        "const menu = document.getElementById({id:?});
        const page = menu.closest('.scroll').getBoundingClientRect();
        if (menu.getBoundingClientRect().bottom > page.bottom - 8) menu.classList.add('above');
        menu.classList.add('placed');
        menu.scrollIntoView({{ block: 'nearest' }});
        menu.focus({{ preventScroll: true }});"
    ));
}

#[component]
pub fn MenuItem(
    text: &'static str,
    #[props(default)] is_destructive: bool,
    #[props(default)] disabled: bool,
    onclick: EventHandler,
) -> Element {
    rsx! {
        button {
            r#type: "button",
            class: if is_destructive { "destructive" },
            disabled,
            onclick: move |_| onclick.call(()),
            {text}
        }
    }
}

/// Something that was begun, in the place of the button to begin it.
#[component]
pub fn ContinueCard(
    /// Above the name, such as "Not saved yet".
    state: &'static str,
    name: String,
    on_continue: EventHandler,
) -> Element {
    rsx! {
        div { class: "card continue",
            p { class: "detail", {state} }
            h2 { {name} }
            button {
                r#type: "button",
                class: "button go",
                onclick: move |_| on_continue.call(()),
                "Continue"
            }
        }
    }
}

/// Moves screen readers there and closes the keyboard, without scrolling.
pub fn focus_in_place(id: &str) {
    document::eval(&format!(
        "document.getElementById({id:?})?.focus({{ preventScroll: true }});"
    ));
}

/// A field for one line of text. `text` is what the app holds, and may differ
/// from what was typed: `on_text` can leave out what does not fit.
///
/// Writes to the field only when the two differ. Writing after every key, as
/// `value` on an `input` does, moves the cursor and loses fast keys.
#[component]
pub fn TextField(
    id: String,
    text: String,
    on_text: EventHandler<String>,
    /// Called when the user leaves the field.
    #[props(default)]
    on_leave: EventHandler,
    /// Selects the text when the user enters the field, so typing replaces it.
    #[props(default)]
    select_on_focus: bool,
    #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
    let initial = use_hook(|| text.clone());
    let mut shown = use_signal(|| initial.clone());

    use_effect({
        let id = id.clone();
        use_reactive!(|(text,)| {
            if *shown.read() != text {
                replace_text(&id, &text);
                shown.set(text);
            }
        })
    });

    rsx! {
        input {
            id: "{id}",
            r#type: "text",
            autocomplete: "off",
            "autocorrect": "off",
            "enterkeyhint": "done",
            initial_value: initial,
            oninput: move |event| {
                shown.set(event.value());
                on_text.call(event.value());
            },
            onfocus: move |_| {
                if select_on_focus {
                    document::eval("document.activeElement.select()");
                }
            },
            onblur: move |_| on_leave.call(()),
            onkeydown: move |event| {
                if event.key() == Key::Enter {
                    close_keyboard();
                }
            },
            ..attributes,
        }
    }
}

/// A field that opens the phone's own picker to choose one of `labels`.
/// `picked` and what `on_pick` gets are empty if nothing is picked. `none` is
/// how the picker calls that.
#[component]
pub fn PickerField(
    id: &'static str,
    labels: Vec<&'static str>,
    picked: &'static str,
    on_pick: EventHandler<String>,
    #[props(default = "Select")] none: &'static str,
    #[props(default = "field")] class: &'static str,
    /// For a field without a label of its own.
    #[props(default)]
    aria_label: Option<&'static str>,
) -> Element {
    // Android also gives a select `:focus-visible` after a tap on it or its
    // label. After Tab, the field that gets the focus gets the key up.
    let mut by_keyboard = use_signal(|| false);

    rsx! {
        select {
            id,
            class: "{class}",
            class: if picked.is_empty() { "empty" },
            class: if by_keyboard() { "by-keyboard" },
            "aria-label": aria_label,
            value: picked,
            onchange: move |event| on_pick.call(event.value()),
            onkeyup: move |_| by_keyboard.set(true),
            onmousedown: move |_| by_keyboard.set(false),
            onblur: move |_| by_keyboard.set(false),
            option { value: "", {none} }
            for label in labels {
                option { value: label, {label} }
            }
        }
    }
}

/// Keeps the cursor before the same characters.
fn replace_text(id: &str, text: &str) {
    let script = format!(
        "const text = await dioxus.recv();
        const field = document.getElementById({id:?});
        const afterCursor = field.value.length - field.selectionEnd;
        field.value = text;
        if (field === document.activeElement) {{
            const cursor = Math.max(0, field.value.length - afterCursor);
            field.setSelectionRange(cursor, cursor);
        }}"
    );
    let _ = document::eval(&script).send(text);
}

/// Keeps the focus where it is if that isn't a text field, so that screen
/// readers stay there.
pub fn close_keyboard() {
    document::eval("if (document.activeElement?.matches('input')) document.activeElement.blur();");
}

/// Keeps this row in place while `change` adds one to its list, by scrolling, so
/// that it can be tapped again. `change` returns whether it added one.
pub fn keep_in_place(id: &'static str, change: impl FnOnce() -> bool + 'static) {
    spawn(async move {
        let mut script = document::eval(&format!(
            "const row = document.getElementById({id:?});
            const top = row.getBoundingClientRect().top;
            const added = new Promise(resolve => {{
                new MutationObserver((_, observer) => {{
                    observer.disconnect();
                    resolve();
                }}).observe(row.parentElement, {{ childList: true }});
            }});
            dioxus.send(true);
            if (!await dioxus.recv()) return;
            await added;
            if (row.isConnected) {{
                row.closest('.scroll').scrollBy(0, row.getBoundingClientRect().top - top);
            }}"
        ));
        let _ = script.recv::<bool>().await;
        let _ = script.send(change());
    });
}

/// Scrolls the current tab.
pub fn scroll_to_top() {
    document::eval("document.querySelector('.tab-screen.current').scrollTo(0, 0)");
}

/// Scrolls no further than needed.
pub fn scroll_into_view(id: &str) {
    document::eval(&format!(
        "document.getElementById({id:?})?.scrollIntoView({{ block: 'nearest', behavior: 'smooth' }});"
    ));
}
