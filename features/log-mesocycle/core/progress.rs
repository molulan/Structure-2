//! How far a started mesocycle is. All of it follows from what was
//! finished, so it can't disagree with that.

use uuid::Uuid;

use crate::shared::data_model::{
    FinishedWorkout, MesocycleWorkout, Period, PlannedWorkout, StartedDay, StartedMesocycle,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkoutState {
    Done,
    ToDo,
}

/// The number of workouts in a microcycle or the deload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    pub done: usize,
    pub total: usize,
}

#[derive(Clone, Copy)]
pub struct Progress<'a> {
    pub mesocycle: &'a StartedMesocycle,
    /// All finished workouts, oldest first, also those of other mesocycles.
    pub finished: &'a [FinishedWorkout],
}

impl<'a> Progress<'a> {
    pub fn workouts(self) -> impl Iterator<Item = &'a PlannedWorkout> {
        self.mesocycle.days.iter().filter_map(|day| match day {
            StartedDay::Workout(workout) => Some(workout),
            StartedDay::Rest(_) => None,
        })
    }

    /// The microcycles and the deload, in the order they come.
    pub fn periods(self) -> Vec<Period> {
        let microcycles = self.mesocycle.microcycles;
        let mut periods: Vec<_> = (1..=microcycles).map(Period::Microcycle).collect();
        if self.mesocycle.deload {
            periods.push(Period::Deload);
        }
        periods
    }

    /// `None` when the mesocycle is complete.
    pub fn current(self) -> Option<Period> {
        let mut periods = self.periods().into_iter();
        periods.find(|&period| self.first_to_do(period).is_some())
    }

    /// `None` when the mesocycle is complete.
    pub fn next(self) -> Option<&'a PlannedWorkout> {
        self.first_to_do(self.current()?)
    }

    fn first_to_do(self, period: Period) -> Option<&'a PlannedWorkout> {
        let mut workouts = self.workouts();
        workouts.find(|workout| self.state(period, workout.id) == WorkoutState::ToDo)
    }

    pub fn state(self, period: Period, workout: Uuid) -> WorkoutState {
        let is_done = self.done(workout).any(|m| m.period == period);
        if is_done {
            WorkoutState::Done
        } else {
            WorkoutState::ToDo
        }
    }

    pub fn counts(self, period: Period) -> Counts {
        let states: Vec<_> = self.workouts().map(|w| self.state(period, w.id)).collect();
        let count = |state| states.iter().filter(|other| **other == state).count();
        Counts {
            done: count(WorkoutState::Done),
            total: states.len(),
        }
    }

    /// Each time this workout was finished in this mesocycle, latest first.
    fn done(self, workout: Uuid) -> impl Iterator<Item = &'a MesocycleWorkout> {
        self.finished.iter().rev().filter_map(move |finished| {
            let mesocycle = finished.workout.mesocycle.as_ref()?;
            let is_same =
                mesocycle.id == self.mesocycle.id && finished.workout.workout_id == workout;
            is_same.then_some(mesocycle)
        })
    }
}
