//! Renders the log a workout screen. State and rules are in `core`.

mod exercise;
mod set;
mod start;

use dioxus::prelude::*;
use uuid::Uuid;

use self::{exercise::ExerciseCard, start::StartPage};
use super::core::{ExerciseRow, Failure, Field, Question, WorkoutLog, WorkoutView, exercise_name};
use crate::shared::{
    back::use_back,
    ui::{ErrorMessage, QuestionDialog, RemovedRow},
};

const NOT_SAVED: &str = "Couldn’t save. Try again.";

/// The key of the row with "Undo". There is one at most.
const REMOVED: &str = "removed";

/// Call once in the root component, so what is typed stays when leaving the
/// screen. `load` runs when the app starts.
pub fn use_workout_log_provider(load: impl FnOnce() -> WorkoutLog) {
    use_context_provider(|| Signal::new(load()));
}

/// What only matters to the interface.
#[derive(Clone, Copy)]
struct Screen {
    log: Signal<WorkoutLog>,
    /// The set or exercise that was swiped to show "Delete".
    swiped: Signal<Option<Uuid>>,
    /// The field to type in next.
    focus: Signal<Option<(Uuid, Field)>>,
}

impl Screen {
    /// Whether "Delete" or the choices for reps in reserve show.
    fn has_popup(self) -> bool {
        self.swiped.read().is_some() || self.log.read().rir_choices().is_some()
    }

    /// Hides "Delete" and closes the choices for reps in reserve.
    fn close_popups(mut self) {
        if self.log.peek().rir_choices().is_some() {
            self.log.write().close_rir_choices();
        }
        if self.swiped.peek().is_some() {
            self.swiped.set(None);
        }
    }
}

/// `on_create_workout` should open the screen to create workouts.
#[component]
pub fn LogWorkoutScreen(on_create_workout: EventHandler) -> Element {
    let mut log = use_context::<Signal<WorkoutLog>>();
    let swiped = use_signal(|| None);
    let focus = use_signal(|| None);
    let screen = use_context_provider(|| Screen { log, swiped, focus });

    use_back(
        move || log.read().question().is_some() || screen.has_popup(),
        move || {
            log.write().cancel();
            screen.close_popups();
        },
    );
    use_closing_taps(screen);
    use_effect(move || {
        let swiped = swiped().map(row_id).unwrap_or_default();
        document::eval(&format!(
            "for (const row of document.querySelectorAll('.log-workout .swipe'))
                if (row.id !== {swiped:?}) row.scrollTo({{ left: 0, behavior: 'smooth' }});"
        ));
    });
    use_effect(move || {
        if let Some((set, field)) = focus() {
            let id = field_id(set, field);
            document::eval(&format!("document.getElementById({id:?})?.focus();"));
        }
    });

    let state = log.read();
    rsx! {
        style { {include_str!("style.css")} }
        div { class: if screen.has_popup() { "screen log-workout popup" } else { "screen log-workout" },
            main { class: "content", inert: if state.question().is_some() { "true" },
                match state.workout() {
                    Some(workout) => rsx! {
                        OpenWorkout { workout }
                    },
                    None => rsx! {
                        StartPage { on_create_workout }
                    },
                }
            }
            if let Some(question) = state.question() {
                AskQuestion { question: question.clone() }
            }
        }
    }
}

/// While something popped up, a tap next to it only closes it, also on a button
/// or the tab bar. Swiping and scrolling still work.
fn use_closing_taps(screen: Screen) {
    use_future(move || async move {
        let mut taps = document::eval(
            "window.closingTaps?.abort();
            window.closingTaps = new AbortController();
            const options = { capture: true, signal: window.closingTaps.signal };
            const intercept = event => {
                if (!document.querySelector('.log-workout.popup')
                    || event.target.closest('.delete, .rir-choices')) return;
                event.preventDefault();
                event.stopPropagation();
                if (event.type === 'click') dioxus.send(true);
            };
            // Without mousedown, a field would still open the keyboard.
            document.addEventListener('mousedown', intercept, options);
            document.addEventListener('click', intercept, options);
            await new Promise(() => {});",
        );
        while taps.recv::<bool>().await.is_ok() {
            screen.close_popups();
        }
    });
}

#[component]
fn OpenWorkout(workout: WorkoutView) -> Element {
    let Screen { mut log, .. } = use_context();
    use_scroll_to_current();
    let failure = log.read().failure();

    rsx! {
        h1 { "{workout.name}" }
        ul { class: "exercises", role: "list",
            for row in workout.exercises {
                match row {
                    ExerciseRow::Exercise(exercise) => rsx! {
                        li { key: "{exercise.id}", class: "card",
                            ExerciseCard { exercise }
                        }
                    },
                    ExerciseRow::Removed(name) => rsx! {
                        li { key: "{REMOVED}", class: "card",
                            DeletedRow { name: exercise_name(name.as_deref()) }
                        }
                    },
                }
            }
        }
        button {
            r#type: "button",
            class: if workout.all_logged { "button go finish" } else { "button outlined finish" },
            disabled: !workout.can_finish,
            onclick: move |_| {
                log.write().finish();
                scroll_to_top_when_closed(log);
            },
            "Finish workout"
        }
        FailureMessage { shows: failure == Some(Failure::Finish), text: NOT_SAVED }
        button {
            r#type: "button",
            class: "button destructive discard",
            onclick: move |_| {
                log.write().discard();
                scroll_to_top_when_closed(log);
            },
            "Discard workout"
        }
        FailureMessage {
            shows: failure == Some(Failure::Discard),
            text: "Couldn’t discard this workout. Try again.",
        }
    }
}

/// `name` is what was deleted.
#[component]
fn DeletedRow(name: String) -> Element {
    let Screen { mut log, .. } = use_context();
    let failure = log.read().failure();

    rsx! {
        RemovedRow { name, on_undo: move |_| log.write().undo_delete() }
        FailureMessage { shows: failure == Some(Failure::Undo), text: NOT_SAVED }
    }
}

/// Asks before finishing early, discarding or deleting logged sets.
#[component]
fn AskQuestion(question: Question) -> Element {
    let Screen { mut log, .. } = use_context();
    let text = question.text();

    rsx! {
        QuestionDialog {
            title: text.title,
            detail: text.detail,
            cancel: text.cancel,
            confirm: text.confirm,
            is_destructive: !matches!(question, Question::Finish { .. }),
            on_cancel: move |_| log.write().cancel(),
            on_confirm: move |_| {
                log.write().confirm();
                scroll_to_top_when_closed(log);
            },
        }
    }
}

/// Swiping `children` to the left shows a button to delete them.
#[component]
fn Swipe(id: Uuid, name: String, on_delete: EventHandler, children: Element) -> Element {
    let screen: Screen = use_context();
    let mut swiped = screen.swiped;
    let mut previous_left = use_signal(|| 0.0);
    let onscroll = move |event: ScrollEvent| {
        let left = event.scroll_left();
        let end = f64::from(event.scroll_width() - event.client_width());
        let is_opening = left > previous_left.replace(left);
        // Not on its way back, because another row was swiped.
        if is_opening && left >= end - 1.0 && *swiped.peek() != Some(id) {
            screen.close_popups();
            swiped.set(Some(id));
        } else if left < 1.0 && *swiped.peek() == Some(id) {
            swiped.set(None);
        }
    };

    rsx! {
        div { id: row_id(id), class: "swipe", onscroll,
            div { class: "swiped", {children} }
            button {
                r#type: "button",
                class: "delete",
                "aria-label": "Delete {name}",
                onclick: move |_| on_delete.call(()),
                "Delete"
            }
        }
    }
}

/// A message below what was tapped that could not be stored. Shows in one place
/// at a time.
#[component]
fn FailureMessage(shows: bool, text: &'static str) -> Element {
    rsx! {
        div { role: "status",
            if shows {
                div {
                    id: "failure",
                    class: "error-message",
                    onmounted: |_| scroll_into_view("failure"),
                    ErrorMessage { text }
                }
            }
        }
    }
}

/// Scrolls to the current set each time there is another one, and when the
/// keyboard leaves less room while the user types in it.
fn use_scroll_to_current() {
    let Screen { log, .. } = use_context();
    let current = use_memo(move || log.read().current());
    let mut previous = use_signal(|| *current.peek());
    use_effect(move || {
        let current = current();
        if current != *previous.peek() {
            previous.set(current);
            if let Some(set) = current {
                scroll_into_view(&row_id(set));
            }
        }
    });
    use_effect(|| {
        document::eval(
            "let height = innerHeight;
            window.onresize = () => {
                // Hiding the keyboard keeps the field focused, and leaves more room.
                if (innerHeight < height) {
                    document.querySelector('.log-workout .current:focus-within')
                        ?.scrollIntoView({ block: 'nearest' });
                }
                height = innerHeight;
            };",
        );
    });
}

/// Scrolls no further than needed.
fn scroll_into_view(id: &str) {
    document::eval(&format!(
        "document.getElementById({id:?})?.scrollIntoView({{ block: 'nearest', behavior: 'smooth' }});"
    ));
}

/// Finishing and discarding close the workout, unless they ask or fail.
fn scroll_to_top_when_closed(log: Signal<WorkoutLog>) {
    if log.peek().workout().is_none() {
        scroll_to_top();
    }
}

fn scroll_to_top() {
    document::eval("scrollTo(0, 0)");
}

fn row_id(id: Uuid) -> String {
    format!("row-{id}")
}

fn field_id(set: Uuid, field: Field) -> String {
    format!("{field:?}-{set}")
}
