use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use super::*;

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

fn shown_days(draft: &Draft) -> Vec<String> {
    let rows = draft.day_rows().into_iter();
    rows.map(|row| row.name).collect()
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
    let changes: [(Change, Change); 3] = [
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
    assert_eq!(draft.days().len(), 31);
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

// Discarding

#[test]
fn discarding_empties_it() {
    let storage = FakeStorage::default();
    let mut planner = Planner::load(storage.clone());
    planner.change(|draft| {
        draft.set_name("Next".into());
        draft.add_rest_day();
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
