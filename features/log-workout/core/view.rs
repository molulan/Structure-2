//! What the screen of the open workout shows.

use uuid::Uuid;

use super::{
    Removed, Session, count_logged,
    typed::{Values, values},
};
use crate::shared::data_model::{RepTarget, SetGroup, StartedExercise, StartedWorkout};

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
    pub sets: Vec<SetRow>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetRow {
    Set(SetView),
    /// The number that the set deleted last had, in its place.
    Removed(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetView {
    pub id: Uuid,
    /// Counted from 1.
    pub number: usize,
    pub is_current: bool,
    pub target: Option<RepTarget>,
    /// Empty if not typed.
    pub reps: String,
    /// As typed, in kg.
    pub weight: String,
    pub rir: Option<u8>,
    /// Whether the app filled in the weight, and the user did not type it.
    pub weight_is_filled_in: bool,
    pub rir_is_filled_in: bool,
    pub shows_weight_error: bool,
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
    let mut sets: Vec<_> = exercise
        .sets
        .iter()
        .zip(values(exercise, plan, &session.typed))
        .enumerate()
        .map(|(index, (set, values))| {
            let is_current = session.current == Some(set.id);
            SetRow::Set(set_view(set.id, index + 1, is_current, values))
        })
        .collect();
    if let Some(Removed::Set {
        exercise, index, ..
    }) = &session.removed
        && *exercise == id
    {
        sets.insert(*index, SetRow::Removed(index + 1));
    }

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
        sets,
    }
}

fn set_view(id: Uuid, number: usize, is_current: bool, values: Values) -> SetView {
    SetView {
        id,
        number,
        is_current,
        target: values.target,
        reps: values.reps,
        weight: values.weight,
        rir: values.rir,
        weight_is_filled_in: values.weight_is_filled_in,
        rir_is_filled_in: values.rir_is_filled_in,
        shows_weight_error: values.shows_weight_error,
    }
}

#[cfg(test)]
mod tests {
    use crate::log_workout::core::{
        Field,
        test_utils::{Test, exact},
    };

    #[test]
    fn the_plan_shows_until_a_set_is_deleted() {
        let changes: [fn(&mut Test); 1] = [|test| test.log.delete_set(test.id(0, 1))];
        for change in changes {
            let mut test = Test::start(vec![exact(2)]);
            test.type_text(0, 0, Field::Reps, "9");
            assert_eq!(test.exercise(0).untouched_plan, Some(exact(2)));
            change(&mut test);
            assert_eq!(test.exercise(0).untouched_plan, None);
        }
    }
}
