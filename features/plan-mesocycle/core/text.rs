//! How a mesocycle reads.

use uuid::Uuid;

use crate::{
    create_exercises::core::Exercises,
    shared::data_model::{Day, Mesocycle, Workout, WorkoutExercise},
};

/// For example "1 workout" or "6 workouts".
pub fn count(number: usize, name: &str) -> String {
    format!("{number} {name}{}", if number == 1 { "" } else { "s" })
}

pub fn workout_count(days: &[Day]) -> usize {
    days.iter().filter(|day| day.workout().is_some()).count()
}

/// For example "6 microcycles and a deload".
pub fn length(mesocycle: &Mesocycle) -> String {
    let microcycles = count(mesocycle.microcycles.into(), "microcycle");
    let deload = if mesocycle.deload {
        " and a deload"
    } else {
        ""
    };
    microcycles + deload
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

/// The names of all days of a microcycle.
pub fn day_names(days: &[Day]) -> Vec<String> {
    let mut number = 1;
    let name = |day: &Day| {
        let name = day_name(day, number);
        number += usize::from(day.workout().is_some());
        name
    };
    days.iter().map(name).collect()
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
