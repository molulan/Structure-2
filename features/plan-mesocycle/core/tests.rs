use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use uuid::Uuid;

use super::*;
use crate::shared::{data_model::Day, list::Direction};

#[derive(Clone, Default)]
struct FakeStorage {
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

fn workout_id(draft: &Draft, number: usize) -> Uuid {
    let mut workouts = draft.days().iter().filter_map(Day::workout);
    workouts.nth(number - 1).unwrap().id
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
        draft.set_name(" Strength ".into());
        draft.add_workout();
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
fn starts_empty_if_the_unfinished_mesocycle_cannot_be_read() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    planner.change(|draft| draft.set_name("Next".into()));
    assert!(!Planner::load(storage.clone()).unfinished_load_failed());
    storage.unfinished_fails.set(true);
    let loaded = Planner::load(storage);
    assert!(loaded.unfinished_load_failed());
    assert!(!loaded.is_empty());
    assert_eq!(loaded.draft().unfinished(), None);
}

#[test]
fn there_are_no_mesocycles_until_something_is_filled_in() {
    let mut planner = Planner::load(FakeStorage::default());
    assert!(planner.is_empty());
    planner.change(|draft| draft.set_name("Next".into()));
    assert!(!planner.is_empty());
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
fn workouts_are_numbered_by_their_place() {
    let mut draft = Draft::new(None);
    draft.add_workout();
    draft.add_rest_day();
    draft.add_workout();
    assert_eq!(shown_days(&draft), ["Workout 1", "Rest day", "Workout 2"]);
    assert_eq!(workout_count(draft.days()), 2);
}

// Changing the microcycle

#[test]
fn a_duplicate_comes_directly_after_and_is_separate() {
    let mut draft = Draft::new(None);
    draft.add_workout();
    let original = workout_id(&draft, 1);
    draft.add_rest_day();
    draft.duplicate(original);
    assert_eq!(shown_days(&draft), ["Workout 1", "Workout 2", "Rest day"]);

    let copy = workout_id(&draft, 2);
    assert_ne!(original, copy);
    assert!(draft.is_duplicate(copy) && !draft.is_duplicate(original));
}

#[test]
fn a_removed_day_can_be_put_back_in_its_place() {
    let mut draft = Draft::new(None);
    draft.add_workout();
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
fn changes() -> [fn(&mut Draft); 8] {
    [
        |draft| draft.set_name("Other".into()),
        |draft| draft.set_microcycles("7"),
        |draft| draft.set_deload(false),
        |draft| draft.add_workout(),
        |draft| draft.add_rest_day(),
        |draft| draft.duplicate(workout_id(draft, 1)),
        |draft| draft.move_day(workout_id(draft, 1), Direction::Down),
        |draft| draft.remove_day(draft.days()[1].id()),
    ]
}

fn draft_with_two_workouts() -> Draft {
    let mut draft = Draft::new(None);
    draft.add_workout();
    draft.add_workout();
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
    draft.move_day(workout, Direction::Up);
    assert!(draft.day_rows()[1].removed);
}

// Discarding

#[test]
fn discarding_empties_it() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    planner.change(|draft| {
        draft.set_name("Next".into());
        draft.add_rest_day();
        draft.remove_day(draft.days()[0].id());
    });
    assert!(planner.discard());
    assert_eq!(planner.draft().unfinished(), None);
    assert!(planner.draft().day_rows().is_empty());
    let loaded = Planner::load(storage);
    assert_eq!(loaded.draft().unfinished(), None);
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
