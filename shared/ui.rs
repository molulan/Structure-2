//! Interface pieces used by more than one screen.

use dioxus::prelude::*;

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
pub fn ErrorMessage(text: &'static str) -> Element {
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
