//! What the tests of `core` share.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use super::*;
use crate::shared::data_model::{LoggedSet, Period, RepTarget, SetGroup, WorkoutExercise};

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

/// A started workout, with short ways to do and see things. Exercises and sets
/// are given by their index.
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

    /// The same, but the workout belongs to a mesocycle.
    pub fn start_in_mesocycle(exercises: Vec<Vec<SetGroup>>) -> Self {
        let mut test = Self::start(exercises);
        let open = test.log.saved.open.as_mut().unwrap();
        open.mesocycle = Some(MesocycleWorkout {
            id: Uuid::new_v4(),
            period: Period::Microcycle(1),
            deleted: Vec::new(),
        });
        test
    }

    /// As after the app was closed.
    pub fn reopen(&mut self) {
        self.log = WorkoutLog::load(self.storage.clone());
    }

    pub fn exercise(&self, exercise: usize) -> ExerciseView {
        let views = self.log.workout().unwrap().exercises.into_iter();
        let mut views = views.filter_map(|row| match row {
            ExerciseRow::Exercise(view) => Some(view),
            ExerciseRow::Removed { .. } => None,
        });
        views.nth(exercise).unwrap()
    }

    pub fn sets(&self, exercise: usize) -> Vec<SetView> {
        let rows = self.exercise(exercise).sets.into_iter();
        let sets = rows.filter_map(|row| match row {
            SetRow::Set(view) => Some(view),
            SetRow::Removed(_) => None,
        });
        sets.collect()
    }

    pub fn set(&self, exercise: usize, set: usize) -> SetView {
        self.sets(exercise).swap_remove(set)
    }

    pub fn id(&self, exercise: usize, set: usize) -> Uuid {
        self.set(exercise, set).id
    }

    pub fn weights(&self, exercise: usize) -> Vec<String> {
        self.sets(exercise).into_iter().map(|s| s.weight).collect()
    }

    /// The indexes of the current set.
    pub fn current(&self) -> Option<(usize, usize)> {
        let all = (0..self.count()).flat_map(|exercise| {
            let sets = self.sets(exercise).into_iter().enumerate();
            sets.map(move |(index, set)| (exercise, index, set.is_current))
        });
        let current: Vec<_> = all.filter(|(.., is_current)| *is_current).collect();
        assert!(current.len() <= 1);
        current.first().map(|&(exercise, set, _)| (exercise, set))
    }

    pub fn count(&self) -> usize {
        self.log.saved.open.as_ref().unwrap().exercises.len()
    }

    pub fn open(&self) -> Vec<bool> {
        let open = (0..self.count()).map(|exercise| self.exercise(exercise).is_open);
        open.collect()
    }

    pub fn done(&mut self, exercise: usize, set: usize) -> Option<Field> {
        self.log.done(self.id(exercise, set))
    }

    pub fn type_text(&mut self, exercise: usize, set: usize, field: Field, text: &str) {
        self.log.set_text(self.id(exercise, set), field, text);
    }

    pub fn type_and_log(&mut self, exercise: usize, set: usize, reps: &str) {
        self.type_text(exercise, set, Field::Reps, reps);
        self.done(exercise, set);
        assert!(self.set(exercise, set).is_logged);
    }

    pub fn add_set(&mut self, exercise: usize) {
        self.log.add_set(self.exercise(exercise).id);
    }

    pub fn delete_exercise(&mut self, exercise: usize) {
        self.log.delete_exercise(self.exercise(exercise).id, false);
    }

    pub fn saved_open(&self) -> StartedWorkout {
        self.storage.saved.borrow().open.clone().unwrap()
    }

    pub fn saved_set(&self, exercise: usize, set: usize) -> Option<LoggedSet> {
        self.saved_open().exercises[exercise].sets[set].logged
    }

    /// Whether everything that is not typed was stored.
    pub fn is_stored(&self) -> bool {
        *self.storage.saved.borrow() == self.log.saved
    }
}

pub fn logged(reps: u8, weight_grams: Option<u32>, rir: Option<u8>) -> Option<LoggedSet> {
    Some(LoggedSet {
        reps,
        weight_grams,
        rir,
    })
}
