//! Interface pieces used by more than one screen.

use dioxus::prelude::*;

use super::back::use_back;

/// Render once, before the screens.
#[component]
pub fn SharedStyle() -> Element {
    rsx! {
        style { {include_str!("style.css")} }
    }
}

#[component]
pub fn SuccessMessage(text: String) -> Element {
    rsx! {
        p { class: "message",
            span { class: "icon", "aria-hidden": "true",
                svg { view_box: "0 0 16 16",
                    path { d: "M1 8l5 5 9-10" }
                }
            }
            span { {text} }
        }
    }
}

#[component]
pub fn ErrorMessage(#[props(into)] text: String) -> Element {
    rsx! {
        p { class: "message error",
            span { class: "icon", "aria-hidden": "true",
                svg { view_box: "0 0 16 16",
                    circle { cx: "8", cy: "8", r: "7" }
                    path { d: "M8 4.5v4M8 11.4v.1" }
                }
            }
            span { {text} }
        }
    }
}

/// Takes the place of what was removed. `name` is what that was.
#[component]
pub fn RemovedRow(name: String, on_undo: EventHandler) -> Element {
    rsx! {
        div { class: "removed",
            span { role: "status", "Removed {name}" }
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
    children: Element,
) -> Element {
    use_back(|| true, move || on_close.call(()));

    rsx! {
        div {
            class: "page {class}",
            role: "dialog",
            "aria-modal": "true",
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
                        h1 { tabindex: -1, onmounted: focus, {title.clone()} }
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
/// button is the safe answer, and the same as Back.
#[component]
pub fn QuestionDialog(
    title: String,
    detail: String,
    cancel: &'static str,
    confirm: &'static str,
    /// Whether confirming deletes or discards something.
    is_destructive: bool,
    on_cancel: EventHandler,
    on_confirm: EventHandler,
) -> Element {
    use_back(|| true, move || on_cancel.call(()));

    rsx! {
        div { class: "backdrop",
            div {
                class: "dialog",
                role: "alertdialog",
                tabindex: -1,
                "aria-modal": "true",
                "aria-labelledby": "question-title",
                "aria-describedby": "question-detail",
                onmounted: focus,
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

/// Moves screen readers to what just opened, and closes the keyboard.
pub async fn focus(event: MountedEvent) {
    let _ = event.set_focus(true).await;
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

pub fn close_keyboard() {
    document::eval("document.activeElement?.blur()");
}

pub fn scroll_to_top() {
    document::eval("scrollTo(0, 0)");
}

/// Scrolls no further than needed.
pub fn scroll_into_view(id: &str) {
    document::eval(&format!(
        "document.getElementById({id:?})?.scrollIntoView({{ block: 'nearest', behavior: 'smooth' }});"
    ));
}
