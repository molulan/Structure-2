use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use super::{view::ActiveMesocycle, *};
use crate::{
    log_workout::core::{
        Failure as WorkoutFailure, Field,
        test_utils::{FakeStorage as FakeWorkouts, RANGE, group, plan},
    },
    shared::data_model::{RepTarget, SetGroup, Workout},
};

#[derive(Clone, Default)]
struct FakeStorage {
    saved: Rc<RefCell<Vec<StartedMesocycle>>>,
    fails: Rc<Cell<bool>>,
}

impl FakeStorage {
    fn check(&self) -> io::Result<()> {
        if self.fails.get() {
            return Err(io::Error::other("storage failed"));
        }
        Ok(())
    }
}

impl StartedMesocycleStorage for FakeStorage {
    fn load(&self) -> io::Result<Vec<StartedMesocycle>> {
        self.check()?;
        Ok(self.saved.borrow().clone())
    }

    fn save(&self, mesocycles: &[StartedMesocycle]) -> io::Result<()> {
        self.check()?;
        *self.saved.borrow_mut() = mesocycles.to_vec();
        Ok(())
    }
}

/// 2 sets of 8 to 12 reps @ RIR 2, without a weight.
fn entered() -> Vec<SetGroup> {
    vec![group(2, RANGE, None, Some(2))]
}

fn target(count: u8, reps: u8, kg: u32, rir: u8) -> SetGroup {
    group(count, RepTarget::Exact(reps), Some(kg * 1000), Some(rir))
}

/// Each workout has this many exercises.
fn mesocycle(name: &str, microcycles: u8, deload: bool, workouts: &[(&str, usize)]) -> Mesocycle {
    let workouts = workouts.iter().map(|&(name, exercises)| {
        Day::Workout(Workout {
            name: name.into(),
            ..plan(vec![entered(); exercises])
        })
    });
    Mesocycle {
        id: Uuid::new_v4(),
        name: name.into(),
        microcycles,
        deload,
        days: workouts.chain([Day::Rest(Uuid::new_v4())]).collect(),
    }
}

struct Test {
    mesocycles: MesocycleLog,
    log: WorkoutLog,
    storage: FakeStorage,
    workouts: FakeWorkouts,
}

impl Test {
    fn new() -> Self {
        let (storage, workouts) = (FakeStorage::default(), FakeWorkouts::default());
        Self {
            mesocycles: MesocycleLog::load(storage.clone()),
            log: WorkoutLog::load(workouts.clone()),
            storage,
            workouts,
        }
    }

    /// With an active mesocycle of the workouts A, B and C, and a rest day.
    fn start(microcycles: u8, deload: bool) -> Self {
        let mut test = Self::new();
        let workouts = [("A", 2), ("B", 1), ("C", 1)];
        assert!(test.start_mesocycle(&mesocycle("Strength", microcycles, deload, &workouts)));
        test
    }

    fn start_mesocycle(&mut self, mesocycle: &Mesocycle) -> bool {
        let name = |_| Some("Dip".into());
        self.mesocycles.start(mesocycle, name, &mut self.log)
    }

    /// As after the app was closed.
    fn reopen(&mut self) {
        self.mesocycles = MesocycleLog::load(self.storage.clone());
        self.log = WorkoutLog::load(self.workouts.clone());
    }

    fn has_active(&self) -> bool {
        self.mesocycles.active().is_some()
    }

    fn active(&self) -> &StartedMesocycle {
        self.mesocycles.active().unwrap()
    }

    fn progress(&self) -> Progress<'_> {
        self.mesocycles.progress(&self.log).unwrap()
    }

    fn current(&self) -> Option<Period> {
        self.progress().current()
    }

    fn next(&self) -> Option<&str> {
        self.progress().next().map(|workout| workout.name.as_str())
    }

    fn view(&self) -> ActiveMesocycle {
        self.mesocycles.active_view(&self.log).unwrap()
    }

    fn card(&self) -> PeriodCard {
        match self.view().card {
            Card::Period(card) => card,
            Card::Complete { .. } => panic!("the mesocycle is complete"),
        }
    }

    fn message(&self) -> Option<(&str, Option<&str>)> {
        let message = self.log.message()?;
        Some((&message.text, message.detail.as_deref()))
    }

    fn workout(&self, name: &str) -> &PlannedWorkout {
        let mut workouts = self.progress().workouts();
        workouts.find(|workout| workout.name == name).unwrap()
    }

    fn open(&mut self, name: &str) {
        let id = self.workout(name).id;
        self.mesocycles.start_workout(id, &mut self.log);
    }

    fn open_name(&self) -> Option<&str> {
        self.log.open().map(|open| open.name.as_str())
    }

    /// The `PlannedExercise.id` in the open workout.
    fn exercise(&self, exercise: usize) -> Uuid {
        self.log.open().unwrap().exercises[exercise].planned_id
    }

    fn set(&self, exercise: usize, set: usize) -> Uuid {
        self.log.open().unwrap().exercises[exercise].sets[set].id
    }

    /// Logs a set of the open workout.
    fn log_set(&mut self, exercise: usize, set: usize, reps: &str, kg: &str, rir: u8) {
        let set = self.set(exercise, set);
        self.log.set_text(set, Field::Reps, reps);
        self.log.set_text(set, Field::Weight, kg);
        self.log.set_rir(set, Some(rir));
        self.log.done(set);
    }

    fn finish(&mut self) {
        self.log.finish();
        self.log.confirm();
        assert_eq!(self.log.open(), None);
        self.mesocycles.workout_finished(&mut self.log);
    }

    /// Finishes a workout with one set logged.
    fn do_workout(&mut self, name: &str) {
        self.open(name);
        assert_eq!(self.open_name(), Some(name));
        self.log_set(0, 0, "8", "", 2);
        self.finish();
    }

    fn do_microcycle(&mut self) {
        for name in ["A", "B", "C"] {
            self.do_workout(name);
        }
    }

    /// Skips the next workout, also if it is the last one to do.
    fn skip(&mut self) -> bool {
        self.mesocycles.skip(&mut self.log) || self.confirm()
    }

    fn confirm(&mut self) -> bool {
        self.mesocycles.confirm(&mut self.log)
    }

    fn add_microcycle(&mut self) -> bool {
        self.mesocycles.add_microcycle(&mut self.log)
    }

    /// The targets of each exercise that a workout would have now.
    fn targets(&self, name: &str) -> Vec<Vec<SetGroup>> {
        let workout = self.progress().with_targets(self.workout(name));
        workout.exercises.into_iter().map(|e| e.sets).collect()
    }

    fn question(&self) -> QuestionTexts {
        let text = self.mesocycles.question_text(&self.log).unwrap();
        [text.title, text.detail, text.cancel, text.confirm]
    }
}

type QuestionTexts = [String; 4];

const MICROCYCLE_1: Option<Period> = Some(Period::Microcycle(1));
const MICROCYCLE_2: Option<Period> = Some(Period::Microcycle(2));
const MICROCYCLE_3: Option<Period> = Some(Period::Microcycle(3));
const DELOAD: Option<Period> = Some(Period::Deload);

// Starting

#[test]
fn starting_copies_the_mesocycle_with_the_names_of_its_exercises() {
    let mut test = Test::new();
    // Without a name, a workout is called by its place.
    let planned = mesocycle("Strength", 6, true, &[("", 2), ("B", 1)]);
    let before = now();
    test.start_mesocycle(&planned);
    let started = test.active().clone();
    assert_ne!(started.id, planned.id);
    assert_eq!(started.mesocycle_id, planned.id);
    assert_eq!(started.name, "Strength");
    assert!((before..=now()).contains(&started.started_at));
    assert_eq!(started.ended_at, None);
    assert_eq!((started.microcycles, started.deload), (6, true));
    let StartedDay::Workout(workout) = &started.days[0] else {
        panic!("the first day is a workout");
    };
    assert_eq!(workout.name, "Workout 1");
    assert_eq!(workout.exercises[0].name.as_deref(), Some("Dip"));
    assert_eq!(workout.exercises[0].sets, entered());
    assert_eq!(started.days[2], StartedDay::Rest(planned.days[2].id()));
    assert_eq!(test.current(), MICROCYCLE_1);

    test.reopen();
    assert_eq!(*test.active(), started);
}

#[test]
fn everything_in_the_copy_keeps_its_id() {
    let mut test = Test::new();
    let planned = mesocycle("Strength", 2, true, &[("A", 2), ("B", 1)]);
    let name = |id: Uuid| Some(format!("Exercise {id}"));
    test.mesocycles.start(&planned, name, &mut test.log);
    let copied = planned.days.iter().map(|day| match day {
        Day::Workout(workout) => StartedDay::Workout(PlannedWorkout {
            id: workout.id,
            name: workout.name.clone(),
            exercises: workout
                .exercises
                .iter()
                .map(|exercise| PlannedExercise {
                    id: exercise.id,
                    exercise_id: exercise.exercise_id,
                    name: Some(format!("Exercise {}", exercise.exercise_id)),
                    sets: entered(),
                })
                .collect(),
        }),
        Day::Rest(id) => StartedDay::Rest(*id),
    });
    assert_eq!(test.active().days, copied.collect::<Vec<_>>());
}

#[test]
fn a_mesocycle_starts_when_the_question_is_confirmed() {
    let mut test = Test::start(2, false);
    test.start_mesocycle(&mesocycle("Other", 3, false, &[("D", 1)]));
    let Some(Question::Start(asked)) = &mut test.mesocycles.question else {
        panic!("it should ask first");
    };
    // As if the question was open for long.
    asked.started_at = 0;
    let before = now();
    test.confirm();
    assert!((before..=now()).contains(&test.active().started_at));
}

#[test]
fn mesocycles_that_ended_before_stay_as_they_are() {
    let mut test = Test::start(1, false);
    test.do_microcycle();
    test.start_mesocycle(&mesocycle("Second", 1, false, &[("D", 1)]));
    for mesocycle in test.storage.saved.borrow_mut().iter_mut() {
        mesocycle.ended_at = Some(1_700_000_000);
    }
    test.reopen();
    let ended = test.storage.saved.borrow().clone();
    test.start_mesocycle(&mesocycle("Third", 1, false, &[("E", 1)]));
    let saved = test.storage.saved.borrow();
    let names: Vec<_> = saved.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["Strength", "Second", "Third"]);
    assert_eq!(saved[..2], ended);
    assert_eq!(saved[2].ended_at, None);
}

#[test]
fn a_workout_stays_open_when_another_mesocycle_is_started() {
    let mut test = Test::new();
    let planned = mesocycle("Strength", 2, false, &[("A", 1)]);
    test.start_mesocycle(&planned);
    test.open("A");
    let open = test.log.open().cloned();
    test.start_mesocycle(&planned);
    test.confirm();
    assert_eq!(test.log.open().cloned(), open);
    // The same workout is next, but that one isn't open.
    assert_eq!(test.next(), Some("A"));
    assert!(test.mesocycles.shows_open_workout_apart(&test.log));
    assert!(!test.mesocycles.open_workout_repeats(&test.log));
    test.log_set(0, 0, "8", "", 2);
    test.finish();
    assert_eq!((test.current(), test.next()), (MICROCYCLE_1, Some("A")));
}

#[test]
fn starting_another_ends_the_active_one() {
    let mut test = Test::start(2, false);
    let first = test.active().id;
    test.do_workout("A");
    let other = mesocycle("Other", 3, false, &[("D", 1)]);
    assert!(!test.start_mesocycle(&other));
    assert_eq!(test.active().id, first);
    test.mesocycles.cancel();
    assert_eq!(test.mesocycles.question(), None);
    assert_eq!(test.active().id, first);

    test.start_mesocycle(&other);
    assert!(test.confirm());
    assert_eq!(test.active().name, "Other");
    assert_eq!(test.message(), None);
    let saved = test.storage.saved.borrow();
    assert_eq!(saved.len(), 2);
    assert_eq!(saved[0].id, first);
    assert_eq!(saved[0].ended_at, Some(saved[1].started_at));
    assert_eq!(test.log.finished().len(), 1);
}

#[test]
fn the_same_one_can_be_started_again_from_the_beginning() {
    let mut test = Test::start(2, false);
    let planned = mesocycle("Strength", 2, false, &[("A", 1)]);
    test.start_mesocycle(&planned);
    test.confirm();
    let first = test.active().id;
    test.open("A");
    test.log_set(0, 0, "10", "50", 1);
    test.finish();
    test.start_mesocycle(&planned);
    test.confirm();
    assert_ne!(test.active().id, first);
    let saved = test.storage.saved.borrow().clone();
    assert_eq!(saved.len(), 3);
    assert_eq!(saved[1].id, first);
    assert!(saved[1].ended_at.is_some());
    // What was logged in the first one has the same workout id.
    assert_eq!((test.current(), test.next()), (MICROCYCLE_1, Some("A")));
}

#[test]
fn starting_only_asks_while_there_are_workouts_to_do() {
    let mut test = Test::start(1, false);
    let other = mesocycle("Other", 3, false, &[("D", 1)]);
    test.do_microcycle();
    assert_eq!(test.current(), None);
    assert!(test.start_mesocycle(&other));
    assert_eq!(test.mesocycles.question(), None);
    assert_eq!(test.active().name, "Other");
    assert!(test.storage.saved.borrow()[0].ended_at.is_some());
}

#[test]
fn starting_that_cannot_be_stored_changes_nothing() {
    let mut test = Test::start(2, false);
    test.do_workout("A");
    let before = test.view();
    let other = mesocycle("Other", 3, false, &[("D", 1)]);
    test.storage.fails.set(true);
    test.start_mesocycle(&other);
    assert!(!test.confirm());
    assert_eq!(test.mesocycles.question(), None);
    assert_eq!(test.mesocycles.failure(), Some(Failure::Start));
    assert_eq!(test.view(), before);
    assert_eq!(test.message(), Some(("Finished A", None)));

    test.storage.fails.set(false);
    test.start_mesocycle(&other);
    assert!(test.confirm());
    assert_eq!(test.mesocycles.failure(), None);
}

#[test]
fn asks_before_starting_another_one() {
    let mut test = Test::start(8, true);
    let other = mesocycle("Other", 3, false, &[("D", 1)]);
    let same = Mesocycle {
        id: test.active().mesocycle_id,
        ..mesocycle("Strength", 8, true, &[("A", 1)])
    };
    test.start_mesocycle(&same);
    let expected = [
        "Restart Strength?",
        "You start again with the first microcycle. What you logged is kept.",
        "Don’t restart",
        "Restart",
    ];
    assert_eq!(test.question(), expected);

    test.do_microcycle();
    test.do_microcycle();
    test.start_mesocycle(&other);
    let expected = [
        "End Strength?",
        "It’s at microcycle 3 of 8 and can’t be continued once you start Other. What you logged \
         is kept.",
        "Continue Strength",
        "Start Other",
    ];
    assert_eq!(test.question(), expected);
    test.start_mesocycle(&same);
    let expected = [
        "Restart Strength?",
        "You go back to microcycle 1 with the targets you planned, and can’t return to microcycle \
         3. What you logged is kept.",
        "Stay in microcycle 3",
        "Restart",
    ];
    assert_eq!(test.question(), expected);

    for _ in 3..=8 {
        test.do_microcycle();
    }
    test.start_mesocycle(&other);
    let expected = "It’s in the deload and can’t be continued once you start Other. What you \
                    logged is kept.";
    assert_eq!(test.question()[1], expected);
    test.start_mesocycle(&same);
    let expected = [
        "Restart Strength?",
        "You go back to microcycle 1 with the targets you planned, and can’t return to the \
         deload. What you logged is kept.",
        "Stay in the deload",
        "Restart",
    ];
    assert_eq!(test.question(), expected);
}

// The next workout

#[test]
fn the_next_workout_is_the_first_one_to_do() {
    let mut test = Test::start(2, false);
    assert_eq!(test.next(), Some("A"));
    test.do_workout("C");
    assert_eq!(test.next(), Some("A"));
    test.do_workout("A");
    assert_eq!(test.next(), Some("B"));
    // A done one can't be done again in the same microcycle.
    test.open("A");
    assert_eq!(test.log.open(), None);
    test.do_workout("B");
    assert_eq!((test.current(), test.next()), (MICROCYCLE_2, Some("A")));
    test.reopen();
    assert_eq!((test.current(), test.next()), (MICROCYCLE_2, Some("A")));
}

#[test]
fn a_discarded_workout_is_still_to_do() {
    let mut test = Test::start(2, false);
    test.open("A");
    test.log_set(0, 0, "8", "", 2);
    test.log.discard();
    test.log.confirm();
    test.mesocycles.workout_finished(&mut test.log);
    assert_eq!((test.next(), test.message()), (Some("A"), None));
}

#[test]
fn single_workouts_never_affect_the_mesocycle() {
    let mut test = Test::start(1, false);
    let mut single = plan(vec![entered()]);
    // Even one with the same id.
    single.id = test.workout("A").id;
    let before = test.view();
    test.log.start(&single, |_| None);
    assert!(test.mesocycles.shows_open_workout_apart(&test.log));
    assert!(!test.mesocycles.open_workout_repeats(&test.log));
    // Only one workout can be open.
    test.open("B");
    assert_eq!(test.open_name(), Some("Push day"));
    test.log_set(0, 0, "8", "", 2);
    test.finish();
    assert_eq!(test.view(), before);
    assert_eq!(test.message(), Some(("Finished Push day", None)));
}

#[test]
fn a_workout_belongs_to_the_microcycle_it_was_started_in() {
    let mut test = Test::start(3, false);
    test.skip();
    test.open("A");
    test.skip();
    test.skip();
    assert_eq!((test.current(), test.next()), (MICROCYCLE_2, Some("A")));
    // It isn't the A that is next.
    assert!(test.mesocycles.shows_open_workout_apart(&test.log));
    test.reopen();
    test.log_set(0, 0, "8", "", 2);
    test.finish();
    assert_eq!((test.current(), test.next()), (MICROCYCLE_2, Some("A")));
    // Nothing was completed by it.
    assert_eq!(test.message(), Some(("Finished A", None)));
    let a = test.workout("A").id;
    let state = |period| test.progress().state(period, a);
    assert_eq!(state(Period::Microcycle(1)), WorkoutState::Done);
    assert_eq!(state(Period::Microcycle(2)), WorkoutState::ToDo);
}

#[test]
fn finishing_tells_what_it_completed() {
    let mut test = Test::start(1, true);
    test.do_workout("A");
    assert_eq!(test.message(), Some(("Finished A", None)));
    test.do_workout("B");
    test.do_workout("C");
    let completed = |what| Some(("Finished C", Some(what)));
    assert_eq!(test.message(), completed("Microcycle 1 is complete"));
    // Not anymore once another is started.
    test.open("A");
    assert_eq!(test.message(), None);
    test.log.discard();

    test.add_microcycle();
    assert_eq!(test.current(), DELOAD);
    test.do_microcycle();
    assert_eq!(test.message(), completed("The deload is complete"));
    test.do_microcycle();
    // The card says that the mesocycle is complete.
    assert_eq!(test.current(), None);
    assert_eq!(test.message(), completed_nothing());
}

fn completed_nothing() -> Option<(&'static str, Option<&'static str>)> {
    Some(("Finished C", None))
}

#[test]
fn starting_a_workout_that_cannot_be_stored_shows_that() {
    let mut test = Test::start(2, false);
    test.do_workout("B");
    let a = test.workout("A").id;
    test.workouts.fails.set(true);
    test.open("A");
    assert_eq!(test.log.open(), None);
    assert_eq!(test.log.failure(), Some(WorkoutFailure::Start(a)));
    assert_eq!(test.message(), Some(("Finished B", None)));
    test.workouts.fails.set(false);
    test.open("A");
    assert_eq!(test.log.failure(), None);
}

// Targets

#[test]
fn the_first_microcycle_has_the_entered_targets_and_then_what_was_logged() {
    let mut test = Test::start(3, false);
    assert_eq!(test.targets("A"), [entered(), entered()]);
    test.open("A");
    let exercise = test.exercise(0);
    test.log.add_set(exercise);
    test.log.add_set(exercise);
    test.log_set(0, 0, "11", "60", 1);
    test.log_set(0, 1, "11", "60", 1);
    test.log_set(0, 2, "10", "", 0);
    test.log_set(0, 3, "11", "60", 1);
    // Only one of the two sets.
    test.log_set(1, 1, "9", "20", 3);
    test.finish();
    let logged = [
        vec![
            target(2, 11, 60, 1),
            group(1, RepTarget::Exact(10), None, Some(0)),
            target(1, 11, 60, 1),
        ],
        vec![target(1, 9, 20, 3)],
    ];
    assert_eq!(test.targets("A"), logged);
    test.do_workout("B");
    test.do_workout("C");
    test.open("A");
    let plan: Vec<_> = test.log.open().unwrap().plan.iter().collect();
    assert_eq!([&plan[0].sets, &plan[1].sets], [&logged[0], &logged[1]]);
    // Confirming logs exactly that.
    let first = test.set(0, 0);
    assert_eq!(test.log.done(first), None);
    test.finish();
    assert_eq!(test.targets("A")[0], [target(1, 11, 60, 1)]);
}

#[test]
fn train_shows_the_targets_from_last_time() {
    let mut test = Test::start(3, false);
    test.do_workout("A");
    test.do_workout("B");
    test.open("C");
    test.log_set(0, 0, "9", "50", 1);
    test.finish();
    assert_eq!(test.current(), MICROCYCLE_2);
    test.mesocycles.toggle_card(&test.log);
    let id = test.workout("C").id;
    test.mesocycles.toggle_workout(id);
    let exercises = listed(&test, "C").exercises.unwrap();
    assert_eq!(exercises[0].sets, [target(1, 9, 50, 1)]);
}

#[test]
fn a_mesocycle_that_is_started_again_has_the_entered_targets() {
    let mut test = Test::new();
    let planned = mesocycle("Strength", 2, false, &[("A", 1)]);
    test.start_mesocycle(&planned);
    test.open("A");
    test.log_set(0, 0, "10", "50", 1);
    test.finish();
    test.start_mesocycle(&planned);
    test.confirm();
    assert_eq!(test.targets("A"), [entered()]);
}

#[test]
fn only_different_values_split_the_targets() {
    let mut test = Test::start(3, false);
    test.open("A");
    let exercise = test.exercise(0);
    for _ in 0..2 {
        test.log.add_set(exercise);
    }
    test.log_set(0, 0, "10", "60", 2);
    test.log_set(0, 1, "9", "60", 2);
    test.log_set(0, 2, "9", "55", 2);
    test.log_set(0, 3, "9", "55", 1);
    test.finish();
    let expected = [
        target(1, 10, 60, 2),
        target(1, 9, 60, 2),
        target(1, 9, 55, 2),
        target(1, 9, 55, 1),
    ];
    assert_eq!(test.targets("A")[0], expected);
}

#[test]
fn microcycles_in_which_a_workout_was_skipped_are_passed_over() {
    let mut test = Test::start(4, false);
    test.skip();
    test.do_workout("B");
    test.do_workout("C");
    // Never done, so the entered ones.
    assert_eq!(test.targets("A"), [entered(), entered()]);
    test.open("A");
    test.log_set(0, 0, "10", "60", 2);
    test.finish();
    test.do_workout("B");
    test.do_workout("C");
    test.skip();
    test.do_workout("B");
    test.do_workout("C");
    assert_eq!(test.current(), Some(Period::Microcycle(4)));
    assert_eq!(test.targets("A")[0], [target(1, 10, 60, 2)]);
}

#[test]
fn an_exercise_without_logged_sets_keeps_the_targets_it_had() {
    let mut test = Test::start(4, false);
    test.open("A");
    test.log_set(0, 0, "10", "60", 2);
    test.finish();
    // Never logged, so the entered ones.
    assert_eq!(test.targets("A")[1], entered());
    test.do_workout("B");
    test.do_workout("C");
    test.open("A");
    test.log_set(1, 0, "12", "20", 1);
    let first = test.exercise(0);
    test.log.delete_exercise(first, true);
    test.log.decline();
    test.finish();
    let expected = [vec![target(1, 10, 60, 2)], vec![target(1, 12, 20, 1)]];
    assert_eq!(test.targets("A"), expected);
}

#[test]
fn an_exercise_that_is_there_twice_has_its_own_targets() {
    let mut test = Test::new();
    let mut planned = mesocycle("Strength", 3, false, &[("A", 2)]);
    let Day::Workout(workout) = &mut planned.days[0] else {
        panic!("the first day is a workout");
    };
    workout.exercises[1].exercise_id = workout.exercises[0].exercise_id;
    test.start_mesocycle(&planned);
    test.open("A");
    test.log_set(0, 0, "10", "60", 2);
    test.log_set(1, 0, "12", "40", 1);
    test.finish();
    let expected = [vec![target(1, 10, 60, 2)], vec![target(1, 12, 40, 1)]];
    assert_eq!(test.targets("A"), expected);
    test.open("A");
    test.log_set(1, 0, "12", "40", 1);
    let first = test.exercise(0);
    test.log.delete_exercise(first, true);
    test.log.confirm();
    test.finish();
    assert_eq!(test.targets("A"), [vec![target(1, 12, 40, 1)]]);
}

#[test]
fn the_deload_uses_targets_but_never_sets_them() {
    let mut test = Test::start(1, true);
    test.open("A");
    test.log_set(0, 0, "10", "60", 2);
    test.finish();
    test.do_workout("B");
    test.do_workout("C");
    assert_eq!(test.current(), DELOAD);
    assert_eq!(test.targets("A")[0], [target(1, 10, 60, 2)]);
    test.open("A");
    assert!(!test.mesocycles.open_workout_repeats(&test.log));
    test.log_set(0, 0, "5", "30", 5);
    test.finish();
    assert_eq!(test.targets("A")[0], [target(1, 10, 60, 2)]);
    test.do_workout("B");
    test.do_workout("C");
    test.add_microcycle();
    assert_eq!(test.current(), MICROCYCLE_2);
    assert_eq!(test.targets("A")[0], [target(1, 10, 60, 2)]);
}

// Deleting an exercise

#[test]
fn an_exercise_deleted_for_the_rest_is_gone_once_the_workout_is_finished() {
    let mut test = Test::start(3, true);
    let library = test.active().days.clone();
    test.open("A");
    assert!(test.mesocycles.open_workout_repeats(&test.log));
    test.log_set(0, 0, "10", "60", 2);
    let second = test.exercise(1);
    let delete = |test: &mut Test| {
        test.log.delete_exercise(second, true);
        test.log.confirm();
        assert_eq!(test.log.open().unwrap().exercises.len(), 1);
        assert_eq!(test.targets("A").len(), 2);
    };
    delete(&mut test);
    test.log.undo_delete();
    test.finish();
    assert_eq!(test.targets("A").len(), 2);

    test.do_workout("B");
    test.do_workout("C");
    test.open("A");
    delete(&mut test);
    test.log.discard();
    assert_eq!(test.log.open(), None);
    assert_eq!(test.targets("A").len(), 2);

    test.open("A");
    delete(&mut test);
    // Still known after the app was closed.
    test.reopen();
    test.log_set(0, 0, "10", "60", 2);
    test.finish();
    assert_eq!(test.targets("A").len(), 1);
    test.do_workout("B");
    test.do_workout("C");
    test.do_microcycle();
    assert_eq!(test.current(), DELOAD);
    assert_eq!(test.targets("A").len(), 1);
    assert_eq!(test.active().days, library);
}

#[test]
fn train_does_not_show_exercises_deleted_for_the_rest() {
    let mut test = Test::start(3, false);
    test.open("A");
    test.log_set(0, 0, "10", "60", 2);
    let second = test.exercise(1);
    test.log.delete_exercise(second, true);
    test.log.confirm();
    test.finish();
    test.do_workout("B");
    test.do_workout("C");
    assert_eq!(days(&test), [("Next A".into(), Some("Dip".into()))]);
}

// Skipping

#[test]
fn only_the_next_workout_is_skipped() {
    let mut test = Test::start(2, false);
    test.do_workout("B");
    assert!(test.mesocycles.skip(&mut test.log));
    assert_eq!(test.next(), Some("C"));
    // Nothing is stored about B, which is done, or about microcycle 2.
    let a = test.workout("A").id;
    let skipped = SkippedWorkout {
        period: Period::Microcycle(1),
        workout_id: a,
    };
    assert_eq!(test.active().skipped, [skipped]);
    test.reopen();
    assert_eq!(test.next(), Some("C"));

    // It stays skipped until it is finished.
    let state = |test: &Test| test.progress().state(Period::Microcycle(1), a);
    test.open("A");
    assert_eq!(state(&test), WorkoutState::Skipped);
    test.log.discard();
    assert_eq!(state(&test), WorkoutState::Skipped);
    test.do_workout("A");
    assert_eq!(state(&test), WorkoutState::Done);
    assert_eq!(test.next(), Some("C"));
}

#[test]
fn a_workout_that_has_begun_is_not_skipped() {
    let mut test = Test::start(2, false);
    test.open("A");
    assert!(!test.skip());
    assert_eq!(test.next(), Some("A"));
    test.log.discard();
    assert!(test.skip());

    // Another one being open doesn't matter.
    test.open("C");
    assert!(test.skip());
    assert_eq!(test.next(), Some("C"));
    assert!(!test.skip());
}

#[test]
fn skipping_only_asks_for_the_last_workout_to_do() {
    let mut test = Test::start(2, true);
    let [title, detail, cancel, confirm] = ask_to_skip_the_last(&mut test);
    assert_eq!(title, "Skip C?");
    let expected = "Microcycle 2 begins, and you can’t go back to microcycle 1.";
    assert_eq!(detail, expected);
    assert_eq!(
        (cancel, confirm),
        ("Don’t skip".into(), "Skip workout".into())
    );
    test.mesocycles.cancel();
    assert_eq!((test.current(), test.next()), (MICROCYCLE_1, Some("C")));
    test.mesocycles.skip(&mut test.log);
    assert!(test.confirm());
    assert_eq!((test.current(), test.next()), (MICROCYCLE_2, Some("A")));

    let expected = "The deload begins, and you can’t go back to microcycle 2.";
    assert_eq!(ask_to_skip_the_last(&mut test)[1], expected);
    test.confirm();
    let expected = "The mesocycle is then complete, and you can’t go back to the deload.";
    assert_eq!(ask_to_skip_the_last(&mut test)[1], expected);
    test.mesocycles.cancel();
    test.add_microcycle();
    let expected = "Microcycle 3 begins, and you can’t go back to the deload.";
    assert_eq!(ask_to_skip_the_last(&mut test)[1], expected);
    test.confirm();
    let expected = "The mesocycle is then complete, and you can’t go back to microcycle 3.";
    assert_eq!(ask_to_skip_the_last(&mut test)[1], expected);
    assert!(test.confirm());
    assert_eq!(test.current(), None);
    assert!(!test.skip());
}

fn ask_to_skip_the_last(test: &mut Test) -> QuestionTexts {
    while test.next() != Some("C") {
        assert!(test.mesocycles.skip(&mut test.log));
    }
    assert!(!test.mesocycles.skip(&mut test.log));
    test.question()
}

#[test]
fn skipping_that_cannot_be_stored_changes_nothing() {
    let mut test = Test::start(2, false);
    test.storage.fails.set(true);
    for _ in 0..2 {
        assert!(!test.mesocycles.skip(&mut test.log));
        assert_eq!(test.next(), Some("A"));
        assert_eq!(test.mesocycles.failure(), Some(Failure::Skip));
    }
    test.mesocycles.forget_failure();
    assert_eq!(test.mesocycles.failure(), None);
}

#[test]
fn only_one_failure_shows() {
    let mut test = Test::start(2, false);
    test.workouts.fails.set(true);
    test.storage.fails.set(true);
    test.open("A");
    test.mesocycles.skip(&mut test.log);
    assert_eq!(test.log.failure(), None);
    assert_eq!(test.mesocycles.failure(), Some(Failure::Skip));
    test.open("A");
    assert!(test.log.failure().is_some());
    assert_eq!(test.mesocycles.failure(), None);
}

#[test]
fn skipped_workouts_show_as_that() {
    let mut test = Test::start(2, false);
    test.mesocycles.toggle_card(&test.log);
    test.skip();
    let card = test.card();
    assert_eq!(card.count, "0 done · 1 skipped");
    assert_eq!(card.count_aloud, "0 of 3 workouts done, 1 skipped");
    assert_eq!(card.bar, [Piece::Skipped, Piece::Next, Piece::ToDo]);
    // Also when it is unfolded.
    for is_unfolded in [false, true] {
        let skipped = listed(&test, "A");
        assert_eq!(skipped.detail.as_deref(), Some("Skipped"));
        assert_eq!(skipped.exercises.is_some(), is_unfolded);
        assert!(!skipped.is_done && skipped.can_start);
        test.mesocycles.toggle_workout(skipped.id);
    }

    test.do_workout("B");
    assert_eq!(test.card().count, "1 done · 1 skipped");
    test.do_workout("C");
    while test.current().is_some() {
        test.skip();
    }
    let page = test.mesocycles.page_view(&test.log).unwrap();
    let over = |text: &str| PeriodState::Over(text.into());
    assert_eq!(page.periods[0].state, over("2 workouts done · 1 skipped"));
    assert_eq!(page.periods[1].state, over("3 workouts skipped"));
    // Skipping doesn't show in the bar of a complete mesocycle.
    let Card::Complete { bar, .. } = test.view().card else {
        panic!("the mesocycle isn't complete");
    };
    assert_eq!(bar, [Piece::Done; 2]);
}

// Going on

#[test]
fn a_mesocycle_goes_on_to_the_deload_and_is_then_complete() {
    let mut test = Test::start(2, true);
    let mut order = Vec::new();
    while let Some(period) = test.current() {
        order.push(period);
        test.do_microcycle();
    }
    let expected = [MICROCYCLE_1, MICROCYCLE_2, DELOAD].map(Option::unwrap);
    assert_eq!(order, expected);
    // It stays active.
    test.reopen();
    assert_eq!(test.active().ended_at, None);

    let mut test = Test::start(1, false);
    test.do_microcycle();
    assert_eq!(test.current(), None);
}

#[test]
fn a_microcycle_added_before_the_deload_comes_before_it() {
    let mut test = Test::start(1, true);
    assert!(test.add_microcycle());
    test.reopen();
    test.do_microcycle();
    assert_eq!(test.current(), MICROCYCLE_2);
    test.do_microcycle();
    assert_eq!(test.current(), DELOAD);
}

#[test]
fn microcycles_added_in_the_deload_come_after_it_without_another_one() {
    let mut test = Test::start(1, true);
    test.do_microcycle();
    test.do_workout("A");
    test.add_microcycle();
    let page = test.mesocycles.page_view(&test.log).unwrap();
    let names: Vec<_> = page.periods.into_iter().map(|period| period.name).collect();
    assert_eq!(names, ["Microcycle 1", "Deload", "Microcycle 2"]);
    assert_eq!(page.length, "2 microcycles and a deload");
    // The deload goes on.
    assert_eq!((test.current(), test.next()), (DELOAD, Some("B")));
    test.do_workout("B");
    test.do_workout("C");
    assert_eq!(test.current(), MICROCYCLE_2);
    // Also one that is added after it.
    test.add_microcycle();
    test.do_microcycle();
    assert_eq!(test.current(), MICROCYCLE_3);
    test.do_microcycle();
    assert_eq!(test.current(), None);
    assert_eq!(test.active().deload_after, Some(1));
}

#[test]
fn several_microcycles_added_in_the_deload_all_come_after_it() {
    let mut test = Test::start(1, true);
    test.do_microcycle();
    test.add_microcycle();
    test.add_microcycle();
    let mut order = Vec::new();
    while let Some(period) = test.current() {
        order.push(period);
        test.do_microcycle();
    }
    let expected = [DELOAD, MICROCYCLE_2, MICROCYCLE_3].map(Option::unwrap);
    assert_eq!(order, expected);
}

#[test]
fn a_microcycle_added_to_a_complete_mesocycle_begins_at_once() {
    for deload in [true, false] {
        let mut test = Test::start(1, deload);
        while test.current().is_some() {
            test.do_microcycle();
        }
        test.add_microcycle();
        assert_eq!(test.current(), MICROCYCLE_2);
        let last = test.progress().periods().pop();
        assert_eq!(last, MICROCYCLE_2);
        test.do_microcycle();
        assert_eq!(test.current(), None);
    }
}

#[test]
fn a_mesocycle_has_52_microcycles_at_most() {
    let mut test = Test::start(51, true);
    assert!(
        test.mesocycles
            .page_view(&test.log)
            .unwrap()
            .can_add_microcycle
    );
    assert!(test.add_microcycle());
    assert!(
        !test
            .mesocycles
            .page_view(&test.log)
            .unwrap()
            .can_add_microcycle
    );
    assert!(!test.add_microcycle());
    assert_eq!(test.active().microcycles, 52);

    // Also not on Train when it is complete.
    let can_add = |test: &mut Test| {
        while test.current().is_some() {
            test.skip();
        }
        let Card::Complete {
            can_add_microcycle, ..
        } = test.view().card
        else {
            panic!("the mesocycle isn't complete");
        };
        can_add_microcycle
    };
    assert!(!can_add(&mut test));
    assert!(can_add(&mut Test::start(1, true)));
}

#[test]
fn adding_that_cannot_be_stored_changes_nothing() {
    let mut test = Test::start(2, true);
    let before = test.active().clone();
    test.storage.fails.set(true);
    assert!(!test.add_microcycle());
    assert_eq!(*test.active(), before);
    assert_eq!(test.mesocycles.failure(), Some(Failure::AddMicrocycle));
    test.storage.fails.set(false);
    assert!(test.add_microcycle());
    assert_eq!(test.mesocycles.failure(), None);
}

// Ending

#[test]
fn ending_keeps_what_was_logged_and_the_open_workout() {
    let mut test = Test::start(2, false);
    test.do_workout("A");
    test.open("B");
    assert!(!test.mesocycles.end(&mut test.log));
    let expected = [
        "End Strength?",
        "It can’t be continued after this. What you logged is kept.",
        "Continue mesocycle",
        "End mesocycle",
    ];
    assert_eq!(test.question(), expected);
    test.mesocycles.cancel();
    assert!(test.has_active());

    test.mesocycles.end(&mut test.log);
    let before = now();
    assert!(test.confirm());
    test.reopen();
    assert!(!test.has_active());
    let ended_at = test.storage.saved.borrow()[0].ended_at.unwrap();
    assert!((before..=now()).contains(&ended_at));
    assert_eq!(test.log.finished().len(), 1);

    assert_eq!(test.open_name(), Some("B"));
    assert!(test.mesocycles.shows_open_workout_apart(&test.log));
    assert!(!test.mesocycles.open_workout_repeats(&test.log));
    test.log_set(0, 0, "8", "", 2);
    test.finish();
    assert_eq!(test.message(), Some(("Finished B", None)));
}

#[test]
fn ending_tells_that_until_something_is_started() {
    let mut test = Test::start(1, false);
    test.do_workout("A");
    test.mesocycles.end(&mut test.log);
    test.confirm();
    // Instead of the workout.
    assert_eq!(test.message(), Some(("Ended Strength", None)));
    test.log.start(&plan(vec![entered()]), |_| None);
    assert_eq!(test.message(), None);

    // A complete one is ended without asking.
    for finish in [true, false] {
        let mut test = Test::start(1, false);
        test.do_microcycle();
        let (is_ended, message) = if finish {
            (test.mesocycles.finish(&mut test.log), "Finished Strength")
        } else {
            (test.mesocycles.end(&mut test.log), "Ended Strength")
        };
        assert!(is_ended && !test.has_active());
        assert_eq!(test.message(), Some((message, None)));
        test.start_mesocycle(&mesocycle("Other", 1, false, &[("A", 1)]));
        assert_eq!(test.message(), None);
    }
}

#[test]
fn ending_that_cannot_be_stored_changes_nothing() {
    let mut test = Test::start(1, false);
    test.do_microcycle();
    let before = test.view();
    test.storage.fails.set(true);
    assert!(!test.mesocycles.finish(&mut test.log));
    assert_eq!(test.mesocycles.failure(), Some(Failure::End));
    assert_eq!(test.view(), before);
    assert_eq!(test.message(), completed_nothing());
}

// What cannot be read

#[test]
fn missing_started_mesocycles_are_told_until_another_is_started() {
    let mut test = Test::start(2, false);
    test.open("A");
    test.storage.fails.set(true);
    test.reopen();
    assert!(test.mesocycles.load_failed());
    assert!(!test.has_active());
    // The open workout can still be finished.
    assert!(test.mesocycles.shows_open_workout_apart(&test.log));
    assert!(!test.mesocycles.open_workout_repeats(&test.log));
    test.log_set(0, 0, "8", "", 2);
    test.finish();

    let other = mesocycle("Other", 1, false, &[("A", 1)]);
    assert!(!test.start_mesocycle(&other));
    assert!(test.mesocycles.load_failed());
    test.storage.fails.set(false);
    test.start_mesocycle(&other);
    assert!(!test.mesocycles.load_failed());
}

#[test]
fn missing_workouts_count_as_to_do_except_skipped_ones() {
    let mut test = Test::start(2, false);
    test.skip();
    test.do_workout("B");
    test.workouts.fails.set(true);
    test.reopen();
    test.workouts.fails.set(false);
    assert!(test.mesocycles.is_missing_workouts(&test.log));
    let b = test.workout("B").id;
    assert_eq!(test.next(), Some("B"));
    assert_eq!(
        test.progress().state(Period::Microcycle(1), b),
        WorkoutState::ToDo
    );
    let counts = test.progress().counts(Period::Microcycle(1));
    assert_eq!((counts.done, counts.skipped, counts.total), (0, 1, 3));

    // Until another one is started. Without an active one, nothing is missing.
    test.mesocycles.end(&mut test.log);
    test.confirm();
    assert!(!test.mesocycles.is_missing_workouts(&test.log));
    test.start_mesocycle(&mesocycle("Other", 1, false, &[("A", 1)]));
    assert!(!test.mesocycles.is_missing_workouts(&test.log));
}

// What shows

#[test]
fn train_shows_where_the_mesocycle_is() {
    let mut test = Test::start(1, true);
    let shown = |test: &Test| {
        let view = test.view();
        let title = match view.card {
            Card::Period(card) => card.title.into(),
            Card::Complete { detail, .. } => detail,
        };
        (view.detail, title)
    };
    let expected = |detail: &str, title: &str| (detail.into(), title.into());
    assert_eq!(test.view().name, "Strength");
    assert_eq!(
        shown(&test),
        expected("Microcycle 1 of 1", "This microcycle")
    );
    test.do_microcycle();
    assert_eq!(shown(&test), expected("Deload · Go easy", "This deload"));
    test.do_microcycle();
    let finished = "You finished 1 microcycle and the deload.";
    assert_eq!(
        shown(&test),
        expected("1 microcycle and a deload", finished)
    );

    let mut test = Test::start(2, false);
    test.do_microcycle();
    assert_eq!(
        shown(&test),
        expected("Microcycle 2 of 2", "This microcycle")
    );
    test.do_microcycle();
    assert_eq!(
        shown(&test),
        expected("2 microcycles", "You finished 2 microcycles.")
    );
}

#[test]
fn the_bar_has_a_piece_for_each_workout_or_microcycle() {
    use Piece::*;
    let mut test = Test::start(2, true);
    assert_eq!(test.card().bar, [Next, ToDo, ToDo]);
    test.do_workout("B");
    assert_eq!(test.card().bar, [Next, Done, ToDo]);
    test.do_workout("A");
    test.do_workout("C");
    test.do_microcycle();
    test.do_microcycle();
    let Card::Complete { bar, .. } = test.view().card else {
        panic!("the mesocycle isn't complete");
    };
    assert_eq!(bar, [Done; 3]);
}

#[test]
fn the_card_counts_the_workouts() {
    let mut test = Test::start(2, false);
    let count = |test: &Test| {
        let card = test.card();
        (card.count, card.count_aloud)
    };
    let expected = |shown: &str, aloud: &str| (shown.into(), aloud.into());
    let none = expected("0 of 3 workouts", "0 of 3 workouts done");
    assert_eq!(count(&test), none);
    test.do_workout("B");
    let done = expected("1 of 3 workouts", "1 of 3 workouts done");
    assert_eq!(count(&test), done);

    let mut test = Test::new();
    test.start_mesocycle(&mesocycle("Short", 1, false, &[("A", 1)]));
    let one = expected("0 of 1 workout", "0 of 1 workout done");
    assert_eq!(count(&test), one);
}

/// The names of the days, and what is below them.
fn days(test: &Test) -> Vec<(String, Option<String>)> {
    let days = test.card().days.into_iter();
    days.map(|day| match day {
        DayView::Rest(_) => ("Rest".into(), None),
        DayView::Next(next) => (format!("Next {}", next.name), Some(next.detail)),
        DayView::Workout(workout) => (workout.name, workout.detail),
    })
    .collect()
}

fn listed(test: &Test, name: &str) -> ListedWorkout {
    let mut days = test.card().days.into_iter();
    days.find_map(|day| match day {
        DayView::Workout(workout) if workout.name == name => Some(workout),
        _ => None,
    })
    .unwrap()
}

#[test]
fn unfolding_shows_all_days_with_the_next_workout_in_its_place() {
    let mut test = Test::start(2, false);
    test.do_workout("A");
    let day = |name: &str, detail: &str| (name.into(), Some(detail.into()));
    let next = day("Next B", "Dip");
    assert_eq!(days(&test), std::slice::from_ref(&next));
    test.mesocycles.toggle_card(&test.log);
    assert!(test.card().is_unfolded);
    let rest = ("Rest".into(), None);
    let all = [day("A", "Dip, Dip"), next, day("C", "Dip"), rest];
    assert_eq!(days(&test), all);
    assert!(listed(&test, "A").is_done);
    test.mesocycles.toggle_card(&test.log);
    assert!(!test.card().is_unfolded);
}

#[test]
fn a_workout_unfolds_to_its_targets() {
    let mut test = Test::start(2, false);
    test.mesocycles.toggle_card(&test.log);
    for name in ["B", "C"] {
        assert_eq!(listed(&test, name).exercises, None);
        let id = test.workout(name).id;
        test.mesocycles.toggle_workout(id);
    }
    // Several at once.
    for name in ["B", "C"] {
        let workout = listed(&test, name);
        assert_eq!(workout.detail, None);
        assert_eq!(workout.exercises.unwrap()[0].sets, entered());
        assert!(workout.can_start);
    }

    // Without "Start workout" while one is open, and folded once it is done.
    test.open("C");
    assert!(!listed(&test, "B").can_start);
    test.log_set(0, 0, "8", "", 2);
    test.finish();
    let c = listed(&test, "C");
    assert!(c.is_done && c.exercises.is_none());
    test.mesocycles.toggle_workout(c.id);
    assert_eq!(listed(&test, "C").exercises, None);
    test.mesocycles.toggle_workout(test.workout("B").id);
    assert_eq!(listed(&test, "B").exercises, None);
}

#[test]
fn the_card_is_folded_when_a_microcycle_or_mesocycle_begins() {
    let mut test = Test::start(2, false);
    test.mesocycles.toggle_card(&test.log);
    test.do_workout("A");
    assert!(test.card().is_unfolded);
    test.do_workout("B");
    test.do_workout("C");
    assert!(!test.card().is_unfolded);
    test.mesocycles.toggle_card(&test.log);
    assert!(test.card().is_unfolded);
    test.reopen();
    assert!(!test.card().is_unfolded);

    test.mesocycles.toggle_card(&test.log);
    test.start_mesocycle(&mesocycle("Other", 2, false, &[("A", 1)]));
    test.confirm();
    assert!(!test.card().is_unfolded);

    // Also in the same microcycle as before.
    test.mesocycles.toggle_card(&test.log);
    test.start_mesocycle(&mesocycle("Third", 2, false, &[("A", 1)]));
    test.confirm();
    assert!(!test.card().is_unfolded);
}

#[test]
fn the_open_workout_shows_in_the_card_only_if_it_is_next() {
    let next = |test: &Test| {
        let mut days = test.card().days.into_iter();
        let next = days.find_map(|day| match day {
            DayView::Next(next) => Some(next),
            _ => None,
        });
        next.unwrap()
    };
    let mut test = Test::start(2, false);
    assert!(next(&test).can_start && !next(&test).is_open);
    test.open("A");
    test.log_set(0, 0, "8", "", 2);
    assert!(next(&test).is_open);
    assert_eq!(next(&test).detail, "1 of 4 sets done");
    assert!(!test.mesocycles.shows_open_workout_apart(&test.log));
    test.finish();
    assert!(!test.mesocycles.shows_open_workout_apart(&test.log));

    test.open("C");
    let shown = next(&test);
    assert_eq!((shown.name.as_str(), shown.detail.as_str()), ("B", "Dip"));
    assert!(!shown.is_open && !shown.can_start);
    assert!(test.mesocycles.shows_open_workout_apart(&test.log));
}

#[test]
fn the_page_shows_what_was_done_in_each_microcycle() {
    let mut test = Test::start(3, true);
    test.do_microcycle();
    test.do_workout("A");
    let page = test.mesocycles.page_view(&test.log).unwrap();
    assert_eq!(page.name, "Strength");
    assert_eq!(page.length, "3 microcycles and a deload");
    let periods: Vec<_> = page
        .periods
        .into_iter()
        .map(|p| (p.name, p.state))
        .collect();
    let over = |text: &str| PeriodState::Over(text.into());
    let expected = [
        ("Microcycle 1", over("3 workouts done")),
        (
            "Microcycle 2",
            PeriodState::Current("1 of 3 workouts".into()),
        ),
        ("Microcycle 3", PeriodState::Later),
        ("Deload", PeriodState::Later),
    ];
    assert_eq!(periods, expected.map(|(name, state)| (name.into(), state)));

    let mut test = Test::new();
    test.start_mesocycle(&mesocycle("Short", 2, false, &[("A", 1)]));
    test.do_workout("A");
    let page = test.mesocycles.page_view(&test.log).unwrap();
    assert_eq!(page.periods[0].state, over("1 workout done"));
    assert_eq!(
        page.periods[1].state,
        PeriodState::Current("0 of 1 workout".into())
    );
}
