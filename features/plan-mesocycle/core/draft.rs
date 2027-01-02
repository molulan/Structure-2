//! A mesocycle as filled in, so also when it is not complete yet.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::text::{day_name, exercise_name, workout_name};
use crate::{
    create_exercises::core::Exercises,
    shared::{
        data_model::{Day, Exercise, Mesocycle, SetGroup, Workout, WorkoutExercise},
        list::{Direction, Removed, Row, rows},
        weight::is_digits,
    },
};

pub const MAX_MICROCYCLES: u8 = 52;
const MAX_DAYS: usize = 31;

pub const WRONG_MICROCYCLES: &str = "Enter 1 to 52 microcycles.";

/// What is stored of a draft.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unfinished {
    /// The mesocycle has the same id once it is saved.
    id: Uuid,
    name: String,
    /// As typed.
    microcycles: String,
    deload: bool,
    pub days: Vec<Day>,
}

impl Unfinished {
    fn is_empty(&self) -> bool {
        self.name.is_empty() && self.microcycles.is_empty() && self.deload && self.days.is_empty()
    }
}

/// Something that is missing or wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    NoName,
    NoMicrocycles,
    WrongMicrocycles,
    NoWorkout,
    /// Holds the id of the workout.
    NoExercises(Uuid),
    /// Holds the id of the exercise in the workout.
    NoSets(Uuid),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum RemovedPart {
    Day(Removed<Day>),
    Exercise {
        workout: Uuid,
        exercise: Removed<WorkoutExercise>,
    },
}

/// A day to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayRow {
    pub day: Day,
    pub name: String,
    /// Whether it was removed last, and only shows where it was.
    pub removed: bool,
}

impl DayRow {
    /// Because its exercises are deleted with it.
    pub fn asks_before_deleting(&self) -> bool {
        let workout = self.day.workout();
        workout.is_some_and(|workout| !workout.exercises.is_empty())
    }
}

/// The state of the pages to build a mesocycle.
#[derive(Debug)]
pub struct Draft {
    filled_in: Unfinished,
    /// What was removed last, until something else is changed.
    removed: Option<RemovedPart>,
    /// The workout that was just made by duplicating, until something else is
    /// changed.
    duplicate: Option<Uuid>,
    /// Problems to show, until they are solved.
    marked: Vec<Problem>,
    /// Why it could not be saved, until something is changed.
    message: Option<String>,
}

impl Draft {
    /// Starts empty without an unfinished mesocycle.
    pub fn new(unfinished: Option<Unfinished>) -> Self {
        let mut draft = Self {
            filled_in: unfinished.unwrap_or_else(|| Unfinished {
                id: Uuid::new_v4(),
                name: String::new(),
                microcycles: String::new(),
                deload: true,
                days: Vec::new(),
            }),
            removed: None,
            duplicate: None,
            marked: Vec::new(),
            message: None,
        };
        // The user left the field before the app closed.
        draft.leave_microcycles();
        draft
    }

    pub fn id(&self) -> Uuid {
        self.filled_in.id
    }

    /// `None` while nothing is filled in or changed.
    pub fn unfinished(&self) -> Option<&Unfinished> {
        Some(&self.filled_in).filter(|filled_in| !filled_in.is_empty())
    }

    pub fn name(&self) -> &str {
        &self.filled_in.name
    }

    pub fn set_name(&mut self, name: String) {
        self.filled_in.name = name;
        self.changed();
    }

    /// The number of microcycles, as typed.
    pub fn microcycles(&self) -> &str {
        &self.filled_in.microcycles
    }

    /// Keeps the old text if `text` does not fit in the field.
    pub fn set_microcycles(&mut self, text: &str) {
        if is_digits(text, 2) {
            self.filled_in.microcycles = text.into();
            self.changed();
        }
    }

    /// Call when the user leaves the field, to mark a wrong number.
    pub fn leave_microcycles(&mut self) {
        if self.microcycles_problem() == Some(Problem::WrongMicrocycles) {
            self.mark(Problem::WrongMicrocycles);
        }
    }

    pub fn deload(&self) -> bool {
        self.filled_in.deload
    }

    pub fn set_deload(&mut self, deload: bool) {
        if deload != self.filled_in.deload {
            self.filled_in.deload = deload;
            self.changed();
        }
    }

    pub fn days(&self) -> &[Day] {
        &self.filled_in.days
    }

    /// The days, with the one removed last while that can be undone.
    pub fn day_rows(&self) -> Vec<DayRow> {
        let removed = match &self.removed {
            Some(RemovedPart::Day(removed)) => Some(removed),
            _ => None,
        };
        let mut number = 1;
        let to_row = |Row { item: day, removed }: Row<Day>| {
            let name = day_name(day, number);
            // What was removed has the number that the next workout has now.
            if day.workout().is_some() && !removed {
                number += 1;
            }
            DayRow {
                day: day.clone(),
                name,
                removed,
            }
        };
        let rows = rows(&self.filled_in.days, removed).into_iter();
        rows.map(to_row).collect()
    }

    pub fn can_add_day(&self) -> bool {
        self.filled_in.days.len() < MAX_DAYS
    }

    /// Adds a workout without exercises to the end.
    pub fn add_workout(&mut self) {
        self.add_day(Day::Workout(Workout {
            id: Uuid::new_v4(),
            name: String::new(),
            exercises: Vec::new(),
        }));
    }

    pub fn add_rest_day(&mut self) {
        self.add_day(Day::Rest(Uuid::new_v4()));
    }

    fn add_day(&mut self, day: Day) {
        if self.can_add_day() {
            self.filled_in.days.push(day);
            self.changed();
        }
    }

    /// Adds a copy of the workout directly after it.
    pub fn duplicate(&mut self, workout: Uuid) {
        let Some(index) = self.day_position(workout).filter(|_| self.can_add_day()) else {
            return;
        };
        let Day::Workout(mut copy) = self.filled_in.days[index].clone() else {
            return;
        };
        copy.id = Uuid::new_v4();
        for exercise in &mut copy.exercises {
            exercise.id = Uuid::new_v4();
        }
        self.changed();
        self.duplicate = Some(copy.id);
        self.filled_in.days.insert(index + 1, Day::Workout(copy));
    }

    pub fn is_duplicate(&self, day: Uuid) -> bool {
        self.duplicate == Some(day)
    }

    pub fn remove_day(&mut self, day: Uuid) {
        if let Some(index) = self.day_position(day) {
            let removed = Removed::take_from(&mut self.filled_in.days, index);
            self.changed();
            self.removed = Some(RemovedPart::Day(removed));
        }
    }

    /// Puts back the day or exercise that was removed last.
    pub fn undo_remove(&mut self) {
        match self.removed.take() {
            Some(RemovedPart::Day(removed)) => removed.put_back(&mut self.filled_in.days),
            Some(RemovedPart::Exercise { workout, exercise }) => {
                if let Some(workout) = self.workout_mut(workout) {
                    exercise.put_back(&mut workout.exercises);
                }
            }
            None => return,
        }
        self.changed();
    }

    pub fn can_reorder_days(&self) -> bool {
        self.filled_in.days.len() > 1
    }

    pub fn can_move_day(&self, day: Uuid, direction: Direction) -> bool {
        let from = self.day_position(day);
        from.and_then(|from| direction.from(from, self.filled_in.days.len()))
            .is_some()
    }

    pub fn move_day(&mut self, day: Uuid, direction: Direction) {
        if let Some(from) = self.day_position(day)
            && let Some(to) = direction.from(from, self.filled_in.days.len())
        {
            self.filled_in.days.swap(from, to);
            self.changed();
        }
    }

    pub fn workout(&self, id: Uuid) -> Option<&Workout> {
        let mut workouts = self.filled_in.days.iter().filter_map(Day::workout);
        workouts.find(|workout| workout.id == id)
    }

    /// Its place among the workouts, from 1.
    pub fn workout_number(&self, id: Uuid) -> Option<usize> {
        let mut workouts = self.filled_in.days.iter().filter_map(Day::workout);
        Some(workouts.position(|workout| workout.id == id)? + 1)
    }

    pub fn set_workout_name(&mut self, workout: Uuid, name: String) {
        self.change_workout(workout, |workout| workout.name = name);
    }

    /// The exercises of a workout, with the one removed last while that can be
    /// undone.
    pub fn exercise_rows(&self, workout: Uuid) -> Vec<Row<'_, WorkoutExercise>> {
        let removed = match &self.removed {
            Some(RemovedPart::Exercise {
                workout: from,
                exercise,
            }) if *from == workout => Some(exercise),
            _ => None,
        };
        let workout = self.workout(workout);
        workout.map_or_else(Vec::new, |workout| rows(&workout.exercises, removed))
    }

    /// Adds the exercises to the end, without sets.
    pub fn add_exercises(&mut self, workout: Uuid, exercises: Vec<Exercise>) {
        let exercises = exercises.into_iter().map(|exercise| WorkoutExercise {
            id: Uuid::new_v4(),
            exercise_id: exercise.id,
            sets: Vec::new(),
        });
        self.change_workout(workout, |workout| workout.exercises.extend(exercises));
    }

    pub fn set_sets(&mut self, workout: Uuid, exercise: Uuid, sets: Vec<SetGroup>) {
        self.change_workout(workout, |workout| {
            if let Some(exercise) = workout.exercises.iter_mut().find(|e| e.id == exercise) {
                exercise.sets = sets;
            }
        });
    }

    pub fn remove_exercise(&mut self, workout: Uuid, exercise: Uuid) {
        let mut removed = None;
        self.change_workout(workout, |workout| {
            let index = workout.exercises.iter().position(|e| e.id == exercise);
            removed = index.map(|index| Removed::take_from(&mut workout.exercises, index));
        });
        if let Some(exercise) = removed {
            self.removed = Some(RemovedPart::Exercise { workout, exercise });
        }
    }

    pub fn can_move_exercise(&self, workout: Uuid, exercise: Uuid, direction: Direction) -> bool {
        let workout = self.workout(workout);
        workout.is_some_and(|workout| destination(workout, exercise, direction).is_some())
    }

    pub fn move_exercise(&mut self, workout: Uuid, exercise: Uuid, direction: Direction) {
        self.change_workout(workout, |workout| {
            if let Some((from, to)) = destination(workout, exercise, direction) {
                workout.exercises.swap(from, to);
            }
        });
    }

    /// Whether to show the problem. That starts when the user tries to save, or
    /// leaves the field with a wrong number of microcycles.
    pub fn is_marked(&self, problem: Problem) -> bool {
        self.marked.contains(&problem)
    }

    /// Why it could not be saved, until something is changed.
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }

    #[cfg(test)]
    pub fn marked(&self) -> &[Problem] {
        &self.marked
    }

    pub fn can_save(&self) -> bool {
        self.problems().is_empty()
    }

    /// Hides which problems there are.
    pub fn unmark(&mut self) {
        self.marked.clear();
        self.message = None;
    }

    /// The mesocycle to save, or `None` while something is missing or wrong.
    /// Marks that, and says it in the message.
    pub fn finish(&mut self, exercises: &Exercises) -> Option<Mesocycle> {
        let problems = self.problems();
        self.message = match problems[..] {
            [] => None,
            [problem] => Some(self.describe(problem, exercises)),
            _ => Some("Fill in what is marked in red.".into()),
        };
        for problem in problems {
            self.mark(problem);
        }
        if self.message.is_some() {
            return None;
        }

        let mut days = self.filled_in.days.clone();
        for day in &mut days {
            if let Day::Workout(workout) = day {
                workout.name = workout.name.trim().into();
            }
        }
        Some(Mesocycle {
            id: self.filled_in.id,
            name: self.filled_in.name.trim().into(),
            microcycles: self.filled_in.microcycles.parse().ok()?,
            deload: self.filled_in.deload,
            days,
        })
    }

    /// Everything that is missing or wrong, from top to bottom.
    fn problems(&self) -> Vec<Problem> {
        let mut problems = Vec::new();
        if self.filled_in.name.trim().is_empty() {
            problems.push(Problem::NoName);
        }
        problems.extend(self.microcycles_problem());
        if self.filled_in.days.iter().all(|d| d.workout().is_none()) {
            problems.push(Problem::NoWorkout);
        }
        for workout in self.filled_in.days.iter().filter_map(Day::workout) {
            if workout.exercises.is_empty() {
                problems.push(Problem::NoExercises(workout.id));
            }
            let without_sets = workout.exercises.iter().filter(|e| e.sets.is_empty());
            problems.extend(without_sets.map(|exercise| Problem::NoSets(exercise.id)));
        }
        problems
    }

    fn microcycles_problem(&self) -> Option<Problem> {
        match self.filled_in.microcycles.parse() {
            Ok(1..=MAX_MICROCYCLES) => None,
            Ok(_) => Some(Problem::WrongMicrocycles),
            Err(_) => Some(Problem::NoMicrocycles),
        }
    }

    fn describe(&self, problem: Problem, exercises: &Exercises) -> String {
        let name = |workout: &Workout| {
            let number = self.workout_number(workout.id).unwrap_or_default();
            workout_name(workout, number)
        };
        match problem {
            Problem::NoName => "Enter a name.".into(),
            Problem::NoMicrocycles => "Enter the number of microcycles.".into(),
            Problem::WrongMicrocycles => WRONG_MICROCYCLES.into(),
            Problem::NoWorkout => "Add a workout.".into(),
            Problem::NoExercises(id) => {
                let workout = self.workout(id).map(name).unwrap_or_default();
                format!("Add exercises to {workout}.")
            }
            Problem::NoSets(id) => {
                let mut workouts = self.filled_in.days.iter().filter_map(Day::workout);
                let found = workouts.find_map(|workout| {
                    let exercise = workout.exercises.iter().find(|e| e.id == id)?;
                    Some((
                        exercise_name(exercises, exercise.exercise_id),
                        name(workout),
                    ))
                });
                let (exercise, workout) = found.unwrap_or_default();
                format!("Add sets to {exercise} in {workout}.")
            }
        }
    }

    fn mark(&mut self, problem: Problem) {
        if !self.is_marked(problem) {
            self.marked.push(problem);
        }
    }

    /// Call after every change. Hides what only shows until then.
    fn changed(&mut self) {
        self.removed = None;
        self.duplicate = None;
        self.message = None;
        let problems = self.problems();
        self.marked.retain(|problem| problems.contains(problem));
    }

    /// Only counts as a change if the workout is different after it.
    fn change_workout(&mut self, id: Uuid, change: impl FnOnce(&mut Workout)) {
        if let Some(workout) = self.workout_mut(id) {
            let before = workout.clone();
            change(workout);
            if *workout != before {
                self.changed();
            }
        }
    }

    fn workout_mut(&mut self, id: Uuid) -> Option<&mut Workout> {
        self.filled_in.days.iter_mut().find_map(|day| match day {
            Day::Workout(workout) if workout.id == id => Some(workout),
            _ => None,
        })
    }

    fn day_position(&self, id: Uuid) -> Option<usize> {
        self.filled_in.days.iter().position(|day| day.id() == id)
    }
}

/// The current and next index of the exercise.
fn destination(workout: &Workout, exercise: Uuid, direction: Direction) -> Option<(usize, usize)> {
    let from = workout.exercises.iter().position(|e| e.id == exercise)?;
    let to = direction.from(from, workout.exercises.len())?;
    Some((from, to))
}
