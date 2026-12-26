//! How a group of sets is written on a card.

use crate::shared::data_model::{RepTarget, SetGroup};

/// Keeps what belongs together on one line.
const NBSP: char = '\u{a0}';

/// For example "3 × 3–6 × 100 kg @ RIR 2". Leaves out what is not set.
pub fn describe(group: &SetGroup) -> String {
    let mut text = match group.reps {
        RepTarget::Exact(reps) => format!("{} × {reps}", group.count),
        RepTarget::Range { lowest, highest } => format!("{} × {lowest}–{highest}", group.count),
        RepTarget::Amrap => format!("{} × AMRAP", group.count),
    };
    if let Some(grams) = group.weight_grams {
        text += &format!(" × {}{NBSP}kg", kg(grams));
    }
    if let Some(rir) = group.rir {
        text += &format!(" @{NBSP}RIR{NBSP}{rir}");
    }
    text
}

/// The same for screen readers, without symbols and abbreviations.
pub fn describe_aloud(group: &SetGroup) -> String {
    let sets = if group.count == 1 { "set" } else { "sets" };
    let mut text = match group.reps {
        RepTarget::Exact(1) => format!("{} {sets} of 1 rep", group.count),
        RepTarget::Exact(reps) => format!("{} {sets} of {reps} reps", group.count),
        RepTarget::Range { lowest, highest } => {
            format!("{} {sets} of {lowest} to {highest} reps", group.count)
        }
        RepTarget::Amrap => format!("{} {sets}, As many reps as possible", group.count),
    };
    if let Some(grams) = group.weight_grams {
        text += &format!(", {} kg", kg(grams));
    }
    if let Some(rir) = group.rir {
        text += &format!(", Reps in reserve {rir}");
    }
    text
}

/// Without trailing zeros: 22500 grams is "22.5".
pub(super) fn kg(grams: u32) -> String {
    let (whole, rest) = (grams / 1000, grams % 1000);
    if rest == 0 {
        return whole.to_string();
    }
    let text = format!("{whole}.{rest:03}");
    text.trim_end_matches('0').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RANGE: RepTarget = RepTarget::Range {
        lowest: 3,
        highest: 6,
    };

    fn group(count: u8, reps: RepTarget, weight_grams: Option<u32>, rir: Option<u8>) -> SetGroup {
        SetGroup {
            count,
            reps,
            weight_grams,
            rir,
        }
    }

    #[test]
    fn leaves_out_what_is_not_set() {
        let cases = [
            (
                group(3, RANGE, Some(100_000), Some(2)),
                "3 × 3–6 × 100 kg @ RIR 2",
                "3 sets of 3 to 6 reps, 100 kg, Reps in reserve 2",
            ),
            (
                group(3, RepTarget::Exact(10), Some(22_500), None),
                "3 × 10 × 22.5 kg",
                "3 sets of 10 reps, 22.5 kg",
            ),
            (
                group(1, RepTarget::Exact(1), None, Some(0)),
                "1 × 1 @ RIR 0",
                "1 set of 1 rep, Reps in reserve 0",
            ),
            (
                group(1, RepTarget::Amrap, Some(0), None),
                "1 × AMRAP × 0 kg",
                "1 set, As many reps as possible, 0 kg",
            ),
            (
                group(2, RepTarget::Amrap, None, None),
                "2 × AMRAP",
                "2 sets, As many reps as possible",
            ),
        ];
        for (group, text, aloud) in cases {
            assert_eq!(describe(&group).replace(NBSP, " "), text);
            assert_eq!(describe_aloud(&group), aloud);
        }
    }

    #[test]
    fn writes_weights_without_trailing_zeros() {
        let cases = [
            (0, "0"),
            (100_000, "100"),
            (22_500, "22.5"),
            (1_050, "1.05"),
            (999_990, "999.99"),
        ];
        for (grams, text) in cases {
            assert_eq!(kg(grams), text);
        }
    }
}
