//! The screen to edit the sets of one exercise.

use dioxus::prelude::*;
use uuid::Uuid;

use super::RemoveButton;
use crate::{
    create_workouts::core::{Field, GroupDraft, RepTargetKind, SetEditor},
    shared::{
        data_model::SetGroup,
        list::Row,
        ui::{ErrorMessage, FullScreenPage, RemovedRow, TextField},
    },
};

/// `name` and `details` are of the exercise, which has no details if it is
/// unknown. `on_done` gets the changed sets.
#[component]
pub fn SetEditorPage(
    name: String,
    details: Option<String>,
    sets: Vec<SetGroup>,
    #[props(default)] rir_required: bool,
    on_done: EventHandler<Vec<SetGroup>>,
    on_close: EventHandler,
) -> Element {
    let mut editor = use_signal(|| SetEditor::new(&sets, rir_required));

    let done = move |_| {
        if let Some(sets) = editor.read().to_sets() {
            on_done.call(sets);
            on_close.call(());
        }
    };

    let state = editor.read();
    let can_finish = state.can_finish();
    let footer = rsx! {
        if !can_finish {
            p { class: "detail hint",
                if rir_required {
                    "Fill in sets, reps and RIR to continue."
                } else {
                    "Fill in sets and reps to continue."
                }
            }
        }
        button { r#type: "button", class: "button go", disabled: !can_finish, onclick: done, "Done" }
    };

    rsx! {
        style { {include_str!("set_editor.css")} }
        FullScreenPage { class: "edit-sets", title: name, on_close, footer,
            p { class: "detail subtitle", {details.unwrap_or_default()} }
            ul { role: "list",
                for Row { item: group, removed } in state.rows() {
                    li { key: "{group.id}",
                        if removed {
                            div { class: "card",
                                RemovedRow {
                                    name: state.heading(group.id).to_lowercase(),
                                    on_undo: move |_| editor.write().undo_remove(),
                                }
                            }
                        } else {
                            GroupCard { group: group.clone(), rir_required, editor }
                        }
                    }
                }
            }
            button {
                r#type: "button",
                class: "button outlined add",
                onclick: move |_| editor.write().add_group(),
                "Add sets"
            }
        }
    }
}

#[component]
fn GroupCard(group: GroupDraft, rir_required: bool, editor: Signal<SetEditor>) -> Element {
    let id = group.id;
    let heading = editor.read().heading(id);
    let errors = |fields: &[Field]| {
        let shown = fields.iter().filter_map(|&field| {
            let text = group.shown_error(field)?;
            Some((error_id(id, field), text))
        });
        rsx! {
            div { role: "status",
                for (id, text) in shown {
                    div { key: "{id}", id: "{id}", class: "field-error", ErrorMessage { text } }
                }
            }
        }
    };
    let field = |field, name, placeholder| {
        rsx! {
            NumberField { group: group.clone(), field, name, placeholder, editor }
        }
    };

    rsx! {
        div { class: "card", role: "group", "aria-label": heading.clone(),
            h2 { {heading.clone()} }
            if editor.read().can_remove() {
                RemoveButton {
                    label: "Remove {heading.to_lowercase()}",
                    onclick: move |_| editor.write().remove(id),
                }
            }
            div { class: "fields",
                div { class: "count",
                    label { class: "label", r#for: field_id(id, Field::Count), "Sets" }
                    {field(Field::Count, "Number of sets", "")}
                }
                div { class: "rep-target",
                    span { class: "label", "Rep target" }
                    RepTargetPicker { group: group.clone(), editor }
                }
            }
            {errors(&[Field::Count])}
            div { class: "fields",
                div { class: "reps",
                    span { class: "label", "Reps" }
                    match group.rep_target() {
                        None => rsx! {
                            p { class: "detail", "Choose a rep target" }
                        },
                        Some(RepTargetKind::Exact) => field(Field::Reps, "Reps", ""),
                        Some(RepTargetKind::Range) => rsx! {
                            div { class: "range",
                                {field(Field::Reps, "Lowest number of reps", "")}
                                span { "aria-hidden": "true", "–" }
                                {field(Field::HighestReps, "Highest number of reps", "")}
                            }
                        },
                        Some(RepTargetKind::Amrap) => rsx! {
                            p { class: "detail", "As many as possible" }
                        },
                    }
                }
                div { class: "weight",
                    label { class: "label", r#for: field_id(id, Field::Weight), "Weight (kg)" }
                    {field(Field::Weight, "Weight in kg", "None")}
                }
                div { class: "rir",
                    // The field itself is read as "Reps in reserve".
                    label { class: "label", r#for: field_id(id, Field::Rir), "aria-hidden": "true", "RIR" }
                    {field(Field::Rir, "Reps in reserve", if rir_required { "" } else { "None" })}
                }
            }
            {errors(&[Field::Reps, Field::HighestReps, Field::Weight, Field::Rir])}
        }
    }
}

#[component]
fn RepTargetPicker(group: GroupDraft, editor: Signal<SetEditor>) -> Element {
    rsx! {
        div { class: "segments", role: "group", "aria-label": "Rep target",
            for kind in RepTargetKind::ALL {
                button {
                    key: "{kind:?}",
                    r#type: "button",
                    "aria-pressed": if group.rep_target() == Some(kind) { "true" } else { "false" },
                    "aria-label": if kind == RepTargetKind::Amrap { "As many reps as possible" },
                    onclick: move |_| editor.write().set_rep_target(group.id, kind),
                    match kind {
                        RepTargetKind::Exact => "Exact",
                        RepTargetKind::Range => "Range",
                        RepTargetKind::Amrap => "AMRAP",
                    }
                }
            }
        }
    }
}

/// `name` is for screen readers.
#[component]
fn NumberField(
    group: GroupDraft,
    field: Field,
    name: &'static str,
    placeholder: &'static str,
    editor: Signal<SetEditor>,
) -> Element {
    let has_error = group.shown_error(field).is_some();
    let inputmode = match field {
        Field::Weight => "decimal",
        _ => "numeric",
    };

    rsx! {
        TextField {
            id: field_id(group.id, field),
            class: if has_error { "field invalid" } else { "field" },
            inputmode,
            placeholder,
            aria_label: name,
            aria_invalid: if has_error { "true" },
            aria_describedby: if has_error { error_id(group.id, field) },
            text: group.text(field),
            on_text: move |text: String| editor.write().set_text(group.id, field, &text),
            on_leave: move |_| editor.write().leave(group.id, field),
            select_on_focus: true,
        }
    }
}

fn field_id(group: Uuid, field: Field) -> String {
    format!("{field:?}-{group}")
}

fn error_id(group: Uuid, field: Field) -> String {
    format!("{field:?}-error-{group}")
}
