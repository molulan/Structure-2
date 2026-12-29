//! How a mesocycle reads.

use uuid::Uuid;

use crate::{
    create_exercises::core::Exercises,
    shared::data_model::{Day, Workout, WorkoutExercise},
};

/// For example "1 workout" or "6 workouts".
pub fn count(number: usize, name: &str) -> String {
    format!("{number} {name}{}", if number == 1 { "" } else { "s" })
}

pub fn workout_count(days: &[Day]) -> usize {
    days.iter().filter(|day| day.workout().is_some()).count()
}

pub fn set_count(exercise: &WorkoutExercise) -> usize {
    exercise
        .sets
        .iter()
        .map(|group| usize::from(group.count))
        .sum()
}

pub fn exercise_name(exercises: &Exercises, id: Uuid) -> String {
    let exercise = exercises.get(id);
    exercise.map_or("Unknown exercise", |e| &e.name).into()
}

/// `number` is the place of the next workout among the workouts, from 1.
pub fn day_name(day: &Day, number: usize) -> String {
    match day {
        Day::Workout(workout) => workout_name(workout, number),
        Day::Rest(_) => "Rest day".into(),
    }
}

/// `number` is its place among the workouts, from 1.
pub fn workout_name(workout: &Workout, number: usize) -> String {
    match workout.name.trim() {
        "" => format!("Workout {number}"),
        name => name.into(),
    }
}
