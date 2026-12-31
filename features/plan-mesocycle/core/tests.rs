use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use uuid::Uuid;

use super::*;
use crate::{
    create_exercises::core::{ExerciseStorage, Exercises},
    shared::{
        data_model::{Day, EquipmentType, Exercise, MuscleGroup, RepTarget, SetGroup},
        list::Direction,
    },
};

#[derive(Clone, Default)]
struct FakeStorage {
    library: Rc<RefCell<Vec<Mesocycle>>>,
    library_fails: Rc<Cell<bool>>,
    unfinished: Rc<RefCell<Option<Unfinished>>>,
    unfinished_fails: Rc<Cell<bool>>,
    /// How often the unfinished mesocycle was stored.
    kept: Rc<Cell<usize>>,
}

fn check(fails: &Cell<bool>) -> io::Result<()> {
    if fails.get() {
        return Err(io::Error::other("storage failed"));
    }
    Ok(())
}

impl MesocycleStorage for FakeStorage {
    fn load_library(&self) -> io::Result<Vec<Mesocycle>> {
        check(&self.library_fails)?;
        Ok(self.library.borrow().clone())
    }

    fn save_library(&self, mesocycles: &[Mesocycle]) -> io::Result<()> {
        check(&self.library_fails)?;
        *self.library.borrow_mut() = mesocycles.to_vec();
        Ok(())
    }

    fn load_unfinished(&self) -> io::Result<Option<Unfinished>> {
        check(&self.unfinished_fails)?;
        Ok(self.unfinished.borrow().clone())
    }

    fn save_unfinished(&self, unfinished: Option<&Unfinished>) -> io::Result<()> {
        check(&self.unfinished_fails)?;
        *self.unfinished.borrow_mut() = unfinished.cloned();
        self.kept.set(self.kept.get() + 1);
        Ok(())
    }
}

/// What can be chosen in these tests.
struct FakeExercises(Vec<Exercise>);

impl ExerciseStorage for FakeExercises {
    fn load(&self) -> io::Result<Vec<Exercise>> {
        Ok(self.0.clone())
    }

    fn save(&self, _: &[Exercise]) -> io::Result<()> {
        Ok(())
    }
}

fn exercises() -> Exercises {
    let exercise = |(index, name): (usize, &str)| Exercise {
        id: Uuid::from_u128(index as u128),
        name: name.into(),
        primary_muscle_group: MuscleGroup::Chest,
        equipment_type: EquipmentType::Barbell,
    };
    let names = ["Bench press", "Squat", "Seated row"];
    Exercises::load(FakeExercises(
        names.into_iter().enumerate().map(exercise).collect(),
    ))
}

fn no_exercises() -> Exercises {
    Exercises::load(FakeExercises(Vec::new()))
}

/// Those with the `names`.
fn pick(names: &[&str]) -> Vec<Exercise> {
    let exercises = exercises();
    let find = |name| exercises.all().iter().find(|e| e.name == name).cloned();
    names.iter().map(|&name| find(name).unwrap()).collect()
}

fn sets(count: u8) -> Vec<SetGroup> {
    vec![SetGroup {
        count,
        reps: RepTarget::Exact(10),
        weight_grams: None,
        rir: Some(2),
    }]
}

fn workout_id(draft: &Draft, number: usize) -> Uuid {
    let mut workouts = draft.days().iter().filter_map(Day::workout);
    workouts.nth(number - 1).unwrap().id
}

fn exercise_ids(draft: &Draft, workout: Uuid) -> Vec<Uuid> {
    let exercises = &draft.workout(workout).unwrap().exercises;
    exercises.iter().map(|exercise| exercise.id).collect()
}

/// Adds a workout with these exercises, which have 3 sets each.
fn add_filled_workout(draft: &mut Draft, names: &[&str]) -> Uuid {
    draft.add_workout();
    let id = draft.days().last().unwrap().id();
    draft.add_exercises(id, pick(names));
    for exercise in exercise_ids(draft, id) {
        draft.set_sets(id, exercise, sets(3));
    }
    id
}

/// Fills in everything needed to save.
fn fill_in(draft: &mut Draft, name: &str) {
    draft.set_name(name.into());
    draft.set_microcycles("6");
    add_filled_workout(draft, &["Bench press", "Squat"]);
}

fn filled_draft() -> Draft {
    let mut draft = Draft::new(None);
    fill_in(&mut draft, "Strength block");
    draft
}

fn save(planner: &mut Planner, name: &str) -> Uuid {
    planner.change(|draft| fill_in(draft, name));
    let id = planner.draft().id();
    assert!(planner.save(&exercises()));
    id
}

fn library(planner: &Planner) -> Vec<&str> {
    let rows = planner.rows().into_iter().filter(|row| !row.removed);
    rows.map(|row| row.item.name.as_str()).collect()
}

fn shown_days(draft: &Draft) -> Vec<String> {
    let rows = draft.day_rows().into_iter();
    rows.map(|row| {
        if row.removed {
            format!("Removed {}", row.name)
        } else {
            row.name
        }
    })
    .collect()
}

// Filling in

#[test]
fn a_new_mesocycle_is_empty_with_a_deload() {
    let draft = Draft::new(None);
    assert_eq!((draft.name(), draft.microcycles()), ("", ""));
    assert!(draft.deload());
    assert!(draft.days().is_empty());
    assert_eq!(draft.unfinished(), None);
}

#[test]
fn everything_filled_in_or_changed_makes_it_unfinished_until_it_is_cleared() {
    type Change = fn(&mut Draft);
    let changes: [(Change, Change); 5] = [
        (
            |draft| draft.set_name("S".into()),
            |draft| draft.set_name(String::new()),
        ),
        (
            |draft| draft.set_microcycles("6"),
            |draft| draft.set_microcycles(""),
        ),
        (
            |draft| draft.set_deload(false),
            |draft| draft.set_deload(true),
        ),
        (
            |draft| draft.add_workout(),
            |draft| draft.remove_day(draft.days()[0].id()),
        ),
        (
            |draft| draft.add_rest_day(),
            |draft| draft.remove_day(draft.days()[0].id()),
        ),
    ];
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    for (change, clear) in changes {
        planner.change(change);
        assert!(planner.draft().unfinished().is_some());
        let stored = storage.unfinished.borrow().clone();
        assert_eq!(stored.as_ref(), planner.draft().unfinished());
        planner.change(clear);
        assert_eq!(planner.draft().unfinished(), None);
        assert_eq!(*storage.unfinished.borrow(), None);
    }
}

#[test]
fn what_is_filled_in_is_there_after_the_app_closed() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    planner.change(|draft| {
        fill_in(draft, " Strength ");
        draft.set_deload(false);
        draft.add_rest_day();
    });
    let loaded = Planner::load(storage);
    assert_eq!(loaded.draft().unfinished(), planner.draft().unfinished());
    assert_eq!(loaded.draft().name(), " Strength ");
    assert_eq!(loaded.draft().days().len(), 2);
}

#[test]
fn typing_is_stored_when_told_to_and_only_once() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    planner.type_in(|draft| draft.set_name("St".into()));
    planner.type_in(|draft| draft.set_name("Str".into()));
    assert_eq!(storage.kept.get(), 0);
    planner.keep();
    planner.keep();
    planner.change(|draft| draft.set_name("Str".into()));
    assert_eq!(storage.kept.get(), 1);
    assert_eq!(Planner::load(storage).draft().name(), "Str");
}

#[test]
fn a_draft_that_cannot_be_stored_can_go_on() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    storage.unfinished_fails.set(true);
    planner.change(|draft| draft.set_name("Strength".into()));
    assert!(planner.keep_failed());
    planner.change(|draft| draft.add_rest_day());
    assert!(planner.keep_failed());
    assert_eq!(planner.draft().name(), "Strength");

    storage.unfinished_fails.set(false);
    planner.change(|draft| draft.add_workout());
    assert!(!planner.keep_failed());
    let stored = storage.unfinished.borrow().clone();
    assert_eq!(stored.as_ref(), planner.draft().unfinished());
}

#[test]
fn starts_without_what_cannot_be_read() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    save(&mut planner, "Strength block");
    planner.change(|draft| draft.set_name("Next".into()));
    let failed = |storage: &FakeStorage| {
        let planner = Planner::load(storage.clone());
        (
            planner.library_load_failed(),
            planner.unfinished_load_failed(),
            library(&planner).len(),
            planner.draft().name().to_string(),
        )
    };
    assert_eq!(failed(&storage), (false, false, 1, "Next".into()));
    storage.library_fails.set(true);
    assert_eq!(failed(&storage), (true, false, 0, "Next".into()));
    storage.library_fails.set(false);
    storage.unfinished_fails.set(true);
    assert_eq!(failed(&storage), (false, true, 1, String::new()));
}

#[test]
fn there_are_no_mesocycles_until_something_is_filled_in() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    assert!(planner.is_empty());
    planner.change(|draft| draft.set_name("Next".into()));
    assert!(!planner.is_empty());
    planner.discard();
    assert!(planner.is_empty());
    save(&mut planner, "Strength block");
    assert!(!planner.is_empty());

    // Not next to a message that something couldn't be loaded.
    for fails in [&storage.library_fails, &storage.unfinished_fails] {
        *storage.library.borrow_mut() = Vec::new();
        assert!(Planner::load(storage.clone()).is_empty());
        fails.set(true);
        assert!(!Planner::load(storage.clone()).is_empty());
        fails.set(false);
    }
}

#[test]
fn the_number_of_microcycles_takes_two_digits() {
    let mut draft = Draft::new(None);
    draft.set_microcycles("12");
    for text in ["123", "a", "-1", "1.", " "] {
        draft.set_microcycles(text);
        assert_eq!(draft.microcycles(), "12", "{text:?}");
    }
}

#[test]
fn a_wrong_number_is_marked_after_leaving_the_field_until_it_is_fixed() {
    for (text, is_wrong) in [("0", true), ("1", false), ("52", false), ("53", true)] {
        let mut draft = Draft::new(None);
        draft.set_microcycles(text);
        assert!(!draft.is_marked(Problem::WrongMicrocycles));
        draft.leave_microcycles();
        assert_eq!(draft.is_marked(Problem::WrongMicrocycles), is_wrong);
        // Also after the app closed.
        let again = Draft::new(draft.unfinished().cloned());
        assert_eq!(again.is_marked(Problem::WrongMicrocycles), is_wrong);

        draft.set_microcycles("6");
        assert!(!draft.is_marked(Problem::WrongMicrocycles));
    }
}

#[test]
fn a_wrong_number_is_marked_when_continuing() {
    let mut planner = Planner::load(FakeStorage::default());
    planner.type_in(|draft| draft.set_microcycles("60"));
    planner.open();
    assert!(planner.draft().is_marked(Problem::WrongMicrocycles));
    planner.type_in(|draft| draft.set_microcycles(""));
    planner.open();
    assert!(planner.draft().marked().is_empty());
}

#[test]
fn an_empty_number_is_not_marked_after_leaving_the_field() {
    let mut draft = Draft::new(None);
    draft.leave_microcycles();
    assert!(draft.marked().is_empty());
    draft.set_microcycles("0");
    draft.leave_microcycles();
    draft.set_microcycles("");
    draft.leave_microcycles();
    assert!(draft.marked().is_empty());
}

#[test]
fn a_microcycle_has_31_days_at_most() {
    let mut draft = Draft::new(None);
    draft.add_workout();
    for _ in 0..29 {
        draft.add_rest_day();
    }
    assert!(draft.can_add_day());
    draft.add_workout();
    assert_eq!(draft.days().len(), 31);
    assert!(!draft.can_add_day());

    draft.add_workout();
    draft.add_rest_day();
    draft.duplicate(workout_id(&draft, 1));
    assert_eq!(draft.days().len(), 31);
    assert!(draft.day_rows().iter().all(|row| !row.removed));
}

#[test]
fn workouts_without_a_name_are_numbered_by_their_place() {
    let mut draft = Draft::new(None);
    draft.add_workout();
    draft.add_rest_day();
    draft.add_workout();
    draft.add_workout();
    draft.set_workout_name(workout_id(&draft, 2), " Legs ".into());
    let names = ["Workout 1", "Rest day", "Legs", "Workout 3"];
    assert_eq!(shown_days(&draft), names);
    assert_eq!(draft.workout_number(workout_id(&draft, 3)), Some(3));
    assert_eq!(workout_count(draft.days()), 3);

    // The same as once it is saved.
    assert_eq!(day_names(draft.days()), names);

    draft.set_workout_name(workout_id(&draft, 2), "  ".into());
    assert_eq!(shown_days(&draft)[2], "Workout 2");
}

// Changing the microcycle

#[test]
fn a_duplicate_comes_directly_after_and_is_separate() {
    let mut draft = Draft::new(None);
    let original = add_filled_workout(&mut draft, &["Bench press", "Squat"]);
    draft.set_workout_name(original, "Monday".into());
    draft.add_rest_day();
    draft.duplicate(original);
    assert_eq!(shown_days(&draft), ["Monday", "Monday", "Rest day"]);

    let copy = workout_id(&draft, 2);
    assert_ne!(original, copy);
    assert!(draft.is_duplicate(copy) && !draft.is_duplicate(original));
    let ids = [original, copy].map(|id| exercise_ids(&draft, id));
    assert!(ids[0].iter().all(|id| !ids[1].contains(id)));
    let sets_of = |draft: &Draft, workout| {
        let exercises = &draft.workout(workout).unwrap().exercises;
        let sets = exercises.iter().map(|e| (e.exercise_id, e.sets.clone()));
        sets.collect::<Vec<_>>()
    };
    let before = sets_of(&draft, original);
    assert_eq!(sets_of(&draft, copy), before);

    draft.set_sets(copy, ids[1][0], sets(5));
    draft.set_workout_name(copy, "Friday".into());
    assert_eq!(sets_of(&draft, original), before);
    assert_eq!(draft.workout(original).unwrap().name, "Monday");
}

#[test]
fn a_removed_day_can_be_put_back_in_its_place() {
    let mut draft = Draft::new(None);
    add_filled_workout(&mut draft, &["Bench press"]);
    draft.add_rest_day();
    draft.add_workout();
    draft.add_workout();
    let days = draft.days().to_vec();
    let shown = [
        ["Removed Workout 1", "Rest day", "Workout 1", "Workout 2"],
        ["Workout 1", "Removed Rest day", "Workout 2", "Workout 3"],
        ["Workout 1", "Rest day", "Removed Workout 2", "Workout 2"],
        ["Workout 1", "Rest day", "Workout 2", "Removed Workout 3"],
    ];
    for (day, shown) in days.iter().zip(shown) {
        draft.remove_day(day.id());
        assert_eq!(draft.days().len(), 3);
        assert_eq!(shown_days(&draft), shown);
        draft.undo_remove();
        assert_eq!(draft.days(), days);
        assert!(draft.day_rows().iter().all(|row| !row.removed));
    }
}

#[test]
fn days_move_one_place_and_stop_at_the_ends() {
    let mut draft = Draft::new(None);
    assert!(!draft.can_reorder_days());
    draft.add_workout();
    assert!(!draft.can_reorder_days());
    draft.add_rest_day();
    draft.add_rest_day();
    assert!(draft.can_reorder_days());
    let [first, second, third] = [0, 1, 2].map(|index| draft.days()[index].id());
    let order = |draft: &Draft| draft.days().iter().map(Day::id).collect::<Vec<_>>();

    assert!(!draft.can_move_day(first, Direction::Up));
    draft.move_day(first, Direction::Up);
    assert_eq!(order(&draft), [first, second, third]);
    draft.move_day(first, Direction::Down);
    assert_eq!(order(&draft), [second, first, third]);
    draft.move_day(first, Direction::Down);
    assert!(!draft.can_move_day(first, Direction::Down));
    draft.move_day(first, Direction::Down);
    assert_eq!(order(&draft), [second, third, first]);
    draft.move_day(third, Direction::Up);
    assert_eq!(order(&draft), [third, second, first]);
}

/// Everything that counts as changing something else.
fn changes() -> [fn(&mut Draft); 12] {
    [
        |draft| draft.set_name("Other".into()),
        |draft| draft.set_microcycles("7"),
        |draft| draft.set_deload(false),
        |draft| draft.add_workout(),
        |draft| draft.add_rest_day(),
        |draft| draft.duplicate(workout_id(draft, 1)),
        |draft| draft.move_day(workout_id(draft, 1), Direction::Down),
        |draft| draft.set_workout_name(workout_id(draft, 1), "Legs".into()),
        |draft| draft.add_exercises(workout_id(draft, 1), pick(&["Seated row"])),
        |draft| {
            let workout = workout_id(draft, 1);
            draft.set_sets(workout, exercise_ids(draft, workout)[0], sets(5));
        },
        |draft| {
            let workout = workout_id(draft, 1);
            draft.move_exercise(workout, exercise_ids(draft, workout)[0], Direction::Down);
        },
        |draft| draft.remove_day(draft.days()[1].id()),
    ]
}

fn draft_with_two_workouts() -> Draft {
    let mut draft = filled_draft();
    add_filled_workout(&mut draft, &["Bench press"]);
    draft
}

#[test]
fn undo_and_the_tint_of_a_duplicate_go_with_the_next_change() {
    for change in changes() {
        let mut draft = draft_with_two_workouts();
        draft.add_rest_day();
        draft.remove_day(draft.days()[2].id());
        let removed = |draft: &Draft| {
            let rows = draft.day_rows().into_iter();
            rows.filter(|row| row.removed)
                .map(|row| row.day.id())
                .next()
        };
        let before = removed(&draft);
        assert!(before.is_some());
        change(&mut draft);
        assert_ne!(removed(&draft), before);

        let first = workout_id(&draft, 1);
        draft.add_exercises(first, pick(&["Squat"]));
        draft.duplicate(first);
        let copy = workout_id(&draft, 2);
        draft.leave_microcycles();
        assert!(draft.is_duplicate(copy));
        draft.set_name("Another".into());
        assert!(!draft.is_duplicate(copy));
    }
}

#[test]
fn looking_without_changing_keeps_undo() {
    let mut draft = draft_with_two_workouts();
    let workout = workout_id(&draft, 1);
    draft.remove_day(workout_id(&draft, 2));
    draft.set_deload(true);
    draft.add_exercises(workout, Vec::new());
    draft.set_sets(workout, exercise_ids(&draft, workout)[0], sets(3));
    draft.move_exercise(workout, exercise_ids(&draft, workout)[0], Direction::Up);
    draft.move_day(workout, Direction::Up);
    draft.finish(&exercises());
    assert!(draft.day_rows()[1].removed);
}

// Workouts

#[test]
fn deleting_only_asks_first_if_a_workout_has_exercises() {
    let mut draft = Draft::new(None);
    add_filled_workout(&mut draft, &["Squat"]);
    draft.add_workout();
    draft.add_rest_day();
    let rows = draft.day_rows();
    let asks: Vec<_> = rows.iter().map(DayRow::asks_before_deleting).collect();
    assert_eq!(asks, [true, false, false]);
}

#[test]
fn counts_sets_and_not_their_groups() {
    let mut draft = Draft::new(None);
    let id = add_filled_workout(&mut draft, &["Squat"]);
    let exercise = exercise_ids(&draft, id)[0];
    draft.set_sets(id, exercise, [sets(3), sets(2)].concat());
    assert_eq!(set_count(&draft.workout(id).unwrap().exercises[0]), 5);

    let texts = [0, 1, 2].map(|number| count(number, "set"));
    assert_eq!(texts, ["0 sets", "1 set", "2 sets"]);
}

#[test]
fn exercises_are_added_last_without_sets_and_can_repeat() {
    let mut draft = Draft::new(None);
    let id = add_filled_workout(&mut draft, &["Squat"]);
    draft.add_exercises(id, pick(&["Seated row", "Squat"]));
    let exercises = &draft.workout(id).unwrap().exercises;
    assert_eq!(exercises.len(), 3);
    assert_eq!(exercises[0].exercise_id, exercises[2].exercise_id);
    assert_ne!(exercises[0].id, exercises[2].id);
    let sets_of: Vec<_> = exercises.iter().map(|e| e.sets.clone()).collect();
    assert_eq!(sets_of, [sets(3), vec![], vec![]]);
}

#[test]
fn a_removed_exercise_can_be_put_back_in_its_place() {
    let mut draft = Draft::new(None);
    let id = add_filled_workout(&mut draft, &["Bench press", "Squat"]);
    let other = add_filled_workout(&mut draft, &["Squat"]);
    let before = draft.days().to_vec();
    for (index, exercise) in exercise_ids(&draft, id).into_iter().enumerate() {
        draft.remove_exercise(id, exercise);
        assert_eq!(exercise_ids(&draft, id).len(), 1);
        let rows = draft.exercise_rows(id);
        assert_eq!(rows.iter().position(|row| row.removed), Some(index));
        assert_eq!(rows[index].item.id, exercise);
        assert_eq!(draft.exercise_rows(other).len(), 1);
        assert!(draft.day_rows().iter().all(|row| !row.removed));

        draft.undo_remove();
        assert_eq!(draft.days(), before);
        assert!(draft.exercise_rows(id).iter().all(|row| !row.removed));
    }
}

#[test]
fn exercises_move_one_place_and_stop_at_the_ends() {
    let mut draft = Draft::new(None);
    let id = add_filled_workout(&mut draft, &["Bench press", "Squat"]);
    let [first, second] = exercise_ids(&draft, id)[..] else {
        panic!();
    };
    assert!(!draft.can_move_exercise(id, first, Direction::Up));
    assert!(draft.can_move_exercise(id, first, Direction::Down));
    draft.move_exercise(id, first, Direction::Down);
    assert_eq!(exercise_ids(&draft, id), [second, first]);
    draft.move_exercise(id, first, Direction::Down);
    assert_eq!(exercise_ids(&draft, id), [second, first]);
}

#[test]
fn an_unknown_exercise_keeps_its_id_and_sets() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    planner.change(|draft| fill_in(draft, "Strength block"));
    let before = planner.draft().days().to_vec();

    // The exercises can't be read anymore.
    let mut planner = Planner::load(storage.clone());
    let workout = workout_id(planner.draft(), 1);
    let first = planner.draft().workout(workout).unwrap().exercises[0].clone();
    let name = exercise_name(&no_exercises(), first.exercise_id);
    assert_eq!(name, "Unknown exercise");
    planner.change(|draft| draft.set_sets(workout, first.id, sets(3)));
    assert!(planner.save(&no_exercises()));
    assert_eq!(storage.library.borrow()[0].days, before);
}

// Saving

#[test]
fn saving_moves_it_to_the_library() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    planner.change(|draft| {
        fill_in(draft, "  Strength block ");
        draft.add_rest_day();
        draft.set_workout_name(workout_id(draft, 1), " Monday ".into());
        draft.set_deload(false);
    });
    assert!(planner.draft().can_save());
    let id = planner.draft().id();
    let days = planner.draft().days().to_vec();
    assert!(planner.save(&exercises()));

    assert_eq!(planner.saved(), Some("Strength block"));
    assert_eq!(planner.draft().unfinished(), None);
    assert_ne!(planner.draft().id(), id);
    let saved = planner.get(id).unwrap();
    assert_eq!(saved.name, "Strength block");
    assert_eq!((saved.microcycles, saved.deload), (6, false));
    let workout = saved.days[0].workout().unwrap();
    assert_eq!(workout.name, "Monday");
    let before = days[0].workout().unwrap();
    assert_eq!(
        (workout.id, &workout.exercises),
        (before.id, &before.exercises)
    );
    assert_eq!(saved.days[1], days[1]);

    assert_eq!(*storage.unfinished.borrow(), None);
    let loaded = Planner::load(storage);
    assert_eq!(library(&loaded), ["Strength block"]);
    assert_eq!(loaded.saved(), None);
}

#[test]
fn the_newest_mesocycle_is_first() {
    let mut planner = Planner::load(FakeStorage::default());
    save(&mut planner, "First");
    save(&mut planner, "Second");
    assert_eq!(library(&planner), ["Second", "First"]);
}

/// Makes a draft with one problem, and gives it.
type Spoil = fn(&mut Draft) -> Problem;

#[test]
fn one_thing_missing_is_said_and_marked() {
    let cases: [(Spoil, &str); 8] = [
        (
            |draft| {
                draft.set_name("  ".into());
                Problem::NoName
            },
            "Enter a name.",
        ),
        (
            |draft| {
                draft.set_microcycles("");
                Problem::NoMicrocycles
            },
            "Enter the number of microcycles.",
        ),
        (
            |draft| {
                draft.set_microcycles("53");
                Problem::WrongMicrocycles
            },
            "Enter 1 to 52 microcycles.",
        ),
        (
            |draft| {
                draft.remove_day(workout_id(draft, 1));
                Problem::NoWorkout
            },
            "Add a workout.",
        ),
        (
            |draft| {
                draft.remove_day(workout_id(draft, 1));
                draft.add_rest_day();
                Problem::NoWorkout
            },
            "Add a workout.",
        ),
        (
            |draft| {
                draft.add_workout();
                Problem::NoExercises(workout_id(draft, 2))
            },
            "Add exercises to Workout 2.",
        ),
        (
            |draft| {
                let id = workout_id(draft, 1);
                draft.set_workout_name(id, "Monday: Back".into());
                draft.add_exercises(id, pick(&["Seated row"]));
                Problem::NoSets(exercise_ids(draft, id)[2])
            },
            "Add sets to Seated row in Monday: Back.",
        ),
        (
            |draft| {
                let mut unknown = pick(&["Squat"]);
                unknown[0].id = Uuid::from_u128(99);
                draft.add_exercises(workout_id(draft, 1), unknown);
                Problem::NoSets(exercise_ids(draft, workout_id(draft, 1))[2])
            },
            "Add sets to Unknown exercise in Workout 1.",
        ),
    ];
    for (spoil, message) in cases {
        let storage = FakeStorage::default();
        let mut planner = Planner::load(storage.clone());
        planner.change(|draft| fill_in(draft, "Strength block"));
        let mut problem = Problem::NoName;
        planner.change(|draft| problem = spoil(draft));
        assert!(!planner.draft().can_save());
        assert!(!planner.draft().is_marked(problem));
        assert_eq!(planner.draft().message(), None);

        assert!(!planner.save(&exercises()));
        assert_eq!(planner.draft().message(), Some(message));
        assert_eq!(planner.draft().marked(), [problem]);
        assert!(storage.library.borrow().is_empty());
        assert_eq!(planner.failure(), None);
    }
}

#[test]
fn several_things_missing_are_all_marked_until_they_are_filled_in() {
    let mut draft = Draft::new(None);
    draft.finish(&exercises());
    let message = Some("Fill in what is marked in red.");
    assert_eq!(draft.message(), message);
    let marked = [Problem::NoName, Problem::NoMicrocycles, Problem::NoWorkout];
    assert_eq!(draft.marked(), marked);

    draft.set_name("Strength block".into());
    assert_eq!(draft.message(), None);
    assert_eq!(draft.marked(), &marked[1..]);
    draft.set_microcycles("0");
    draft.add_workout();
    // New problems are only marked after the next try.
    assert!(draft.marked().is_empty());

    let id = workout_id(&draft, 1);
    draft.finish(&exercises());
    let marked = [Problem::WrongMicrocycles, Problem::NoExercises(id)];
    assert_eq!(draft.marked(), marked);
    assert_eq!(draft.message(), message);
    draft.add_exercises(id, pick(&["Squat"]));
    assert_eq!(draft.marked(), &marked[..1]);
}

#[test]
fn a_failed_save_keeps_what_is_filled_in() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    planner.change(|draft| fill_in(draft, "Strength block"));
    let before = planner.draft().unfinished().cloned();
    storage.library_fails.set(true);
    assert!(!planner.save(&exercises()));
    assert_eq!(planner.failure(), Some(Failure::Save));
    assert_eq!(planner.saved(), None);
    assert!(planner.rows().is_empty());
    assert_eq!(planner.draft().unfinished(), before.as_ref());
    assert_eq!(*storage.unfinished.borrow(), before);

    planner.change(|draft| draft.add_rest_day());
    assert_eq!(planner.failure(), None);
    storage.library_fails.set(false);
    assert!(planner.save(&exercises()));
    assert_eq!(library(&planner), ["Strength block"]);
}

#[test]
fn a_saved_mesocycle_is_never_also_unfinished() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    planner.change(|draft| fill_in(draft, "Strength block"));
    // As if the app closed between storing the two.
    storage.unfinished_fails.set(true);
    assert!(planner.save(&exercises()));
    assert!(storage.unfinished.borrow().is_some());
    assert_eq!(planner.draft().unfinished(), None);
    assert!(!planner.keep_failed());

    storage.unfinished_fails.set(false);
    let loaded = Planner::load(storage.clone());
    assert_eq!(loaded.draft().unfinished(), None);
    assert_eq!(library(&loaded), ["Strength block"]);
    assert_eq!(*storage.unfinished.borrow(), None);
}

#[test]
fn a_mesocycle_deleted_after_saving_does_not_come_back_as_unfinished() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    planner.change(|draft| fill_in(draft, "Strength block"));
    let id = planner.draft().id();
    storage.unfinished_fails.set(true);
    assert!(planner.save(&exercises()));
    assert!(!planner.delete(id));
    assert_eq!(planner.failure(), Some(Failure::Delete));
    assert_eq!(library(&planner), ["Strength block"]);

    storage.unfinished_fails.set(false);
    assert!(planner.delete(id));
    let loaded = Planner::load(storage);
    assert_eq!(loaded.draft().unfinished(), None);
    assert!(loaded.rows().is_empty());
}

#[test]
fn opening_a_page_hides_the_result_and_the_marks_of_an_empty_draft() {
    let mut planner = Planner::load(FakeStorage::default());
    save(&mut planner, "Strength block");
    planner.save(&exercises());
    assert!(planner.saved().is_some());
    assert!(!planner.draft().marked().is_empty());
    planner.open();
    assert_eq!(planner.saved(), None);
    assert!(planner.draft().marked().is_empty());
    assert_eq!(planner.draft().message(), None);

    planner.change(|draft| draft.set_name("Next".into()));
    planner.save(&exercises());
    planner.open();
    assert!(!planner.draft().marked().is_empty());
}

#[test]
fn undoing_a_removal_also_hides_the_problem_that_it_caused() {
    let mut draft = filled_draft();
    draft.remove_day(workout_id(&draft, 1));
    draft.finish(&exercises());
    assert!(draft.is_marked(Problem::NoWorkout));
    draft.undo_remove();
    assert!(draft.marked().is_empty());
    assert_eq!(draft.message(), None);
}

#[test]
fn saving_too_early_keeps_undo() {
    let mut draft = draft_with_two_workouts();
    draft.set_name(String::new());
    draft.remove_day(workout_id(&draft, 2));
    assert!(draft.finish(&exercises()).is_none());
    assert!(draft.day_rows()[1].removed);

    let workout = workout_id(&draft, 1);
    draft.remove_exercise(workout, exercise_ids(&draft, workout)[0]);
    assert!(draft.finish(&exercises()).is_none());
    assert!(draft.exercise_rows(workout)[0].removed);
}

#[test]
fn trying_again_hides_that_it_failed() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    planner.change(|draft| fill_in(draft, "Strength block"));
    let fail = |planner: &mut Planner| {
        storage.library_fails.set(true);
        planner.save(&exercises());
        storage.library_fails.set(false);
        assert_eq!(planner.failure(), Some(Failure::Save));
    };
    fail(&mut planner);
    planner.open();
    assert_eq!(planner.failure(), None);
    fail(&mut planner);
    // Asking about something else keeps it.
    planner.forget_failure_of(Failure::Discard);
    assert_eq!(planner.failure(), Some(Failure::Save));
    assert!(planner.save(&exercises()));
    assert_eq!(planner.failure(), None);

    planner.change(|draft| fill_in(draft, "Next"));
    fail(&mut planner);
    assert!(planner.discard());
    assert_eq!(planner.failure(), None);
}

// Discarding

#[test]
fn discarding_empties_it_and_keeps_the_library() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    save(&mut planner, "Strength block");
    planner.change(|draft| {
        fill_in(draft, "Next");
        draft.add_rest_day();
        draft.remove_day(draft.days()[1].id());
    });
    assert!(planner.discard());
    assert_eq!(planner.draft().unfinished(), None);
    assert!(planner.draft().day_rows().is_empty());
    let loaded = Planner::load(storage);
    assert_eq!(loaded.draft().unfinished(), None);
    assert_eq!(library(&loaded), ["Strength block"]);
}

#[test]
fn a_failed_discard_changes_nothing() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    // Without anything filled in, there is nothing to store.
    storage.unfinished_fails.set(true);
    assert!(planner.discard());

    storage.unfinished_fails.set(false);
    planner.change(|draft| draft.set_name("Next".into()));
    storage.unfinished_fails.set(true);
    assert!(!planner.discard());
    assert_eq!(planner.failure(), Some(Failure::Discard));
    assert_eq!(planner.draft().name(), "Next");
    // Neither could the last change be stored. Nothing of that is left.
    planner.type_in(|draft| draft.set_name("Next one".into()));
    planner.keep();
    storage.unfinished_fails.set(false);
    assert!(planner.discard());
    assert_eq!(planner.failure(), None);
    planner.type_in(|draft| draft.set_name("Another".into()));
    assert!(!planner.keep_failed());
}

#[test]
fn discarding_what_was_cleared_also_removes_what_is_stored() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    planner.change(|draft| draft.set_name("Next".into()));
    storage.unfinished_fails.set(true);
    planner.change(|draft| draft.set_name(String::new()));
    assert!(!planner.discard());
    assert_eq!(planner.failure(), Some(Failure::Discard));

    storage.unfinished_fails.set(false);
    assert!(planner.discard());
    assert_eq!(planner.failure(), None);
    assert_eq!(Planner::load(storage).draft().unfinished(), None);
}

#[test]
fn asking_again_hides_that_it_failed() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    planner.change(|draft| draft.set_name("Next".into()));
    storage.unfinished_fails.set(true);
    planner.discard();
    planner.forget_failure_of(Failure::Discard);
    assert_eq!(planner.failure(), None);
}

// The library

#[test]
fn a_deleted_mesocycle_can_be_put_back_in_its_place() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    let ids = ["A", "B", "C"].map(|name| save(&mut planner, name));
    let before = storage.library.borrow().clone();
    for (index, id) in ids.into_iter().enumerate() {
        assert!(planner.delete(id));
        assert_eq!(planner.get(id), None);
        assert_eq!(storage.library.borrow().len(), 2);
        let removed = planner.rows().iter().position(|row| row.removed);
        assert_eq!(removed, Some(2 - index));
        planner.undo_delete();
        assert_eq!(*storage.library.borrow(), before);
        assert_eq!(library(&planner), ["C", "B", "A"]);
        assert!(planner.rows().iter().all(|row| !row.removed));
    }
}

#[test]
fn undo_ends_when_another_is_deleted_or_saved() {
    let mut planner = Planner::load(FakeStorage::default());
    let [a, b, _] = ["A", "B", "C"].map(|name| save(&mut planner, name));
    assert!(planner.saved().is_some());
    planner.delete(a);
    assert_eq!(planner.saved(), None);
    // Not by building one, or opening one.
    planner.open();
    planner.change(|draft| draft.set_name("D".into()));
    assert!(planner.rows().iter().any(|row| row.removed));
    planner.delete(b);
    let removed = |planner: &Planner| {
        let rows = planner.rows().into_iter().filter(|row| row.removed);
        rows.map(|row| row.item.name.clone()).collect::<Vec<_>>()
    };
    assert_eq!(removed(&planner), ["B"]);
    save(&mut planner, "D");
    assert!(removed(&planner).is_empty());
    planner.undo_delete();
    assert_eq!(library(&planner), ["D", "C"]);
}

#[test]
fn a_failed_deletion_or_undo_changes_nothing() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    let [a, b] = ["A", "B"].map(|name| save(&mut planner, name));
    planner.delete(a);

    storage.library_fails.set(true);
    assert!(!planner.delete(b));
    assert_eq!(planner.failure(), Some(Failure::Delete));
    assert_eq!(library(&planner), ["B"]);
    planner.forget_failure();
    assert_eq!(planner.failure(), None);
    planner.undo_delete();
    assert_eq!(planner.failure(), Some(Failure::Undo));
    assert_eq!(library(&planner), ["B"]);

    storage.library_fails.set(false);
    planner.undo_delete();
    assert_eq!(planner.failure(), None);
    assert_eq!(library(&planner), ["B", "A"]);
}

#[test]
fn saved_mesocycles_are_listed_newest_first_without_deleted_ones() {
    let mut planner = Planner::load(FakeStorage::default());
    let ids = ["A", "B", "C"].map(|name| save(&mut planner, name));
    planner.delete(ids[1]);
    let names: Vec<_> = planner.newest_first().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["C", "A"]);
}

#[test]
fn describes_the_length() {
    let mut planner = Planner::load(FakeStorage::default());
    let id = save(&mut planner, "Strength block");
    let mut mesocycle = planner.get(id).unwrap().clone();
    assert_eq!(
        length(mesocycle.microcycles, mesocycle.deload),
        "6 microcycles and a deload"
    );
    mesocycle.microcycles = 1;
    mesocycle.deload = false;
    assert_eq!(
        length(mesocycle.microcycles, mesocycle.deload),
        "1 microcycle"
    );
}

#[test]
fn a_failed_save_keeps_undo_of_a_deletion() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    let id = save(&mut planner, "A");
    planner.delete(id);
    planner.change(|draft| fill_in(draft, "B"));
    storage.library_fails.set(true);
    assert!(!planner.save(&exercises()));
    assert!(planner.rows()[0].removed);
    storage.library_fails.set(false);
    planner.undo_delete();
    assert_eq!(library(&planner), ["A"]);
}

#[test]
fn a_successful_deletion_hides_that_it_failed_before() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    let id = save(&mut planner, "A");
    storage.library_fails.set(true);
    assert!(!planner.delete(id));
    storage.library_fails.set(false);
    assert!(planner.delete(id));
    assert_eq!(planner.failure(), None);
    // Something can still be put back.
    assert!(!planner.is_empty());
}
