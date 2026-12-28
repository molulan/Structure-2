//! State and rules for logging a workout. Must not depend on a UI framework.

#[cfg(test)]
mod test_utils;
mod text;
mod view;

use std::{
    io,
    time::{SystemTime, UNIX_EPOCH},
};

use uuid::Uuid;

pub use self::{text::exercise_name, view::WorkoutView};
use crate::shared::data_model::{
    LoggedWorkouts, PlannedExercise, StartedExercise, StartedSet, StartedWorkout, Workout,
};

/// Where logged workouts are kept between app starts.
pub trait LoggedWorkoutStorage {
    /// Returns the default if nothing was saved yet. After an error, `save`
    /// must not destroy the data that could not be read.
    fn load(&self) -> io::Result<LoggedWorkouts>;

    /// Replaces everything saved before. After an error, the previous data
    /// must still be there.
    fn save(&self, workouts: &LoggedWorkouts) -> io::Result<()>;
}

/// What could not be stored, to show it there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// Holds the `Workout.id`.
    Start(Uuid),
    Discard,
}

/// The open workout. Always matches what is in storage.
pub struct WorkoutLog {
    saved: LoggedWorkouts,
    storage: Box<dyn LoggedWorkoutStorage>,
    failure: Option<Failure>,
}

impl WorkoutLog {
    /// Starts empty if the logged workouts cannot be read.
    pub fn load(storage: impl LoggedWorkoutStorage + 'static) -> Self {
        let saved = storage.load().unwrap_or_else(|error| {
            tracing::error!("Could not load logged workouts: {error}");
            LoggedWorkouts::default()
        });
        Self {
            saved,
            storage: Box::new(storage),
            failure: None,
        }
    }

    /// The open workout.
    pub fn workout(&self) -> Option<WorkoutView> {
        let workout = self.saved.open.as_ref()?;
        Some(view::view(workout))
    }

    pub fn failure(&self) -> Option<Failure> {
        self.failure
    }

    /// Does nothing while a workout is open. `exercise_name` finds a name by
    /// `Exercise.id`.
    pub fn start(&mut self, workout: &Workout, exercise_name: impl Fn(Uuid) -> Option<String>) {
        if self.saved.open.is_some() {
            return;
        }
        let plan: Vec<_> = workout
            .exercises
            .iter()
            .map(|exercise| PlannedExercise {
                id: exercise.id,
                exercise_id: exercise.exercise_id,
                name: exercise_name(exercise.exercise_id),
                sets: exercise.sets.clone(),
            })
            .collect();
        let started = StartedWorkout {
            id: Uuid::new_v4(),
            workout_id: workout.id,
            name: workout.name.clone(),
            started_at: now(),
            exercises: plan.iter().map(start_exercise).collect(),
            plan,
        };
        self.store_open(Some(started), Failure::Start(workout.id));
    }

    pub fn discard(&mut self) {
        self.store_open(None, Failure::Discard);
    }

    fn store_open(&mut self, open: Option<StartedWorkout>, failure: Failure) -> bool {
        let before = std::mem::replace(&mut self.saved.open, open);
        let stored = self.save(failure);
        if !stored {
            self.saved.open = before;
        }
        stored
    }

    fn save(&mut self, failure: Failure) -> bool {
        match self.storage.save(&self.saved) {
            Ok(()) => {
                self.failure = None;
                true
            }
            Err(error) => {
                tracing::error!("Could not save logged workouts: {error}");
                self.failure = Some(failure);
                false
            }
        }
    }
}

/// In whole seconds since 1970, in UTC.
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

fn start_exercise(planned: &PlannedExercise) -> StartedExercise {
    let count: u16 = planned
        .sets
        .iter()
        .map(|group| u16::from(group.count))
        .sum();
    StartedExercise {
        planned_id: planned.id,
        sets: (0..count)
            .map(|index| StartedSet {
                id: Uuid::new_v4(),
                planned_set: Some(index),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        test_utils::{FakeStorage, RANGE, Test, exact, group, plan, range},
        *,
    };
    use crate::shared::data_model::RepTarget;

    // Starting

    #[test]
    fn starting_copies_the_plan_with_one_entry_per_set() {
        let storage = FakeStorage::default();
        let mut log = WorkoutLog::load(storage.clone());
        let mut workout = plan(vec![
            vec![
                group(2, RANGE, Some(20_000), None),
                group(1, RepTarget::Amrap, None, Some(0)),
            ],
            exact(1),
        ]);
        // The same exercise twice.
        workout.exercises[1].exercise_id = workout.exercises[0].exercise_id;
        let dip = workout.exercises[0].exercise_id;
        let before = now();
        log.start(&workout, |id| (id == dip).then(|| "Dip".into()));

        let started = storage.saved.borrow().open.clone().unwrap();
        assert!((before..=now()).contains(&started.started_at));
        assert_ne!(started.id, workout.id);
        assert_eq!(started.workout_id, workout.id);
        assert_eq!(started.name, "Push day");
        for (planned, exercise) in started.plan.iter().zip(&workout.exercises) {
            assert_eq!(planned.id, exercise.id);
            assert_eq!(planned.exercise_id, exercise.exercise_id);
            assert_eq!(planned.name.as_deref(), Some("Dip"));
            assert_eq!(planned.sets, exercise.sets);
        }
        let sets: Vec<_> = started.exercises.iter().map(|e| e.sets.len()).collect();
        assert_eq!(sets, [3, 1]);
    }

    #[test]
    fn only_one_workout_can_be_open() {
        let mut test = Test::start(vec![exact(1)]);
        let open = test.saved_open();
        test.log.start(&plan(vec![range(3)]), |_| None);
        assert_eq!(test.saved_open(), open);
    }

    #[test]
    fn starting_that_cannot_be_stored_opens_nothing() {
        let storage = FakeStorage::default();
        let mut log = WorkoutLog::load(storage.clone());
        storage.fails.set(true);
        let workout = plan(vec![exact(1)]);
        log.start(&workout, |_| None);
        assert_eq!(log.workout(), None);
        assert_eq!(log.failure(), Some(Failure::Start(workout.id)));
    }

    #[test]
    fn starts_empty_when_loading_fails() {
        let storage = FakeStorage::default();
        storage.fails.set(true);
        assert_eq!(WorkoutLog::load(storage).workout(), None);
    }

    // Discarding

    #[test]
    fn times_are_whole_seconds_since_1970() {
        // Between 2020 and 2100.
        assert!((1_577_836_800..4_102_444_800).contains(&now()));
    }

    #[test]
    fn discarding_that_cannot_be_stored_changes_nothing() {
        let mut test = Test::start(vec![exact(2), exact(1)]);
        let before = test.log.workout();
        test.storage.fails.set(true);
        test.log.discard();
        assert_eq!(test.log.failure(), Some(Failure::Discard));
        assert_eq!(test.log.workout(), before);
    }

    #[test]
    fn discarding_keeps_nothing() {
        let mut test = Test::start(vec![exact(2)]);
        test.log.discard();
        assert_eq!(test.log.workout(), None);
        assert_eq!(*test.storage.saved.borrow(), LoggedWorkouts::default());
    }
}
