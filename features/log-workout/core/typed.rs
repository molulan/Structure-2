//! The values of sets, with what is typed but not logged.

use std::collections::HashMap;

use uuid::Uuid;

use crate::shared::{
    data_model::{PlannedExercise, RepTarget, SetGroup, StartedExercise},
    weight::{has_weight_error, is_digits, kg},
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
}

impl Typed {
    pub fn set_weight(&mut self, text: &str) {
        self.shows_weight_error &= has_weight_error(text);
        self.weight = Some(text.into());
    }

    /// Shows the error of the weight from now on, if it has one.
    pub fn show_weight_error(&mut self) {
        self.shows_weight_error = self.weight.as_deref().is_some_and(has_weight_error);
    }
}

/// What a set shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Values {
    pub target: Option<RepTarget>,
    pub reps: String,
    pub weight: String,
    pub rir: Option<u8>,
    /// Whether the app filled in the weight, and the user did not type it.
    pub weight_is_filled_in: bool,
    pub rir_is_filled_in: bool,
    pub shows_weight_error: bool,
}

/// The values of all sets of an exercise.
pub fn values(
    exercise: &StartedExercise,
    plan: Option<&PlannedExercise>,
    typed: &HashMap<Uuid, Typed>,
) -> Vec<Values> {
    let not_typed = Typed::default();
    let mut all: Vec<Values> = Vec::new();

    for set in &exercise.sets {
        let target: Option<&SetGroup> = set
            .planned_set
            .and_then(|planned_set| plan?.target(planned_set));
        let reps_target = target.map(|target| target.reps);
        let planned_weight = target.and_then(|target| target.weight_grams);
        let typed = typed.get(&set.id).unwrap_or(&not_typed);
        let weight = typed.weight.clone();
        all.push(Values {
            target: reps_target,
            reps: typed.reps.clone(),
            weight: weight.unwrap_or_else(|| weight_text(planned_weight)),
            rir: typed.rir.unwrap_or(target.and_then(|target| target.rir)),
            weight_is_filled_in: typed.weight.is_none(),
            rir_is_filled_in: typed.rir.is_none(),
            shows_weight_error: typed.shows_weight_error,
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
    use crate::log_workout::core::{
        Field,
        test_utils::{RANGE, Test, exact, group},
    };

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
    fn values_are_filled_in_until_they_are_typed() {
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
