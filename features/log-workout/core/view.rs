//! What the screen of the open workout shows.

use uuid::Uuid;

use super::{Removed, Session, count_logged};
use crate::shared::data_model::{SetGroup, StartedExercise, StartedWorkout};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkoutView {
    pub name: String,
    pub exercises: Vec<ExerciseRow>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExerciseRow {
    Exercise(ExerciseView),
    /// The exercise deleted last, in its place. Has no name if it is unknown.
    Removed(Option<String>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExerciseView {
    pub id: Uuid,
    /// `None` if the exercise could not be found.
    pub name: Option<String>,
    pub is_open: bool,
    /// How many of its sets are logged.
    pub logged: usize,
    pub total: usize,
    /// The planned sets, while nothing is logged or deleted.
    pub untouched_plan: Option<Vec<SetGroup>>,
}

pub fn view(workout: &StartedWorkout, session: &Session) -> WorkoutView {
    let exercises = &workout.exercises;
    let mut rows: Vec<_> = exercises
        .iter()
        .map(|e| ExerciseRow::Exercise(exercise_view(workout, e, session)))
        .collect();
    if let Some(Removed::Exercise { index, exercise }) = &session.removed {
        let name = workout.planned(exercise).and_then(|p| p.name.clone());
        rows.insert(*index, ExerciseRow::Removed(name));
    }
    WorkoutView {
        name: workout.name.clone(),
        exercises: rows,
    }
}

fn exercise_view(
    workout: &StartedWorkout,
    exercise: &StartedExercise,
    session: &Session,
) -> ExerciseView {
    let plan = workout.planned(exercise);
    let id = exercise.planned_id;
    let logged = count_logged(exercise);
    let planned_sets = plan.map(|plan| &plan.sets);
    let is_untouched = |groups: &&Vec<SetGroup>| {
        let count: usize = groups.iter().map(|group| usize::from(group.count)).sum();
        logged == 0 && exercise.sets.len() == count
    };
    ExerciseView {
        id,
        name: plan.and_then(|plan| plan.name.clone()),
        is_open: session.unfolded.contains(&id),
        logged,
        total: exercise.sets.len(),
        untouched_plan: planned_sets.filter(is_untouched).cloned(),
    }
}
