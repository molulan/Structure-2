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
    /// How many sets are logged, of all exercises together.
    pub logged: usize,
    pub total: usize,
    /// Whether at least one set is logged.
    pub can_finish: bool,
    pub all_logged: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExerciseRow {
    Exercise(ExerciseView),
    /// The exercise deleted last, in its place.
    Removed {
        /// `None` if the exercise could not be found.
        name: Option<String>,
        /// Whether it is gone for the rest of the mesocycle.
        for_the_rest: bool,
    },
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
    /// The planned sets, while nothing is logged, added or deleted.
    pub untouched_plan: Option<Vec<SetGroup>>,
    pub sets: Vec<SetRow>,
}

impl ExerciseView {
    pub fn is_done(&self) -> bool {
        self.total > 0 && self.logged == self.total
    }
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
    pub is_logged: bool,
    /// Whether confirming would log the set with these values.
    pub can_log: bool,
    /// `None` for a set that was added without one above it.
    pub target: Option<RepTarget>,
    /// Empty if not typed, also when the target would be logged.
    pub reps: String,
    /// As typed, in kg.
    pub weight: String,
    pub rir: Option<u8>,
    /// Whether the app filled in the weight, and the user did not type it.
    pub weight_is_filled_in: bool,
    pub rir_is_filled_in: bool,
    pub shows_weight_error: bool,
    /// Whether it can't be logged without reps in reserve.
    pub needs_rir: bool,
    pub shows_rir_error: bool,
}

pub fn view(workout: &StartedWorkout, session: &Session) -> WorkoutView {
    let exercises = &workout.exercises;
    let logged: usize = exercises.iter().map(count_logged).sum();
    let total: usize = exercises.iter().map(|e| e.sets.len()).sum();
    let mut rows: Vec<_> = exercises
        .iter()
        .map(|e| ExerciseRow::Exercise(exercise_view(workout, e, session)))
        .collect();
    if let Some(Removed::Exercise {
        index,
        exercise,
        for_the_rest,
    }) = &session.removed
    {
        let removed = ExerciseRow::Removed {
            name: workout.planned(exercise).and_then(|p| p.name.clone()),
            for_the_rest: *for_the_rest,
        };
        rows.insert(*index, removed);
    }
    WorkoutView {
        name: workout.name.clone(),
        exercises: rows,
        logged,
        total,
        can_finish: logged > 0,
        all_logged: logged > 0 && logged == total,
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
        .zip(values(workout, exercise, &session.typed))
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
        // An added set after a deleted one keeps the number of sets the same.
        logged == 0
            && exercise.sets.len() == count
            && exercise.sets.iter().all(|set| set.planned_set.is_some())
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
        is_logged: values.is_logged,
        can_log: values.to_logged().is_some(),
        target: values.target,
        reps: values.reps,
        weight: values.weight,
        rir: values.rir,
        weight_is_filled_in: values.weight_is_filled_in,
        rir_is_filled_in: values.rir_is_filled_in,
        shows_weight_error: values.shows_weight_error,
        needs_rir: values.needs_rir,
        shows_rir_error: values.shows_rir_error,
    }
}

#[cfg(test)]
mod tests {
    use crate::log_workout::core::{
        Field,
        test_utils::{Test, exact},
    };

    #[test]
    fn the_plan_shows_until_a_set_is_logged_added_or_deleted() {
        let changes: [fn(&mut Test); 4] = [
            |test| assert_eq!(test.done(0, 0), None),
            |test| test.add_set(0),
            |test| test.log.delete_set(test.id(0, 1)),
            |test| {
                test.log.delete_set(test.id(0, 1));
                test.add_set(0);
            },
        ];
        for change in changes {
            let mut test = Test::start(vec![exact(2)]);
            test.type_text(0, 0, Field::Reps, "9");
            assert_eq!(test.exercise(0).untouched_plan, Some(exact(2)));
            change(&mut test);
            assert_eq!(test.exercise(0).untouched_plan, None);
        }
    }

    #[test]
    fn an_exercise_is_done_when_all_its_sets_are_logged() {
        let mut test = Test::start(vec![exact(2)]);
        test.done(0, 0);
        let exercise = test.exercise(0);
        assert_eq!((exercise.logged, exercise.total), (1, 2));
        assert!(!exercise.is_done());
        test.done(0, 1);
        assert!(test.exercise(0).is_done());
        test.log.delete_set(test.id(0, 0));
        test.log.delete_set(test.id(0, 0));
        assert!(!test.exercise(0).is_done());
    }

    #[test]
    fn a_workout_counts_the_sets_that_are_there_now() {
        let mut test = Test::start(vec![exact(3), exact(2), exact(1)]);
        let count = |test: &Test| {
            let workout = test.log.workout().unwrap();
            (workout.logged, workout.total)
        };
        assert_eq!(count(&test), (0, 6));
        test.done(0, 0);
        test.done(1, 0);
        assert_eq!(count(&test), (2, 6));
        test.add_set(0);
        test.log.delete_set(test.id(1, 0));
        test.delete_exercise(2);
        assert_eq!(count(&test), (1, 5));
    }
}
