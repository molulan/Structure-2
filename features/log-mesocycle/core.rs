//! State and rules for doing the workouts of a mesocycle. Must not depend on a
//! UI framework.

mod progress;
#[cfg(test)]
mod tests;
mod text;
mod view;

use std::{collections::HashSet, io};

use uuid::Uuid;

use self::progress::{Progress, WorkoutState};
pub use self::view::{Card, DayView, ListedWorkout, NextWorkout, PeriodCard, PeriodState, Piece};
use crate::{
    log_workout::core::{Message, WorkoutLog},
    plan_mesocycle::core::{MAX_MICROCYCLES, day_names},
    shared::{
        data_model::{
            Day, Mesocycle, MesocycleWorkout, Period, PlannedExercise, PlannedWorkout,
            SkippedWorkout, StartedDay, StartedMesocycle, StartedWorkout,
        },
        time::now,
    },
};

/// Where started mesocycles are kept between app starts.
pub trait StartedMesocycleStorage {
    /// Returns an empty list if nothing was saved yet. After an error, `save`
    /// must not destroy the data that could not be read.
    fn load(&self) -> io::Result<Vec<StartedMesocycle>>;

    /// Replaces everything saved before. After an error, the previous data
    /// must still be there.
    fn save(&self, mesocycles: &[StartedMesocycle]) -> io::Result<()>;
}

/// Asked before doing something that cannot be undone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Question {
    /// Holds the mesocycle to start instead of the active one.
    Start(Box<StartedMesocycle>),
    /// Skipping the last workout to do.
    Skip,
    End,
}

/// What could not be stored, to show it there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    Start,
    Skip,
    AddMicrocycle,
    End,
}

/// What is unfolded on Train. Everything is folded again when another
/// microcycle or the deload begins.
#[derive(Debug)]
struct Unfolded {
    mesocycle: Uuid,
    period: Period,
    /// The `Workout.id` of those that show their targets.
    workouts: HashSet<Uuid>,
}

/// All started mesocycles. Always matches what is in storage.
///
/// What the workouts of the active one are, and which are done, also depends on
/// the `WorkoutLog`. Methods that need it or change it get it.
pub struct MesocycleLog {
    /// Oldest first. Only the last one can be active.
    saved: Vec<StartedMesocycle>,
    storage: Box<dyn StartedMesocycleStorage>,
    load_failed: bool,
    unfolded: Option<Unfolded>,
    question: Option<Question>,
    failure: Option<Failure>,
}

impl MesocycleLog {
    /// Starts empty if the started mesocycles cannot be read.
    pub fn load(storage: impl StartedMesocycleStorage + 'static) -> Self {
        let saved = storage.load();
        if let Err(error) = &saved {
            tracing::error!("Could not load started mesocycles: {error}");
        }
        Self {
            load_failed: saved.is_err(),
            saved: saved.unwrap_or_default(),
            storage: Box::new(storage),
            unfolded: None,
            question: None,
            failure: None,
        }
    }

    /// Whether to tell that the active mesocycle may be missing, because it
    /// could not be read.
    pub fn load_failed(&self) -> bool {
        self.load_failed
    }

    pub fn has_active(&self) -> bool {
        self.active().is_some()
    }

    /// Whether to tell that the logged workouts could not be read. Nothing is
    /// missing without an active mesocycle.
    pub fn is_missing_workouts(&self, log: &WorkoutLog) -> bool {
        log.load_failed() && self.active().is_some()
    }

    pub fn question(&self) -> Option<&Question> {
        self.question.as_ref()
    }

    pub fn failure(&self) -> Option<Failure> {
        self.failure
    }

    /// Call when the user leaves the page where it shows.
    pub fn forget_failure(&mut self) {
        self.failure = None;
    }

    fn active(&self) -> Option<&StartedMesocycle> {
        self.saved.last().filter(|m| m.ended_at.is_none())
    }

    fn progress<'a>(&'a self, log: &'a WorkoutLog) -> Option<Progress<'a>> {
        Some(Progress {
            mesocycle: self.active()?,
            finished: log.finished(),
        })
    }

    /// Starts the mesocycle and returns whether that worked. Asks first if the
    /// active one still has workouts to do. `exercise_name` finds a name by
    /// `Exercise.id`.
    pub fn start(
        &mut self,
        mesocycle: &Mesocycle,
        exercise_name: impl Fn(Uuid) -> Option<String>,
        log: &mut WorkoutLog,
    ) -> bool {
        let started = copy(mesocycle, exercise_name);
        let has_to_do = self.progress(log).and_then(Progress::current).is_some();
        if has_to_do {
            self.question = Some(Question::Start(Box::new(started)));
            return false;
        }
        self.start_now(started, log)
    }

    fn start_now(&mut self, mut started: StartedMesocycle, log: &mut WorkoutLog) -> bool {
        started.started_at = now();
        let is_stored = self.store(Failure::Start, log, |saved| {
            end_active(saved, started.started_at);
            saved.push(started);
        });
        if is_stored {
            log.set_message(None);
            log.forget_load_failure();
            self.load_failed = false;
        }
        is_stored
    }

    /// Starts a workout of the current microcycle or deload. Does nothing while
    /// a workout is open, or if it is done.
    pub fn start_workout(&mut self, id: Uuid, log: &mut WorkoutLog) {
        let Some(progress) = self.progress(log) else {
            return;
        };
        let (Some(period), Some(workout)) =
            (progress.current(), progress.workouts().find(|w| w.id == id))
        else {
            return;
        };
        if progress.state(period, id) == WorkoutState::Done {
            return;
        }
        let mesocycle = MesocycleWorkout {
            id: progress.mesocycle.id,
            period,
            deleted: Vec::new(),
        };
        let workout = progress.with_targets(workout);
        self.failure = None;
        log.start_planned(workout, Some(mesocycle));
    }

    /// Whether the open workout comes again in the active mesocycle, so an
    /// exercise can be deleted for the rest of it.
    pub fn open_workout_repeats(&self, log: &WorkoutLog) -> bool {
        let open = log.open().and_then(|open| open.mesocycle.as_ref());
        open.is_some_and(|open| self.is_active(open.id) && open.period != Period::Deload)
    }

    fn is_active(&self, id: Uuid) -> bool {
        self.active().is_some_and(|active| active.id == id)
    }

    /// Call after a workout was finished. Tells what that completed, unless the
    /// whole mesocycle is complete.
    pub fn workout_finished(&self, log: &mut WorkoutLog) {
        let Some(progress) = self.progress(log) else {
            return;
        };
        let Some((last, before)) = progress.finished.split_last() else {
            return;
        };
        let before = Progress {
            finished: before,
            ..progress
        };
        let period = last.workout.mesocycle.as_ref().map(|m| m.period);
        let was_current = period.is_some() && before.current() == period;
        let now = progress.current();
        if was_current && now.is_some() && now != period {
            let detail = period.map(|period| format!("{} is complete", text::the_period(period)));
            if let Some(message) = log.message().cloned() {
                log.set_message(Some(Message { detail, ..message }));
            }
        }
    }

    /// Skips the next workout and returns whether that worked. Asks first if it
    /// is the last one to do.
    pub fn skip(&mut self, log: &mut WorkoutLog) -> bool {
        let Some(progress) = self.progress(log) else {
            return false;
        };
        let Some(period) = progress.current() else {
            return false;
        };
        if log.open().is_some_and(|open| self.is_next(open, log)) {
            return false;
        }
        let states = progress.workouts().map(|w| progress.state(period, w.id));
        if states.filter(|state| *state == WorkoutState::ToDo).count() == 1 {
            self.question = Some(Question::Skip);
            return false;
        }
        self.skip_now(log)
    }

    fn skip_now(&mut self, log: &mut WorkoutLog) -> bool {
        let next = self.progress(log).and_then(|progress| {
            let next = progress.next()?;
            Some((progress.current()?, next.id))
        });
        let Some((period, workout_id)) = next else {
            return false;
        };
        self.change_active(Failure::Skip, log, |active| {
            active.skipped.push(SkippedWorkout { period, workout_id });
        })
    }

    /// Whether this open workout is the next one, and not from a microcycle
    /// that is over.
    fn is_next(&self, open: &StartedWorkout, log: &WorkoutLog) -> bool {
        let (Some(progress), Some(mesocycle)) = (self.progress(log), &open.mesocycle) else {
            return false;
        };
        mesocycle.id == progress.mesocycle.id
            && progress.current() == Some(mesocycle.period)
            && progress.next().is_some_and(|w| w.id == open.workout_id)
    }

    /// Adds one at the end and returns whether that worked. Does nothing if
    /// there are 52.
    pub fn add_microcycle(&mut self, log: &mut WorkoutLog) -> bool {
        let Some(progress) = self.progress(log) else {
            return false;
        };
        if progress.mesocycle.microcycles >= MAX_MICROCYCLES {
            return false;
        }
        let deload_began = matches!(progress.current(), None | Some(Period::Deload));
        self.change_active(Failure::AddMicrocycle, log, |active| {
            if active.deload && deload_began && active.deload_after.is_none() {
                active.deload_after = Some(active.microcycles);
            }
            active.microcycles += 1;
        })
    }

    /// Ends the active mesocycle and returns whether that worked. Asks first
    /// unless it is complete.
    pub fn end(&mut self, log: &mut WorkoutLog) -> bool {
        if self.progress(log).and_then(Progress::current).is_some() {
            self.question = Some(Question::End);
            return false;
        }
        self.end_now("Ended", log)
    }

    /// The same for a complete mesocycle, which is called finished then.
    pub fn finish(&mut self, log: &mut WorkoutLog) -> bool {
        self.end_now("Finished", log)
    }

    fn end_now(&mut self, what: &str, log: &mut WorkoutLog) -> bool {
        let Some(name) = self.active().map(|active| active.name.clone()) else {
            return false;
        };
        let is_stored = self.store(Failure::End, log, |saved| end_active(saved, now()));
        if is_stored {
            log.set_message(Some(Message {
                text: format!("{what} {name}"),
                detail: None,
            }));
        }
        is_stored
    }

    /// Does what the question was about, and returns whether that worked.
    pub fn confirm(&mut self, log: &mut WorkoutLog) -> bool {
        match self.question.take() {
            Some(Question::Start(started)) => self.start_now(*started, log),
            Some(Question::Skip) => self.skip_now(log),
            Some(Question::End) => self.end_now("Ended", log),
            None => false,
        }
    }

    /// Closes the question without doing anything.
    pub fn cancel(&mut self) {
        self.question = None;
    }

    /// Unfolds or folds the current microcycle or deload.
    pub fn toggle_card(&mut self, log: &WorkoutLog) {
        self.unfolded = match self.unfolded_workouts(log) {
            Some(_) => None,
            None => self.progress(log).and_then(|progress| {
                Some(Unfolded {
                    mesocycle: progress.mesocycle.id,
                    period: progress.current()?,
                    workouts: HashSet::new(),
                })
            }),
        };
    }

    /// Unfolds or folds a workout in the unfolded card.
    pub fn toggle_workout(&mut self, workout: Uuid) {
        if let Some(Unfolded { workouts, .. }) = &mut self.unfolded
            && !workouts.remove(&workout)
        {
            workouts.insert(workout);
        }
    }

    /// `None` while the card is folded.
    fn unfolded_workouts(&self, log: &WorkoutLog) -> Option<&HashSet<Uuid>> {
        let progress = self.progress(log)?;
        let unfolded = self.unfolded.as_ref()?;
        let is_current = unfolded.mesocycle == progress.mesocycle.id
            && progress.current() == Some(unfolded.period);
        is_current.then_some(&unfolded.workouts)
    }

    fn change_active(
        &mut self,
        failure: Failure,
        log: &mut WorkoutLog,
        change: impl FnOnce(&mut StartedMesocycle),
    ) -> bool {
        self.store(failure, log, |saved| {
            if let Some(active) = saved.last_mut() {
                change(active);
            }
        })
    }

    /// Applies the change only if it could be stored.
    fn store(
        &mut self,
        failure: Failure,
        log: &mut WorkoutLog,
        change: impl FnOnce(&mut Vec<StartedMesocycle>),
    ) -> bool {
        // Only one message shows that something failed.
        log.forget_failure();
        let mut changed = self.saved.clone();
        change(&mut changed);
        let result = self.storage.save(&changed);
        self.failure = result.is_err().then_some(failure);
        match result {
            Ok(()) => {
                self.saved = changed;
                true
            }
            Err(error) => {
                tracing::error!("Could not save started mesocycles: {error}");
                false
            }
        }
    }
}

fn end_active(mesocycles: &mut [StartedMesocycle], ended_at: u64) {
    if let Some(active) = mesocycles.last_mut() {
        active.ended_at.get_or_insert(ended_at);
    }
}

/// Everything keeps its id, except for the mesocycle itself.
fn copy(mesocycle: &Mesocycle, exercise_name: impl Fn(Uuid) -> Option<String>) -> StartedMesocycle {
    let names = day_names(&mesocycle.days);
    let copy_day = |(day, name): (&Day, String)| match day {
        Day::Workout(workout) => StartedDay::Workout(PlannedWorkout {
            id: workout.id,
            name,
            exercises: workout
                .exercises
                .iter()
                .map(|exercise| PlannedExercise {
                    id: exercise.id,
                    exercise_id: exercise.exercise_id,
                    name: exercise_name(exercise.exercise_id),
                    sets: exercise.sets.clone(),
                })
                .collect(),
        }),
        Day::Rest(id) => StartedDay::Rest(*id),
    };
    StartedMesocycle {
        id: Uuid::new_v4(),
        mesocycle_id: mesocycle.id,
        name: mesocycle.name.clone(),
        started_at: now(),
        ended_at: None,
        microcycles: mesocycle.microcycles,
        deload: mesocycle.deload,
        deload_after: None,
        days: mesocycle.days.iter().zip(names).map(copy_day).collect(),
        skipped: Vec::new(),
    }
}
