//! Renders the pages to start and log a workout. State and rules are in `core`.

mod exercise;
mod set;
mod start;

use dioxus::prelude::*;
use uuid::Uuid;

use self::{exercise::ExerciseCard, start::StartPage};
use super::core::{ExerciseRow, Failure, Field, Question, WorkoutLog, WorkoutView, exercise_name};
use crate::{
    create_workouts::CreateWorkoutPage,
    shared::{
        back::use_back,
        ui::{
            ErrorMessage, FullScreenPage, QuestionDialog, RemovedRow, close_keyboard,
            focus_in_place, scroll_into_view, scroll_to_top,
        },
    },
};

pub const NOT_SAVED: &str = "Couldn’t save. Try again.";

/// The title of the list to choose a workout from.
pub const START: &str = "Start a single workout";

/// The key of the row with "Undo". There is one at most.
const REMOVED: &str = "removed";

/// Call once in the root component. `load` runs when the app starts.
pub fn use_workout_log_provider(load: impl FnOnce() -> WorkoutLog) {
    use_context_provider(|| Signal::new(load()));
}

/// What covers the screen.
#[derive(Clone, PartialEq)]
enum Page {
    /// The list of workouts to start one of.
    Start {
        /// The name of the workout that was just saved.
        saved: Option<String>,
    },
    CreateWorkout,
    /// The open workout.
    Workout,
}

/// What only matters to the interface.
#[derive(Clone, Copy, PartialEq)]
pub struct Screen {
    log: Signal<WorkoutLog>,
    page: Signal<Option<Page>>,
    /// The set or exercise that was swiped to show "Delete".
    swiped: Signal<Option<Uuid>>,
    /// The field to type in next.
    focus: Signal<Option<(Uuid, Field)>>,
    repeats: Callback<(), bool>,
    on_closed: Callback,
}

impl Screen {
    /// Shows the list of workouts to start one of.
    pub fn open_list(self) {
        self.open(Some(Page::Start { saved: None }));
    }

    pub fn open_workout(self) {
        self.open(Some(Page::Workout));
    }

    /// Whether one of the pages shows.
    pub fn has_page(self) -> bool {
        self.page.read().is_some()
    }

    /// Goes to the page, or to Train.
    fn open(mut self, page: Option<Page>) {
        close_keyboard();
        self.close_popups();
        self.log.write().forget_failure();
        self.page.set(page);
    }

    /// Goes to Train once the open workout is finished or discarded. That may
    /// have asked first or failed.
    fn leave_when_closed(self) {
        if self.log.peek().workout().is_none() {
            self.open(None);
            self.on_closed.call(());
            scroll_to_top();
        }
    }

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

/// Call in the screen that has the `WorkoutPages`. `repeats` tells whether the
/// open workout comes again in an active mesocycle, and `on_closed` is called
/// after it was finished or discarded.
pub fn use_workout_pages(
    repeats: impl FnMut(()) -> bool + 'static,
    on_closed: impl FnMut(()) + 'static,
) -> Screen {
    let log = use_context::<Signal<WorkoutLog>>();
    let swiped = use_signal(|| None);
    let focus = use_signal(|| None);
    let page = use_signal(|| log.peek().workout().map(|_| Page::Workout));
    let repeats = use_callback(repeats);
    let on_closed = use_callback(on_closed);
    use_context_provider(|| Screen {
        log,
        page,
        swiped,
        focus,
        repeats,
        on_closed,
    })
}

/// The pages to start and log a workout, over the screen they are in.
#[component]
pub fn WorkoutPages() -> Element {
    let screen: Screen = use_context();
    let Screen {
        log,
        page,
        swiped,
        focus,
        ..
    } = screen;

    use_back(move || screen.has_popup(), move || screen.close_popups());
    use_closing_taps(screen);
    use_effect(move || {
        // Also closes a row that still slid open when the user left the workout.
        page.read();
        let swiped = swiped().map(row_id).unwrap_or_default();
        document::eval(&format!(
            "for (const row of document.querySelectorAll('.log-workout .swipe'))
                if (row.id !== {swiped:?}) row.scrollTo({{ left: 0, behavior: 'smooth' }});"
        ));
    });
    use_effect(move || {
        if let Some((set, field)) = focus() {
            // Scrolling to the field would stop the scrolling to its set.
            focus_in_place(&field_id(set, field));
        }
    });

    let state = log.read();
    rsx! {
        style { {include_str!("style.css")} }
        div { class: if screen.has_popup() { "screen log-workout popup" } else { "screen log-workout" },
            if let Some(Page::Start { saved }) = page() {
                StartPage { saved }
            }
            if let Some(workout) = state.workout() {
                OpenWorkout { workout }
            }
            if let Some(question) = state.question() {
                AskQuestion { question: question.clone() }
            }
        }
        // Outside of the styles for logging.
        if page() == Some(Page::CreateWorkout) {
            div { class: "screen",
                CreateWorkoutPage {
                    back_to: START,
                    on_saved: move |name| screen.open(Some(Page::Start { saved: Some(name) })),
                    on_close: move |_| screen.open(Some(Page::Start { saved: None })),
                }
            }
        }
    }
}

/// While something popped up, a tap next to it only closes it, also on a button.
/// Swiping and scrolling still work.
fn use_closing_taps(screen: Screen) {
    use_future(move || async move {
        let mut taps = document::eval(
            "const intercept = event => {
                if (!document.querySelector('.log-workout.popup')
                    || event.target.closest('.delete, .rir-choices')) return;
                event.preventDefault();
                event.stopPropagation();
                if (event.type === 'click') dioxus.send(true);
            };
            // Without mousedown, a field would still open the keyboard.
            document.addEventListener('mousedown', intercept, true);
            document.addEventListener('click', intercept, true);
            await new Promise(() => {});",
        );
        while taps.recv::<bool>().await.is_ok() {
            screen.close_popups();
        }
    });
}

#[component]
fn OpenWorkout(workout: WorkoutView) -> Element {
    let screen: Screen = use_context();
    let Screen { mut log, page, .. } = screen;
    use_scroll_to_current();
    let failure = log.read().failure();

    rsx! {
        FullScreenPage {
            class: "open-workout",
            title: workout.name.clone(),
            back_to: "Train",
            on_close: move |_| screen.open(None),
            is_covered: log.read().question().is_some(),
            is_open: page() == Some(Page::Workout),
            ul { class: "exercises", role: "list",
                for row in workout.exercises {
                    match row {
                        ExerciseRow::Exercise(exercise) => rsx! {
                            li { key: "{exercise.id}", class: "card",
                                ExerciseCard { exercise }
                            }
                        },
                        ExerciseRow::Removed { name, for_the_rest } => rsx! {
                            li { key: "{REMOVED}", class: "card",
                                DeletedRow { name: exercise_name(name.as_deref()), for_the_rest }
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
                    screen.leave_when_closed();
                },
                "Finish workout"
            }
            FailureMessage { shows: failure == Some(Failure::Finish), text: NOT_SAVED }
            button {
                r#type: "button",
                class: "button destructive discard",
                onclick: move |_| {
                    log.write().discard();
                    screen.leave_when_closed();
                },
                "Discard workout"
            }
            FailureMessage {
                shows: failure == Some(Failure::Discard),
                text: "Couldn’t discard this workout. Try again.",
            }
        }
    }
}

/// `name` is what was deleted.
#[component]
fn DeletedRow(
    name: String,
    /// Whether it is gone for the rest of the mesocycle.
    #[props(default)]
    for_the_rest: bool,
) -> Element {
    let Screen { mut log, .. } = use_context();
    let failure = log.read().failure();

    rsx! {
        RemovedRow {
            name,
            detail: for_the_rest.then_some("For the rest of the mesocycle"),
            on_undo: move |_| log.write().undo_delete(),
        }
        FailureMessage { shows: failure == Some(Failure::Undo), text: NOT_SAVED }
    }
}

/// Asks before finishing early, discarding or deleting logged sets.
#[component]
fn AskQuestion(question: Question) -> Element {
    let screen: Screen = use_context();
    let mut log = screen.log;
    let text = question.text();

    rsx! {
        QuestionDialog {
            title: text.title,
            detail: text.detail,
            cancel: text.cancel,
            confirm: text.confirm,
            is_destructive: !matches!(question, Question::Finish { .. }),
            on_cancel: move |_| log.write().decline(),
            on_back: move |_| log.write().cancel(),
            on_confirm: move |_| {
                log.write().confirm();
                screen.leave_when_closed();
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
        // Hidden behind Train, where nothing would show that it is open.
        if *screen.page.peek() != Some(Page::Workout) {
            return;
        }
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
/// at a time, and may also show on the page below that.
#[component]
pub fn FailureMessage(shows: bool, text: &'static str) -> Element {
    let id = use_hook(|| format!("failure-{}", Uuid::new_v4()));
    rsx! {
        div { role: "status",
            if shows {
                div {
                    id: "{id}",
                    class: "error-message",
                    onmounted: move |_| scroll_into_view(&id),
                    ErrorMessage { text }
                }
            }
        }
    }
}

/// Scrolls to the current set and its messages each time there is another one,
/// and when the keyboard leaves less room while the user types in it.
fn use_scroll_to_current() {
    let Screen { log, .. } = use_context();
    let current = use_memo(move || log.read().current());
    let mut previous = use_signal(|| *current.peek());
    use_effect(move || {
        let current = current();
        if current != *previous.peek() {
            previous.set(current);
            if let Some(set) = current {
                scroll_into_view(&set_id(set));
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
                        ?.closest('li').scrollIntoView({ block: 'nearest' });
                }
                height = innerHeight;
            };",
        );
    });
}

fn row_id(id: Uuid) -> String {
    format!("row-{id}")
}

/// The set with the messages below it.
fn set_id(id: Uuid) -> String {
    format!("set-{id}")
}

fn field_id(set: Uuid, field: Field) -> String {
    format!("{field:?}-{set}")
}
