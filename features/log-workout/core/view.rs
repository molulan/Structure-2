//! What the screen of the open workout shows.

use crate::shared::data_model::StartedWorkout;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkoutView {
    pub name: String,
}

pub fn view(workout: &StartedWorkout) -> WorkoutView {
    WorkoutView {
        name: workout.name.clone(),
    }
}
