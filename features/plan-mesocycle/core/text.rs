//! How a mesocycle reads.

use crate::shared::data_model::{Day, Workout};

/// For example "1 workout" or "6 workouts".
pub fn count(number: usize, name: &str) -> String {
    format!("{number} {name}{}", if number == 1 { "" } else { "s" })
}

pub fn workout_count(days: &[Day]) -> usize {
    days.iter().filter(|day| day.workout().is_some()).count()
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
