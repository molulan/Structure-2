//! The overview of the mesocycle being built.

use dioxus::prelude::*;
use uuid::Uuid;

use super::{
    Message, NOT_SAVED,
    reorder::{Heading, MoveButtons},
    use_scroll_to_message,
    workout::WorkoutPage,
};
use crate::{
    create_exercises::core::Exercises,
    plan_mesocycle::core::{
        DayRow, Draft, Failure, Planner, Problem, WRONG_MICROCYCLES, count, exercise_name,
        workout_count,
    },
    shared::{
        list::{Direction, Reordering},
        ui::{
            ErrorMessage, FullScreenPage, MenuItem, QuestionDialog, RemovedRow, RowMenu, TextField,
            close_keyboard, scroll_to_top,
        },
    },
};

/// The key of the row with the buttons to add a day.
const ADD: &str = "add";

/// What covers the overview.
#[derive(Clone, Copy, PartialEq)]
enum Page {
    Workout(Uuid),
    /// Asks before deleting a workout.
    Delete(Uuid),
    /// Asks before discarding the mesocycle.
    Discard,
}

#[component]
pub fn DraftPage(on_close: EventHandler) -> Element {
    let mut planner = use_context::<Signal<Planner>>();
    let exercises = use_context::<Signal<Exercises>>();
    let mut page = use_signal(|| None);
    let close = move |_| page.set(None);
    let reordering = use_signal(Reordering::default);
    use_keeping_at_the_end(planner);

    let scroll_to_message = use_scroll_to_message("save-message");
    let save = move |_| {
        close_keyboard();
        if planner.write().save(&exercises.read()) {
            on_close.call(());
            scroll_to_top();
        } else {
            scroll_to_message.call(());
        }
    };
    let scroll_to_failed_discard = use_scroll_to_message("discard-message");
    let mut discard = move || {
        page.set(None);
        if planner.write().discard() {
            on_close.call(());
        } else {
            scroll_to_failed_discard.call(());
        }
    };
    let ask_to_discard = move |_| {
        if planner.peek().draft().unfinished().is_some() {
            planner.write().forget_failure_of(Failure::Discard);
            page.set(Some(Page::Discard));
        } else {
            discard();
        }
    };

    let state = planner.read();
    let draft = state.draft();
    let failure = |failure, text: &str| (state.failure() == Some(failure)).then(|| text.into());

    rsx! {
        FullScreenPage {
            class: "building",
            title: "New mesocycle",
            back_to: "Plan",
            on_close,
            is_covered: page.read().is_some(),
            footer: not_kept(&state),
            Fields {}
            Heading { text: "Microcycle", can_reorder: draft.can_reorder_days(), reordering,
                if draft.is_marked(Problem::NoWorkout) {
                    p { class: "missing", "Add a workout." }
                } else if draft.days().is_empty() {
                    p { class: "detail", "The workouts and rest days that repeat." }
                } else {
                    p { class: "detail",
                        {count(draft.days().len(), "day")}
                        " · "
                        {count(workout_count(draft.days()), "workout")}
                    }
                }
            }
            ul { class: "card card-rows", role: "list",
                for row in draft.day_rows() {
                    if reordering.read().is_on() {
                        if !row.removed {
                            li {
                                key: "{row.day.id()}",
                                class: "menu-row",
                                class: if reordering.read().last_moved() == Some(row.day.id()) { "tinted" },
                                div { class: "row",
                                    DayText { row: row.clone() }
                                }
                                MoveButtons {
                                    id: row.day.id(),
                                    name: row.name.clone(),
                                    can_move_up: draft.can_move_day(row.day.id(), Direction::Up),
                                    can_move_down: draft.can_move_day(row.day.id(), Direction::Down),
                                    reordering,
                                    on_move: {
                                        let id = row.day.id();
                                        move |direction| planner.write().change(|d| d.move_day(id, direction))
                                    },
                                }
                            }
                        }
                    } else if row.removed {
                        li { key: "{row.day.id()}",
                            RemovedRow {
                                name: if row.day.workout().is_some() { row.name.clone() } else { "rest day".into() },
                                on_undo: move |_| planner.write().change(Draft::undo_remove),
                            }
                        }
                    } else {
                        li {
                            key: "{row.day.id()}",
                            class: "menu-row",
                            class: if draft.is_duplicate(row.day.id()) { "tinted" },
                            DayItem {
                                row: row.clone(),
                                on_open: move |id| page.set(Some(Page::Workout(id))),
                                on_ask_to_delete: move |id| page.set(Some(Page::Delete(id))),
                            }
                        }
                    }
                }
                if !reordering.read().is_on() {
                    li { key: "{ADD}", id: "add-day", class: "halves",
                        for (text, add) in [
                            ("Workout", Draft::add_workout as fn(&mut Draft)),
                            ("Rest day", Draft::add_rest_day),
                        ] {
                            button {
                                key: "{text}",
                                r#type: "button",
                                class: "add-row",
                                "aria-label": "Add {text}",
                                disabled: !draft.can_add_day(),
                                onclick: move |_| add_day(planner, add),
                                svg { view_box: "0 0 12 12", "aria-hidden": "true",
                                    path { d: "M1 6h10M6 1v10" }
                                }
                                {text}
                            }
                        }
                    }
                }
            }
            button {
                r#type: "button",
                class: if draft.can_save() { "button go save" } else { "button outlined save" },
                onclick: save,
                "Save"
            }
            Message {
                id: "save-message",
                text: failure(Failure::Save, NOT_SAVED).or(draft.message().map(Into::into)),
            }
            button {
                r#type: "button",
                class: "button destructive discard",
                onclick: ask_to_discard,
                "Discard mesocycle"
            }
            Message {
                id: "discard-message",
                text: failure(Failure::Discard, "Couldn’t discard this mesocycle. Try again."),
            }
        }
        match page() {
            Some(Page::Workout(id)) => rsx! {
                WorkoutPage { id, on_close: close }
            },
            Some(Page::Delete(id)) => rsx! {
                AskToDelete { id, on_close: close }
            },
            Some(Page::Discard) => rsx! {
                QuestionDialog {
                    title: "Discard this mesocycle?",
                    detail: "What you have filled in will be lost.",
                    cancel: "Keep editing",
                    confirm: "Discard",
                    is_destructive: true,
                    on_cancel: close,
                    on_confirm: move |_| discard(),
                }
            },
            None => rsx! {},
        }
    }
}

/// The name, the length and the deload.
#[component]
fn Fields() -> Element {
    let mut planner = use_context::<Signal<Planner>>();
    let keep_soon = use_keep_soon(planner);
    let state = planner.read();
    let draft = state.draft();
    let wrong = draft.is_marked(Problem::WrongMicrocycles);
    let microcycles_invalid = wrong || draft.is_marked(Problem::NoMicrocycles);
    let name_invalid = draft.is_marked(Problem::NoName);

    rsx! {
        div { class: "card card-rows",
            div { class: "field-row",
                label { r#for: "mesocycle-name", "Name" }
                TextField {
                    id: "mesocycle-name",
                    class: if name_invalid { "field invalid" } else { "field" },
                    aria_invalid: if name_invalid { "true" },
                    placeholder: "E.g. Strength block",
                    autocapitalize: "sentences",
                    text: draft.name(),
                    on_text: move |name| {
                        planner.write().type_in(|draft| draft.set_name(name));
                        keep_soon.call(());
                    },
                }
            }
            div { class: "field-row",
                label { r#for: "microcycles", "Microcycles" }
                TextField {
                    id: "microcycles",
                    class: if microcycles_invalid { "field number invalid" } else { "field number" },
                    aria_invalid: if microcycles_invalid { "true" },
                    aria_describedby: if wrong { "microcycles-error" },
                    inputmode: "numeric",
                    text: draft.microcycles(),
                    on_text: move |text: String| {
                        planner.write().type_in(|draft| draft.set_microcycles(&text));
                        keep_soon.call(());
                    },
                    on_leave: move |_| planner.write().change(Draft::leave_microcycles),
                }
                if wrong {
                    div { id: "microcycles-error", class: "field-error", role: "status",
                        ErrorMessage { text: WRONG_MICROCYCLES }
                    }
                }
            }
            div { class: "field-row",
                span { "aria-hidden": "true", "Deload afterwards" }
                div { class: "segments", role: "group", "aria-label": "Deload afterwards",
                    for (deload, text) in [(true, "Yes"), (false, "No")] {
                        button {
                            key: "{text}",
                            r#type: "button",
                            "aria-pressed": if draft.deload() == deload { "true" } else { "false" },
                            onclick: move |_| planner.write().change(|draft| draft.set_deload(deload)),
                            {text}
                        }
                    }
                }
            }
        }
    }
}

/// A workout, which can be opened, or a rest day.
#[component]
fn DayItem(
    row: DayRow,
    on_open: EventHandler<Uuid>,
    on_ask_to_delete: EventHandler<Uuid>,
) -> Element {
    let mut planner = use_context::<Signal<Planner>>();
    let id = row.day.id();
    let is_workout = row.day.workout().is_some();
    let asks_first = row.asks_before_deleting();

    rsx! {
        if is_workout {
            button {
                r#type: "button",
                class: "row",
                onclick: move |_| on_open.call(id),
                DayText { row: row.clone() }
            }
        } else {
            div { class: "row",
                DayText { row: row.clone() }
            }
        }
        RowMenu { name: row.name,
            if is_workout {
                MenuItem {
                    text: "Duplicate",
                    disabled: !planner.read().draft().can_add_day(),
                    onclick: move |_| planner.write().change(|draft| draft.duplicate(id)),
                }
            }
            MenuItem {
                text: "Delete",
                is_destructive: true,
                onclick: move |_| {
                    if asks_first {
                        on_ask_to_delete.call(id);
                    } else {
                        planner.write().change(|draft| draft.remove_day(id));
                    }
                },
            }
        }
    }
}

#[component]
fn DayText(row: DayRow) -> Element {
    let planner = use_context::<Signal<Planner>>();
    let exercises = use_context::<Signal<Exercises>>();
    let state = planner.read();
    let exercises = exercises.read();

    let Some(workout) = row.day.workout() else {
        return rsx! {
            span { class: "text rest", {row.name} }
        };
    };
    let name = |id| exercise_name(&exercises, id);
    let names: Vec<_> = workout
        .exercises
        .iter()
        .map(|e| name(e.exercise_id))
        .collect();
    let without_sets = workout.exercises.iter();
    let without_sets = without_sets.filter(|e| state.draft().is_marked(Problem::NoSets(e.id)));
    let is_empty_marked = state.draft().is_marked(Problem::NoExercises(workout.id));

    rsx! {
        span { class: "text",
            span { class: "name", {row.name} }
            if names.is_empty() {
                span { class: if is_empty_marked { "missing" } else { "detail" }, "No exercises yet" }
            } else {
                span { class: "detail", {names.join(", ")} }
            }
            for exercise in without_sets {
                span { key: "{exercise.id}", class: "missing", "{name(exercise.exercise_id)} has no sets" }
            }
        }
    }
}

#[component]
fn AskToDelete(id: Uuid, on_close: EventHandler) -> Element {
    let mut planner = use_context::<Signal<Planner>>();
    let state = planner.read();
    let rows = state.draft().day_rows();
    let Some(row) = rows.iter().find(|row| row.day.id() == id && !row.removed) else {
        return rsx! {};
    };
    let exercises = row
        .day
        .workout()
        .map_or(0, |workout| workout.exercises.len());

    rsx! {
        QuestionDialog {
            title: "Delete {row.name}?",
            detail: "Its {count(exercises, \"exercise\")} will be deleted too.",
            cancel: "Keep workout",
            confirm: "Delete workout",
            is_destructive: true,
            on_cancel: on_close,
            on_confirm: move |_| {
                planner.write().change(|draft| draft.remove_day(id));
                on_close.call(());
            },
        }
    }
}

/// Keeps the buttons to add a day in place by scrolling, so that they can be
/// tapped again.
fn add_day(mut planner: Signal<Planner>, add: fn(&mut Draft)) {
    spawn(async move {
        let mut script = document::eval(
            "const buttons = document.getElementById('add-day');
            const top = buttons.getBoundingClientRect().top;
            const added = new Promise(resolve => {
                new MutationObserver((_, observer) => {
                    observer.disconnect();
                    resolve();
                }).observe(buttons.parentElement, { childList: true });
            });
            dioxus.send(true);
            await added;
            buttons.closest('.scroll').scrollBy(0, buttons.getBoundingClientRect().top - top);",
        );
        let _ = script.recv::<bool>().await;
        planner.write().change(add);
    });
}

/// The warning at the bottom of the page while the draft can't be stored.
pub fn not_kept(planner: &Planner) -> Option<Element> {
    planner.keep_failed().then(|| {
        rsx! {
            div { class: "not-kept", role: "status",
                ErrorMessage { text: "Couldn’t keep this. It may be lost when the app closes." }
            }
        }
    })
}

/// Gives what to call after typing. Stores the draft half a second later, with
/// everything typed until then.
pub fn use_keep_soon(mut planner: Signal<Planner>) -> Callback {
    let mut is_waiting = use_signal(|| false);
    use_callback(move |()| {
        if is_waiting.replace(true) {
            return;
        }
        spawn(async move {
            let _ = document::eval("await new Promise(done => setTimeout(done, 500));").await;
            is_waiting.set(false);
            planner.write().keep();
        });
    })
}

/// Stores what was typed last when the page closes.
pub fn use_keeping_at_the_end(mut planner: Signal<Planner>) {
    use_drop(move || planner.write().keep());
}
