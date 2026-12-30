//! What the list to choose a workout from shows above the workouts.

/// How to create a workout from there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewWorkout {
    /// Going on with the one that isn't saved yet.
    Continue,
    /// There is nothing to choose from.
    First {
        /// Whether to tell that a workout is needed. Not if saved ones couldn't
        /// be loaded, because that is told instead.
        tells_why: bool,
    },
    /// Next to how many there are.
    Another,
}

impl NewWorkout {
    /// `has_workouts` is whether there are any to choose from, and
    /// `is_unfinished` whether one is being created.
    pub fn new(has_workouts: bool, load_failed: bool, is_unfinished: bool) -> Self {
        if is_unfinished {
            Self::Continue
        } else if has_workouts {
            Self::Another
        } else {
            Self::First {
                tells_why: !load_failed,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unfinished_workout_comes_first_and_then_saved_ones() {
        let first = |tells_why| NewWorkout::First { tells_why };
        // Has workouts, loading failed, is unfinished.
        for (has_workouts, load_failed, is_unfinished, expected) in [
            (false, false, false, first(true)),
            (false, true, false, first(false)),
            (true, false, false, NewWorkout::Another),
            (true, true, false, NewWorkout::Another),
            (false, false, true, NewWorkout::Continue),
            (false, true, true, NewWorkout::Continue),
            (true, false, true, NewWorkout::Continue),
            (true, true, true, NewWorkout::Continue),
        ] {
            let shown = NewWorkout::new(has_workouts, load_failed, is_unfinished);
            assert_eq!(shown, expected);
        }
    }
}
