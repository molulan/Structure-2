//! How far a started mesocycle is. All of it follows from what was finished and
//! skipped, so it can't disagree with that.

use uuid::Uuid;

use crate::shared::data_model::{
    FinishedWorkout, LoggedSet, MesocycleWorkout, Period, PlannedExercise, PlannedWorkout,
    RepTarget, SetGroup, SkippedWorkout, StartedDay, StartedMesocycle,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkoutState {
    Done,
    Skipped,
    ToDo,
}

/// The number of workouts in a microcycle or the deload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    pub done: usize,
    pub skipped: usize,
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
            let after = self.mesocycle.deload_after.unwrap_or(microcycles);
            periods.insert(after.into(), Period::Deload);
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
        let is_done = self.done(workout).any(|(_, m)| m.period == period);
        let skipped = SkippedWorkout {
            period,
            workout_id: workout,
        };
        if is_done {
            WorkoutState::Done
        } else if self.mesocycle.skipped.contains(&skipped) {
            WorkoutState::Skipped
        } else {
            WorkoutState::ToDo
        }
    }

    pub fn counts(self, period: Period) -> Counts {
        let states: Vec<_> = self.workouts().map(|w| self.state(period, w.id)).collect();
        let count = |state| states.iter().filter(|other| **other == state).count();
        Counts {
            done: count(WorkoutState::Done),
            skipped: count(WorkoutState::Skipped),
            total: states.len(),
        }
    }

    /// Each time this workout was finished in this mesocycle, latest first.
    fn done(
        self,
        workout: Uuid,
    ) -> impl Iterator<Item = (&'a FinishedWorkout, &'a MesocycleWorkout)> {
        self.finished.iter().rev().filter_map(move |finished| {
            let mesocycle = finished.workout.mesocycle.as_ref()?;
            let is_same =
                mesocycle.id == self.mesocycle.id && finished.workout.workout_id == workout;
            is_same.then_some((finished, mesocycle))
        })
    }

    /// The workout with the sets logged last time as targets, without the
    /// exercises deleted for the rest of the mesocycle. What was logged in the
    /// deload doesn't count.
    pub fn with_targets(self, workout: &PlannedWorkout) -> PlannedWorkout {
        let done: Vec<_> = self
            .done(workout.id)
            .filter(|(_, mesocycle)| mesocycle.period != Period::Deload)
            .collect();
        let is_deleted = |exercise: Uuid| done.iter().any(|(_, m)| m.deleted.contains(&exercise));
        // Finished workouts only have exercises with logged sets.
        let logged_last = |exercise: Uuid| {
            let mut exercises = done.iter().flat_map(|(f, _)| &f.workout.exercises);
            let logged = exercises.find(|e| e.planned_id == exercise)?;
            Some(to_targets(logged.sets.iter().filter_map(|set| set.logged)))
        };
        let exercises = workout.exercises.iter();
        PlannedWorkout {
            exercises: exercises
                .filter(|exercise| !is_deleted(exercise.id))
                .map(|exercise| PlannedExercise {
                    sets: logged_last(exercise.id).unwrap_or_else(|| exercise.sets.clone()),
                    ..exercise.clone()
                })
                .collect(),
            ..workout.clone()
        }
    }
}

/// Sets next to each other with the same values are one group.
fn to_targets(sets: impl Iterator<Item = LoggedSet>) -> Vec<SetGroup> {
    let mut groups: Vec<SetGroup> = Vec::new();
    for set in sets {
        let group = SetGroup {
            count: 1,
            reps: RepTarget::Exact(set.reps),
            weight_grams: set.weight_grams,
            rir: set.rir,
        };
        let last = groups.last_mut().filter(|last| last.count < u8::MAX);
        let values = |group: &SetGroup| (group.reps, group.weight_grams, group.rir);
        match last.filter(|last| values(last) == values(&group)) {
            Some(last) => last.count += 1,
            None => groups.push(group),
        }
    }
    groups
}
