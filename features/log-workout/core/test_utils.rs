//! What the tests of `core` share.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use super::*;
use crate::shared::data_model::{RepTarget, SetGroup, WorkoutExercise};

pub const RANGE: RepTarget = RepTarget::Range {
    lowest: 8,
    highest: 12,
};

#[derive(Clone, Default)]
pub struct FakeStorage {
    pub saved: Rc<RefCell<LoggedWorkouts>>,
    pub fails: Rc<Cell<bool>>,
}

impl FakeStorage {
    fn check(&self) -> io::Result<()> {
        if self.fails.get() {
            return Err(io::Error::other("storage failed"));
        }
        Ok(())
    }
}

impl LoggedWorkoutStorage for FakeStorage {
    fn load(&self) -> io::Result<LoggedWorkouts> {
        self.check()?;
        Ok(self.saved.borrow().clone())
    }

    fn save(&self, workouts: &LoggedWorkouts) -> io::Result<()> {
        self.check()?;
        *self.saved.borrow_mut() = workouts.clone();
        Ok(())
    }
}

pub fn group(count: u8, reps: RepTarget, weight_grams: Option<u32>, rir: Option<u8>) -> SetGroup {
    SetGroup {
        count,
        reps,
        weight_grams,
        rir,
    }
}

/// `count` sets of 10 × 100 kg @ RIR 2.
pub fn exact(count: u8) -> Vec<SetGroup> {
    vec![group(count, RepTarget::Exact(10), Some(100_000), Some(2))]
}

pub fn range(count: u8) -> Vec<SetGroup> {
    vec![group(count, RANGE, Some(20_000), None)]
}

pub fn plan(exercises: Vec<Vec<SetGroup>>) -> Workout {
    let exercises = exercises.into_iter().map(|sets| WorkoutExercise {
        id: Uuid::new_v4(),
        exercise_id: Uuid::new_v4(),
        sets,
    });
    Workout {
        id: Uuid::new_v4(),
        name: "Push day".into(),
        exercises: exercises.collect(),
    }
}

/// A started workout, with short ways to do and see things.
pub struct Test {
    pub log: WorkoutLog,
    pub storage: FakeStorage,
}

impl Test {
    pub fn start(exercises: Vec<Vec<SetGroup>>) -> Self {
        let storage = FakeStorage::default();
        let mut log = WorkoutLog::load(storage.clone());
        log.start(&plan(exercises), |_| Some("Bench press".into()));
        Self { log, storage }
    }

    pub fn saved_open(&self) -> StartedWorkout {
        self.storage.saved.borrow().open.clone().unwrap()
    }
}
