//! What Train and the page of the active mesocycle show.

use uuid::Uuid;

use super::{
    MesocycleLog,
    progress::{Progress, WorkoutState},
    text::{period_name, what_was_finished, where_it_is},
};
use crate::{
    log_workout::core::{WorkoutLog, exercise_name},
    plan_mesocycle::core::{MAX_MICROCYCLES, length},
    shared::data_model::{Period, PlannedExercise, PlannedWorkout, StartedDay},
};

/// The active mesocycle on Train.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveMesocycle {
    pub name: String,
    /// Below the name.
    pub detail: String,
    pub card: Card,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Card {
    /// The current microcycle or deload.
    Period(PeriodCard),
    /// The mesocycle is complete.
    Complete {
        bar: Vec<Piece>,
        /// What the user finished.
        detail: String,
        can_add_microcycle: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeriodCard {
    pub title: &'static str,
    pub count: String,
    /// The same for screen readers.
    pub count_aloud: String,
    pub bar: Vec<Piece>,
    pub is_unfolded: bool,
    /// Only the next workout while it is folded.
    pub days: Vec<DayView>,
}

/// A piece of the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Done,
    Skipped,
    Next,
    ToDo,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DayView {
    /// Holds its id.
    Rest(Uuid),
    Next(NextWorkout),
    Workout(ListedWorkout),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NextWorkout {
    pub id: Uuid,
    pub name: String,
    /// The names of its exercises, or how many sets are done if it is open.
    pub detail: String,
    /// Then it can be continued, and not skipped.
    pub is_open: bool,
    /// Not while any workout is open.
    pub can_start: bool,
}

/// A workout that isn't the next one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedWorkout {
    pub id: Uuid,
    pub name: String,
    /// The names of its exercises, or that it was skipped. `None` if its
    /// exercises show below it instead.
    pub detail: Option<String>,
    pub is_done: bool,
    /// With their targets. `None` while it is folded.
    pub exercises: Option<Vec<PlannedExercise>>,
    /// Not while any workout is open.
    pub can_start: bool,
}

/// A microcycle or the deload on the page of the mesocycle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeriodRow {
    pub name: String,
    pub state: PeriodState,
}

/// The first two hold how many workouts are done and skipped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PeriodState {
    Over(String),
    Current(String),
    Later,
}

/// The page of the active mesocycle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MesocyclePage {
    pub name: String,
    /// How long it is.
    pub length: String,
    pub periods: Vec<PeriodRow>,
    pub can_add_microcycle: bool,
}

impl MesocycleLog {
    /// `None` without an active mesocycle.
    pub fn active_view(&self, log: &WorkoutLog) -> Option<ActiveMesocycle> {
        let progress = self.progress(log)?;
        let mesocycle = progress.mesocycle;
        let (detail, card) = match progress.current() {
            Some(period) => (
                where_it_is(period, mesocycle.microcycles),
                Card::Period(self.period_card(progress, period, log)),
            ),
            None => (
                length(mesocycle.microcycles, mesocycle.deload),
                Card::Complete {
                    bar: vec![Piece::Done; progress.periods().len()],
                    detail: what_was_finished(mesocycle),
                    can_add_microcycle: mesocycle.microcycles < MAX_MICROCYCLES,
                },
            ),
        };
        Some(ActiveMesocycle {
            name: mesocycle.name.clone(),
            detail,
            card,
        })
    }

    fn period_card(&self, progress: Progress, period: Period, log: &WorkoutLog) -> PeriodCard {
        let next = progress.next().map(|workout| workout.id);
        let piece = |workout: &PlannedWorkout| match progress.state(period, workout.id) {
            WorkoutState::Done => Piece::Done,
            WorkoutState::Skipped => Piece::Skipped,
            WorkoutState::ToDo if next == Some(workout.id) => Piece::Next,
            WorkoutState::ToDo => Piece::ToDo,
        };
        let unfolded = self.unfolded_workouts(log);
        let days = progress.mesocycle.days.iter().filter_map(|day| match day {
            StartedDay::Workout(workout) if next == Some(workout.id) => {
                Some(DayView::Next(self.next_workout(progress, workout, log)))
            }
            StartedDay::Workout(workout) => {
                let is_unfolded = unfolded?.contains(&workout.id);
                let state = progress.state(period, workout.id);
                let workout = progress.with_targets(workout);
                Some(DayView::Workout(listed_workout(
                    workout,
                    state,
                    is_unfolded,
                    log.open().is_none(),
                )))
            }
            StartedDay::Rest(id) => unfolded.map(|_| DayView::Rest(*id)),
        });
        let counts = progress.counts(period);
        PeriodCard {
            title: match period {
                Period::Microcycle(_) => "This microcycle",
                Period::Deload => "This deload",
            },
            count: counts.shown(),
            count_aloud: counts.aloud(),
            bar: progress.workouts().map(piece).collect(),
            is_unfolded: unfolded.is_some(),
            days: days.collect(),
        }
    }

    fn next_workout(
        &self,
        progress: Progress,
        workout: &PlannedWorkout,
        log: &WorkoutLog,
    ) -> NextWorkout {
        let open = log.open().filter(|open| self.is_next(open, log));
        let sets_done = open.and_then(|_| log.workout()).map(|open| open.progress());
        NextWorkout {
            id: workout.id,
            name: workout.name.clone(),
            detail: sets_done.unwrap_or_else(|| exercise_names(&progress.with_targets(workout))),
            is_open: open.is_some(),
            can_start: log.open().is_none(),
        }
    }

    /// Whether the open workout has a card of its own, because it isn't the
    /// next one of the mesocycle.
    pub fn shows_open_workout_apart(&self, log: &WorkoutLog) -> bool {
        log.open().is_some_and(|open| !self.is_next(open, log))
    }

    /// `None` without an active mesocycle.
    pub fn page_view(&self, log: &WorkoutLog) -> Option<MesocyclePage> {
        let progress = self.progress(log)?;
        let mesocycle = progress.mesocycle;
        let periods = progress.periods();
        let current = progress.current();
        let position = current.and_then(|current| periods.iter().position(|p| *p == current));
        let begun = position.unwrap_or(periods.len());
        let row = |(index, period): (usize, &Period)| {
            let counts = progress.counts(*period);
            PeriodRow {
                name: period_name(*period),
                state: match index {
                    _ if index < begun => PeriodState::Over(counts.at_the_end()),
                    _ if index == begun => PeriodState::Current(counts.shown()),
                    _ => PeriodState::Later,
                },
            }
        };
        Some(MesocyclePage {
            name: mesocycle.name.clone(),
            length: length(mesocycle.microcycles, mesocycle.deload),
            periods: periods.iter().enumerate().map(row).collect(),
            can_add_microcycle: mesocycle.microcycles < MAX_MICROCYCLES,
        })
    }
}

fn listed_workout(
    workout: PlannedWorkout,
    state: WorkoutState,
    is_unfolded: bool,
    can_start: bool,
) -> ListedWorkout {
    let is_done = state == WorkoutState::Done;
    let is_unfolded = is_unfolded && !is_done;
    let detail = match state {
        WorkoutState::Skipped => Some("Skipped".into()),
        _ => (!is_unfolded).then(|| exercise_names(&workout)),
    };
    ListedWorkout {
        id: workout.id,
        name: workout.name,
        detail,
        is_done,
        exercises: is_unfolded.then_some(workout.exercises),
        can_start,
    }
}

fn exercise_names(workout: &PlannedWorkout) -> String {
    let names = workout.exercises.iter();
    let names: Vec<_> = names.map(|e| exercise_name(e.name.as_deref())).collect();
    names.join(", ")
}
