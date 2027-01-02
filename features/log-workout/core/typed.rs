//! The values of sets, with what is typed but not logged.

use std::collections::HashMap;

use uuid::Uuid;

use super::Field;
use crate::shared::{
    data_model::{LoggedSet, RepTarget, StartedExercise, StartedWorkout},
    weight::{has_weight_error, is_digits, kg, parse_grams},
};

/// Whether `text` could be typed as reps.
pub fn accepts_reps(text: &str) -> bool {
    is_digits(text, 2)
}

/// What the user filled in for a set that is not logged.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Typed {
    /// Empty if not typed.
    pub reps: String,
    /// `None` if not typed. Stays empty if the user emptied it.
    weight: Option<String>,
    /// `None` if not chosen. `Some(None)` is the choice for no value.
    pub rir: Option<Option<u8>>,
    /// Whether the weight was left with an error that is not fixed yet.
    shows_weight_error: bool,
    /// Whether the user tried to log it without the reps in reserve it needs.
    pub shows_rir_error: bool,
}

impl Typed {
    pub fn from_logged(values: Values) -> Self {
        Self {
            reps: values.reps,
            weight: Some(values.weight),
            rir: Some(values.rir),
            shows_weight_error: false,
            shows_rir_error: false,
        }
    }

    pub fn set_weight(&mut self, text: &str) {
        self.shows_weight_error &= has_weight_error(text);
        self.weight = Some(text.into());
    }

    /// Shows the error of the weight from now on, if it has one.
    pub fn show_weight_error(&mut self) {
        self.shows_weight_error = self.weight.as_deref().is_some_and(has_weight_error);
    }
}

/// What a set shows, and would be logged with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Values {
    pub is_logged: bool,
    /// `None` for a set that was added without one above it.
    pub target: Option<RepTarget>,
    pub reps: String,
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

impl Values {
    /// `None` while reps must still be typed.
    pub fn reps_to_log(&self) -> Option<u8> {
        match self.target {
            Some(RepTarget::Exact(target)) if self.reps.is_empty() => Some(target),
            _ => self.reps.parse().ok(),
        }
    }

    pub fn lacks_rir(&self) -> bool {
        self.needs_rir && self.rir.is_none()
    }

    /// The field to type in before the set can be logged, if any.
    pub fn field_to_fix(&self) -> Option<Field> {
        if self.reps_to_log().is_none() {
            Some(Field::Reps)
        } else if has_weight_error(&self.weight) {
            Some(Field::Weight)
        } else {
            None
        }
    }

    /// `None` while the set cannot be logged.
    pub fn to_logged(&self) -> Option<LoggedSet> {
        if has_weight_error(&self.weight) || self.lacks_rir() {
            return None;
        }
        Some(LoggedSet {
            reps: self.reps_to_log()?,
            weight_grams: parse_grams(&self.weight),
            rir: self.rir,
        })
    }
}

/// The values of all sets of an exercise in the workout.
pub fn values(
    workout: &StartedWorkout,
    exercise: &StartedExercise,
    typed: &HashMap<Uuid, Typed>,
) -> Vec<Values> {
    let not_typed = Typed::default();
    let needs_rir = workout.mesocycle.is_some();
    let mut all: Vec<Values> = Vec::new();
    // The planned and logged weight of the logged sets so far.
    let mut logged_weights: Vec<(Option<u32>, Option<u32>)> = Vec::new();

    for set in &exercise.sets {
        let target = workout.target(exercise, set);
        let reps_target = target.map(|target| target.reps);
        let planned_weight = target.and_then(|target| target.weight_grams);
        if let Some(logged) = set.logged {
            logged_weights.push((planned_weight, logged.weight_grams));
            all.push(Values {
                is_logged: true,
                target: reps_target,
                reps: logged.reps.to_string(),
                weight: weight_text(logged.weight_grams),
                rir: logged.rir,
                weight_is_filled_in: false,
                rir_is_filled_in: false,
                shows_weight_error: false,
                needs_rir,
                shows_rir_error: false,
            });
            continue;
        }

        let typed = typed.get(&set.id).unwrap_or(&not_typed);
        let filled_in_weight = || {
            logged_weights
                .iter()
                .rev()
                .find(|(planned, _)| *planned == planned_weight)
                .map_or(planned_weight, |&(_, logged)| logged)
        };
        let weight = typed.weight.clone();
        let rir = typed.rir.unwrap_or(target.and_then(|target| target.rir));
        all.push(Values {
            is_logged: false,
            target: reps_target,
            reps: typed.reps.clone(),
            weight: weight.unwrap_or_else(|| weight_text(filled_in_weight())),
            rir,
            weight_is_filled_in: typed.weight.is_none(),
            rir_is_filled_in: typed.rir.is_none(),
            shows_weight_error: typed.shows_weight_error,
            needs_rir,
            shows_rir_error: typed.shows_rir_error && needs_rir && rir.is_none(),
        });
    }
    all
}

fn weight_text(grams: Option<u32>) -> String {
    grams.map(kg).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::log_workout::core::test_utils::{RANGE, Test, exact, group, logged};

    #[test]
    fn only_weight_and_rir_are_filled_in() {
        let sets = vec![
            group(1, RepTarget::Exact(10), Some(22_500), Some(2)),
            group(1, RepTarget::Amrap, None, None),
        ];
        let test = Test::start(vec![sets]);
        let (first, second) = (test.set(0, 0), test.set(0, 1));
        assert_eq!(
            (first.reps, first.weight, first.rir),
            ("".into(), "22.5".into(), Some(2))
        );
        assert_eq!(
            (second.reps, second.weight, second.rir),
            ("".into(), "".into(), None)
        );
    }

    #[test]
    fn weight_follows_the_nearest_logged_set_above_with_the_same_planned_weight() {
        let sets = vec![
            group(3, RepTarget::Exact(5), Some(100_000), None),
            group(1, RepTarget::Exact(8), Some(80_000), None),
            // Also with other reps and RIR.
            group(1, RepTarget::Exact(4), Some(100_000), Some(1)),
        ];
        let mut test = Test::start(vec![sets, exact(1)]);
        test.type_text(0, 0, Field::Weight, "95");
        assert_eq!(test.weights(0), ["95", "100", "100", "80", "100"]);
        test.done(0, 0);
        assert_eq!(test.weights(0), ["95", "95", "95", "80", "95"]);

        test.type_text(0, 2, Field::Weight, "90");
        test.done(0, 2);
        // Set 2 is above it, and keeps the weight of set 1.
        assert_eq!(test.weights(0), ["95", "95", "90", "80", "90"]);
        // Another exercise has its own weights.
        assert_eq!(test.weights(1), ["100"]);
    }

    #[test]
    fn no_planned_weight_counts_as_the_same_planned_weight() {
        let sets = vec![
            group(2, RepTarget::Exact(5), None, None),
            group(1, RepTarget::Exact(5), Some(80_000), None),
        ];
        let mut test = Test::start(vec![sets]);
        test.type_text(0, 0, Field::Weight, "7,5");
        test.done(0, 0);
        assert_eq!(test.weights(0), ["7.5", "7.5", "80"]);
    }

    #[test]
    fn logging_without_a_weight_empties_the_next_ones() {
        let mut test = Test::start(vec![exact(3)]);
        test.type_text(0, 0, Field::Weight, "");
        test.done(0, 0);
        assert_eq!(test.saved_set(0, 0), logged(10, None, Some(2)));
        assert_eq!(test.weights(0), ["", "", ""]);
    }

    #[test]
    fn a_typed_or_emptied_weight_is_not_replaced() {
        let mut test = Test::start(vec![exact(3)]);
        test.type_text(0, 1, Field::Weight, "");
        test.type_text(0, 2, Field::Weight, "70");
        test.type_text(0, 0, Field::Weight, "95");
        test.done(0, 0);
        assert_eq!(test.weights(0), ["95", "", "70"]);

        // Also when it was typed again with the same value.
        let mut test = Test::start(vec![exact(3)]);
        test.type_text(0, 1, Field::Weight, "100");
        test.type_text(0, 0, Field::Weight, "95");
        test.done(0, 0);
        assert_eq!(test.weights(0), ["95", "100", "95"]);
    }

    #[test]
    fn values_are_filled_in_until_they_are_typed_or_logged() {
        let mut test = Test::start(vec![exact(3)]);
        let filled_in = |test: &Test, set| {
            let set = test.set(0, set);
            (set.weight_is_filled_in, set.rir_is_filled_in)
        };
        assert_eq!(filled_in(&test, 0), (true, true));
        // Also with the same values.
        test.type_text(0, 0, Field::Weight, "100");
        assert_eq!(filled_in(&test, 0), (false, true));
        test.log.set_rir(test.id(0, 0), Some(2));
        assert_eq!(filled_in(&test, 0), (false, false));

        // Logged as filled in, and then changed.
        test.done(0, 1);
        assert_eq!(filled_in(&test, 1), (false, false));
        test.done(0, 1);
        assert_eq!(filled_in(&test, 1), (false, false));

        // Taken over from the set above.
        test.type_text(0, 0, Field::Weight, "95");
        test.done(0, 0);
        assert_eq!(test.set(0, 2).weight, "95");
        assert_eq!(filled_in(&test, 2), (true, true));
        test.reopen();
        assert_eq!(filled_in(&test, 1), (true, true));
    }

    #[test]
    fn an_added_set_has_the_targets_of_the_one_above_it() {
        let sets = vec![
            group(1, RANGE, Some(80_000), Some(3)),
            group(2, RepTarget::Exact(8), Some(100_000), Some(2)),
        ];
        let mut test = Test::start(vec![sets]);
        // What was logged with other values doesn't change the targets.
        test.type_text(0, 2, Field::Weight, "95");
        test.log.set_rir(test.id(0, 2), Some(1));
        test.type_and_log(0, 2, "7");
        let values = |test: &Test, index| {
            let set = test.set(0, index);
            (set.target, set.reps, set.weight, set.rir)
        };
        let expected = (Some(RepTarget::Exact(8)), "".into(), "95".into(), Some(2));
        test.add_set(0);
        assert_eq!(values(&test, 3), expected);
        // Also from an added one, and when the one above it is gone.
        test.add_set(0);
        for index in [3, 2, 1] {
            test.log.delete_set(test.id(0, index));
        }
        assert_eq!(test.sets(0).len(), 2);
        test.reopen();
        assert_eq!(values(&test, 1).0, expected.0);
        assert_eq!(values(&test, 1).3, expected.3);
        // Its own planned weight, because nothing is logged with that anymore.
        assert_eq!(test.weights(0), ["80", "100"]);
        test.done(0, 1);
        assert_eq!(test.saved_set(0, 1), logged(8, Some(100_000), Some(2)));
    }

    #[test]
    fn a_set_added_without_one_above_it_is_empty() {
        let mut test = Test::start(vec![exact(1)]);
        test.log.delete_set(test.id(0, 0));
        test.add_set(0);
        // Without a target of its own, the next one has none either.
        test.add_set(0);
        for set in test.sets(0) {
            assert_eq!((set.target, set.rir), (None, None));
            assert_eq!((set.reps.as_str(), set.weight.as_str()), ("", ""));
        }
        // Having no planned weight counts as the same.
        test.type_text(0, 0, Field::Weight, "50");
        test.type_and_log(0, 0, "8");
        assert_eq!(test.weights(0), ["50", "50"]);
    }

    #[test]
    fn a_set_keeps_its_own_targets_when_one_above_it_is_deleted() {
        let sets = vec![
            group(1, RepTarget::Exact(5), Some(100_000), Some(1)),
            group(1, RANGE, Some(80_000), Some(3)),
        ];
        let mut test = Test::start(vec![sets]);
        test.log.delete_set(test.id(0, 0));
        let set = test.set(0, 0);
        assert_eq!((set.number, set.target), (1, Some(RANGE)));
        assert_eq!((set.weight.as_str(), set.rir), ("80", Some(3)));
    }
}
