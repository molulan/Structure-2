//! Editing the sets of one exercise.

use uuid::Uuid;

use crate::shared::{
    data_model::{RepTarget, SetGroup},
    list::{Removed, Row, rows},
    weight::{WEIGHT_ERROR, accepts_weight, has_weight_error, is_digits, kg, parse_grams},
};

const MAX_RIR: u8 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepTargetKind {
    Exact,
    Range,
    Amrap,
}

impl RepTargetKind {
    pub const ALL: [Self; 3] = [Self::Exact, Self::Range, Self::Amrap];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Count,
    /// The exact number of reps, or the lowest of a range.
    Reps,
    HighestReps,
    Weight,
    Rir,
}

impl Field {
    /// Whether `text` could be typed in this field, also when it is not a
    /// valid value yet.
    fn accepts(self, text: &str) -> bool {
        match self {
            Field::Count | Field::Reps | Field::HighestReps => is_digits(text, 2),
            Field::Rir => is_digits(text, 2) && text.parse().unwrap_or(0) <= MAX_RIR,
            Field::Weight => accepts_weight(text),
        }
    }
}

/// A group of sets as typed, so also when it is not complete yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupDraft {
    pub id: Uuid,
    rep_target: Option<RepTargetKind>,
    count: String,
    reps: String,
    highest_reps: String,
    weight: String,
    rir: String,
    rir_required: bool,
    /// Fields that were left with an error and are not fixed yet.
    left_with_error: Vec<Field>,
}

impl GroupDraft {
    fn empty(rir_required: bool) -> Self {
        Self {
            id: Uuid::new_v4(),
            rep_target: None,
            count: String::new(),
            reps: String::new(),
            highest_reps: String::new(),
            weight: String::new(),
            rir: String::new(),
            rir_required,
            left_with_error: Vec::new(),
        }
    }

    fn from_group(group: &SetGroup, rir_required: bool) -> Self {
        let (kind, reps, highest_reps) = match group.reps {
            RepTarget::Exact(reps) => (RepTargetKind::Exact, reps.to_string(), String::new()),
            RepTarget::Range { lowest, highest } => (
                RepTargetKind::Range,
                lowest.to_string(),
                highest.to_string(),
            ),
            RepTarget::Amrap => (RepTargetKind::Amrap, String::new(), String::new()),
        };
        Self {
            rep_target: Some(kind),
            count: group.count.to_string(),
            reps,
            highest_reps,
            weight: group.weight_grams.map(kg).unwrap_or_default(),
            rir: group.rir.map(|rir| rir.to_string()).unwrap_or_default(),
            ..Self::empty(rir_required)
        }
    }

    pub fn rep_target(&self) -> Option<RepTargetKind> {
        self.rep_target
    }

    pub fn text(&self, field: Field) -> &str {
        match field {
            Field::Count => &self.count,
            Field::Reps => &self.reps,
            Field::HighestReps => &self.highest_reps,
            Field::Weight => &self.weight,
            Field::Rir => &self.rir,
        }
    }

    fn text_mut(&mut self, field: Field) -> &mut String {
        match field {
            Field::Count => &mut self.count,
            Field::Reps => &mut self.reps,
            Field::HighestReps => &mut self.highest_reps,
            Field::Weight => &mut self.weight,
            Field::Rir => &mut self.rir,
        }
    }

    /// The error to show for the field, if any. Only shows after leaving it.
    pub fn shown_error(&self, field: Field) -> Option<&'static str> {
        let show = self.left_with_error.contains(&field);
        show.then(|| self.error(field)).flatten()
    }

    fn error(&self, field: Field) -> Option<&'static str> {
        match field {
            Field::Count => at_least_one(&self.count)
                .is_none()
                .then_some("Enter at least 1 set."),
            Field::Reps => {
                let hidden = matches!(self.rep_target, None | Some(RepTargetKind::Amrap));
                (!hidden && at_least_one(&self.reps).is_none()).then_some("Enter at least 1 rep.")
            }
            Field::HighestReps => {
                if self.rep_target != Some(RepTargetKind::Range) {
                    return None;
                }
                let Ok(highest) = self.highest_reps.parse::<u8>() else {
                    return Some("Enter the highest number of reps.");
                };
                let lowest = self.reps.parse().unwrap_or(0);
                (highest <= lowest).then_some("The highest must be above the lowest.")
            }
            Field::Weight => has_weight_error(&self.weight).then_some(WEIGHT_ERROR),
            Field::Rir => (self.rir_required && self.rir.is_empty()).then_some("Enter a RIR."),
        }
    }

    fn leave(&mut self, field: Field) {
        // Changing the lowest can make a highest filled in before too low.
        let also_highest = field == Field::Reps && !self.highest_reps.is_empty();
        for field in std::iter::once(field).chain(also_highest.then_some(Field::HighestReps)) {
            self.show_error(field);
        }
    }

    fn set_rep_target(&mut self, rep_target: RepTargetKind) {
        self.rep_target = Some(rep_target);
        self.forget_fixed_errors();
        // The lowest can have changed while the highest was hidden.
        if !self.highest_reps.is_empty() {
            self.show_error(Field::HighestReps);
        }
    }

    /// Shows the error of the field from now on, if it has one.
    fn show_error(&mut self, field: Field) {
        if self.error(field).is_some() && !self.left_with_error.contains(&field) {
            self.left_with_error.push(field);
        }
    }

    fn forget_fixed_errors(&mut self) {
        let mut fields = std::mem::take(&mut self.left_with_error);
        fields.retain(|&field| self.error(field).is_some());
        self.left_with_error = fields;
    }

    /// The group, or `None` while something required is missing or wrong.
    fn to_group(&self) -> Option<SetGroup> {
        let reps = match self.rep_target? {
            RepTargetKind::Exact => RepTarget::Exact(at_least_one(&self.reps)?),
            RepTargetKind::Range => {
                let lowest = at_least_one(&self.reps)?;
                let highest = self.highest_reps.parse().ok()?;
                (highest > lowest).then_some(RepTarget::Range { lowest, highest })?
            }
            RepTargetKind::Amrap => RepTarget::Amrap,
        };
        if self.error(Field::Weight).is_some() || self.error(Field::Rir).is_some() {
            return None;
        }
        Some(SetGroup {
            count: at_least_one(&self.count)?,
            reps,
            weight_grams: parse_grams(&self.weight),
            rir: self.rir.parse().ok(),
        })
    }
}

fn at_least_one(text: &str) -> Option<u8> {
    text.parse().ok().filter(|&number| number > 0)
}

fn heading(above: &[GroupDraft], group: &GroupDraft) -> String {
    let count = |group: &GroupDraft| at_least_one(&group.count).map(u32::from);
    let first = above.iter().map(count).sum::<Option<u32>>().map(|n| n + 1);
    match (first, count(group)) {
        (Some(first), Some(1)) => format!("Set {first}"),
        (Some(first), Some(count)) => format!("Sets {first}–{}", first + count - 1),
        _ => "Sets".into(),
    }
}

/// The state of the screen, from opening it until Done or Cancel.
#[derive(Debug)]
pub struct SetEditor {
    groups: Vec<GroupDraft>,
    removed: Option<Removed<GroupDraft>>,
    rir_required: bool,
}

impl SetEditor {
    /// Starts with one empty group if the exercise has no sets yet.
    pub fn new(sets: &[SetGroup], rir_required: bool) -> Self {
        let to_draft = |group| GroupDraft::from_group(group, rir_required);
        let mut groups: Vec<_> = sets.iter().map(to_draft).collect();
        if groups.is_empty() {
            groups.push(GroupDraft::empty(rir_required));
        }
        Self {
            groups,
            removed: None,
            rir_required,
        }
    }

    /// The groups, with the one removed last while that can be undone.
    pub fn rows(&self) -> Vec<Row<'_, GroupDraft>> {
        rows(&self.groups, self.removed.as_ref())
    }

    /// For example "Sets 4–5", or "Sets" while the numbers are not known. Also
    /// for the group removed last.
    pub fn heading(&self, group: Uuid) -> String {
        let index = self.groups.iter().position(|g| g.id == group);
        match (index, &self.removed) {
            (Some(index), _) => heading(&self.groups[..index], &self.groups[index]),
            (None, Some(removed)) => heading(&self.groups[..removed.index], &removed.item),
            (None, None) => "Sets".into(),
        }
    }

    pub fn add_group(&mut self) {
        self.groups.push(GroupDraft::empty(self.rir_required));
        self.removed = None;
    }

    pub fn can_remove(&self) -> bool {
        self.groups.len() > 1
    }

    pub fn remove(&mut self, group: Uuid) {
        let index = self.groups.iter().position(|g| g.id == group);
        if let Some(index) = index.filter(|_| self.can_remove()) {
            self.removed = Some(Removed::take_from(&mut self.groups, index));
        }
    }

    pub fn undo_remove(&mut self) {
        if let Some(removed) = self.removed.take() {
            removed.put_back(&mut self.groups);
        }
    }

    pub fn set_rep_target(&mut self, group: Uuid, rep_target: RepTargetKind) {
        if let Some(group) = self.groups.iter_mut().find(|g| g.id == group) {
            group.set_rep_target(rep_target);
            self.removed = None;
        }
    }

    /// Keeps the old text if `text` does not fit in the field.
    pub fn set_text(&mut self, group: Uuid, field: Field, text: &str) {
        if let Some(group) = self.groups.iter_mut().find(|g| g.id == group)
            && field.accepts(text)
        {
            *group.text_mut(field) = text.into();
            group.forget_fixed_errors();
            self.removed = None;
        }
    }

    /// Call when the user leaves a field, to show its error from then on.
    pub fn leave(&mut self, group: Uuid, field: Field) {
        if let Some(group) = self.groups.iter_mut().find(|g| g.id == group) {
            group.leave(field);
        }
    }

    /// The groups, or `None` while any of them is incomplete.
    pub fn to_sets(&self) -> Option<Vec<SetGroup>> {
        self.groups.iter().map(GroupDraft::to_group).collect()
    }

    pub fn can_finish(&self) -> bool {
        self.to_sets().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editor(sets: Vec<SetGroup>) -> SetEditor {
        SetEditor::new(&sets, false)
    }

    /// Types in a field of the group at `index` and returns what it shows then.
    fn type_in(editor: &mut SetEditor, index: usize, field: Field, text: &str) -> String {
        editor.set_text(editor.groups[index].id, field, text);
        editor.groups[index].text(field).into()
    }

    fn choose(editor: &mut SetEditor, index: usize, kind: RepTargetKind) {
        editor.set_rep_target(editor.groups[index].id, kind);
    }

    fn leave(editor: &mut SetEditor, field: Field) -> Option<&'static str> {
        editor.leave(editor.groups[0].id, field);
        editor.groups[0].shown_error(field)
    }

    fn range(lowest: u8, highest: u8) -> RepTarget {
        RepTarget::Range { lowest, highest }
    }

    fn sets(count: u8, reps: RepTarget) -> SetGroup {
        SetGroup {
            count,
            reps,
            weight_grams: None,
            rir: None,
        }
    }

    #[test]
    fn nothing_is_filled_in_beforehand() {
        let mut editor = editor(vec![]);
        editor.add_group();
        assert_eq!(editor.groups.len(), 2);
        for group in &editor.groups {
            assert_eq!(group.rep_target(), None);
            for field in [
                Field::Count,
                Field::Reps,
                Field::HighestReps,
                Field::Weight,
                Field::Rir,
            ] {
                assert_eq!(group.text(field), "");
                assert_eq!(group.shown_error(field), None);
            }
        }
        assert!(!editor.can_finish());
    }

    #[test]
    fn a_new_group_is_added_last() {
        let mut editor = editor(vec![sets(3, RepTarget::Amrap), sets(2, RepTarget::Amrap)]);
        editor.add_group();
        let counts: Vec<_> = editor.groups.iter().map(|g| g.text(Field::Count)).collect();
        assert_eq!(counts, ["3", "2", ""]);
    }

    #[test]
    fn finished_sets_can_be_opened_again_unchanged() {
        let sets = vec![
            SetGroup {
                weight_grams: Some(22_350),
                rir: Some(0),
                ..sets(3, range(3, 6))
            },
            sets(1, RepTarget::Exact(10)),
            SetGroup {
                weight_grams: Some(0),
                ..sets(2, RepTarget::Amrap)
            },
        ];
        assert_eq!(editor(sets.clone()).to_sets(), Some(sets));
    }

    #[test]
    fn every_group_needs_a_count_and_a_rep_target_with_its_numbers() {
        let mut editor = editor(vec![]);
        type_in(&mut editor, 0, Field::Count, "3");
        assert!(!editor.can_finish());
        choose(&mut editor, 0, RepTargetKind::Amrap);
        assert_eq!(editor.to_sets(), Some(vec![sets(3, RepTarget::Amrap)]));
        choose(&mut editor, 0, RepTargetKind::Exact);
        assert!(!editor.can_finish());
        type_in(&mut editor, 0, Field::Reps, "8");
        assert_eq!(editor.to_sets(), Some(vec![sets(3, RepTarget::Exact(8))]));
        choose(&mut editor, 0, RepTargetKind::Range);
        assert!(!editor.can_finish());
        type_in(&mut editor, 0, Field::HighestReps, "12");
        assert_eq!(editor.to_sets(), Some(vec![sets(3, range(8, 12))]));
        type_in(&mut editor, 0, Field::Count, "0");
        assert!(!editor.can_finish());
        type_in(&mut editor, 0, Field::Count, "3");

        editor.add_group();
        assert!(!editor.can_finish());
    }

    #[test]
    fn changing_the_rep_target_keeps_the_numbers() {
        let mut editor = editor(vec![sets(3, RepTarget::Exact(10))]);
        choose(&mut editor, 0, RepTargetKind::Range);
        assert_eq!(editor.groups[0].text(Field::Reps), "10");
        assert_eq!(editor.groups[0].text(Field::HighestReps), "");
        type_in(&mut editor, 0, Field::HighestReps, "12");

        choose(&mut editor, 0, RepTargetKind::Amrap);
        assert_eq!(editor.to_sets(), Some(vec![sets(3, RepTarget::Amrap)]));
        choose(&mut editor, 0, RepTargetKind::Range);
        assert_eq!(editor.to_sets(), Some(vec![sets(3, range(10, 12))]));
        choose(&mut editor, 0, RepTargetKind::Exact);
        assert_eq!(editor.to_sets(), Some(vec![sets(3, RepTarget::Exact(10))]));
    }

    #[test]
    fn characters_that_do_not_fit_are_not_accepted() {
        let one_to_99: (&[&str], &[&str]) = (
            &["1", "99", "0", ""],
            &["100", "a", "-1", "1.", "1,", " ", "٣"],
        );
        let cases: [(Field, &[&str], &[&str]); 5] = [
            (Field::Count, one_to_99.0, one_to_99.1),
            (Field::Reps, one_to_99.0, one_to_99.1),
            (Field::HighestReps, one_to_99.0, one_to_99.1),
            (
                Field::Weight,
                &["0", "999", "999.99", "22,5", "22,", ",", ".", ",5", ""],
                &["1000", "1.234", ",555", "1.2.3", ",.", "-5", "5kg", "1.é"],
            ),
            (
                Field::Rir,
                &["0", "9", "10", ""],
                &["11", "1.5", "100", "-", "x"],
            ),
        ];
        for (field, accepted, rejected) in cases {
            for text in accepted {
                let mut editor = editor(vec![]);
                assert_eq!(type_in(&mut editor, 0, field, text), *text);
            }
            for text in rejected {
                let mut editor = editor(vec![]);
                type_in(&mut editor, 0, field, "7");
                assert_eq!(type_in(&mut editor, 0, field, text), "7", "{text:?}");
            }
        }
    }

    #[test]
    fn weight_takes_a_comma_or_a_period() {
        let mut editor = editor(vec![sets(3, RepTarget::Amrap)]);
        let cases = [
            ("100", Some(100_000)),
            ("22,5", Some(22_500)),
            ("22.5", Some(22_500)),
            ("1.05", Some(1_050)),
            ("5,", Some(5_000)),
            ("0", Some(0)),
            (",5", Some(500)),
            (".5", Some(500)),
            (".05", Some(50)),
            ("999.99", Some(999_990)),
            ("", None),
        ];
        for (text, grams) in cases {
            type_in(&mut editor, 0, Field::Weight, text);
            assert_eq!(editor.to_sets().unwrap()[0].weight_grams, grams, "{text:?}");
        }
    }

    #[test]
    fn errors_show_after_leaving_a_field_until_it_is_fixed() {
        let cases = [
            (Field::Count, "", "Enter at least 1 set.", "1"),
            (Field::Count, "0", "Enter at least 1 set.", "99"),
            (Field::Reps, "", "Enter at least 1 rep.", "1"),
            (Field::Reps, "0", "Enter at least 1 rep.", "7"),
            (
                Field::HighestReps,
                "",
                "Enter the highest number of reps.",
                "9",
            ),
            (
                Field::HighestReps,
                "8",
                "The highest must be above the lowest.",
                "9",
            ),
        ];
        let lone_sign = "Enter a weight or leave it empty.";
        let weights = [
            (Field::Weight, ",", lone_sign, ",5"),
            (Field::Weight, ".", lone_sign, ""),
        ];
        for (field, text, error, fixed) in cases.into_iter().chain(weights) {
            let mut editor = editor(vec![sets(3, range(8, 12))]);
            type_in(&mut editor, 0, field, text);
            assert_eq!(editor.groups[0].shown_error(field), None);
            assert!(!editor.can_finish());

            assert_eq!(leave(&mut editor, field), Some(error));
            type_in(&mut editor, 0, field, fixed);
            assert_eq!(editor.groups[0].shown_error(field), None);
            assert!(editor.can_finish());

            // Not shown again before leaving the field again.
            type_in(&mut editor, 0, field, text);
            assert_eq!(editor.groups[0].shown_error(field), None);
        }
    }

    #[test]
    fn raising_the_lowest_above_the_highest_shows_an_error() {
        let mut editor = editor(vec![sets(3, range(8, 12))]);
        type_in(&mut editor, 0, Field::Reps, "15");
        assert_eq!(leave(&mut editor, Field::Reps), None);
        assert_eq!(
            editor.groups[0].shown_error(Field::HighestReps),
            Some("The highest must be above the lowest.")
        );
        type_in(&mut editor, 0, Field::Reps, "10");
        assert_eq!(editor.groups[0].shown_error(Field::HighestReps), None);
    }

    #[test]
    fn changing_back_to_range_marks_a_highest_that_is_too_low() {
        for other in [RepTargetKind::Exact, RepTargetKind::Amrap] {
            let mut editor = editor(vec![sets(3, range(8, 12))]);
            choose(&mut editor, 0, RepTargetKind::Exact);
            type_in(&mut editor, 0, Field::Reps, "15");
            choose(&mut editor, 0, other);
            assert_eq!(editor.groups[0].shown_error(Field::HighestReps), None);

            choose(&mut editor, 0, RepTargetKind::Range);
            assert_eq!(
                editor.groups[0].shown_error(Field::HighestReps),
                Some("The highest must be above the lowest.")
            );
            type_in(&mut editor, 0, Field::HighestReps, "20");
            assert_eq!(editor.groups[0].shown_error(Field::HighestReps), None);
        }
    }

    #[test]
    fn changing_the_rep_target_forgets_errors_of_empty_fields() {
        let cases = [
            (RepTargetKind::Exact, RepTargetKind::Amrap, Field::Reps),
            (RepTargetKind::Range, RepTargetKind::Amrap, Field::Reps),
            (
                RepTargetKind::Range,
                RepTargetKind::Exact,
                Field::HighestReps,
            ),
            (
                RepTargetKind::Range,
                RepTargetKind::Amrap,
                Field::HighestReps,
            ),
        ];
        for (kind, other, field) in cases {
            let mut editor = editor(vec![]);
            choose(&mut editor, 0, kind);
            assert!(leave(&mut editor, field).is_some());
            choose(&mut editor, 0, other);
            assert_eq!(editor.groups[0].shown_error(field), None);
            choose(&mut editor, 0, kind);
            assert_eq!(editor.groups[0].shown_error(field), None);
        }
    }

    #[test]
    fn leaving_the_lowest_does_not_ask_for_the_highest_yet() {
        let mut editor = editor(vec![]);
        choose(&mut editor, 0, RepTargetKind::Range);
        type_in(&mut editor, 0, Field::Reps, "8");
        leave(&mut editor, Field::Reps);
        assert_eq!(editor.groups[0].shown_error(Field::HighestReps), None);
    }

    #[test]
    fn optional_fields_have_no_error() {
        let mut editor = editor(vec![]);
        assert_eq!(leave(&mut editor, Field::Weight), None);
        assert_eq!(leave(&mut editor, Field::Rir), None);
    }

    #[test]
    fn the_rir_can_be_required() {
        let mut first = SetEditor::new(&[], true);
        choose(&mut first, 0, RepTargetKind::Amrap);
        type_in(&mut first, 0, Field::Count, "3");
        assert!(!first.can_finish());
        type_in(&mut first, 0, Field::Rir, "2");
        assert!(first.can_finish());

        let mut editor = SetEditor::new(&[sets(3, RepTarget::Amrap)], true);
        assert!(!editor.can_finish());
        assert_eq!(leave(&mut editor, Field::Rir), Some("Enter a RIR."));
        type_in(&mut editor, 0, Field::Rir, "0");
        assert_eq!(editor.groups[0].shown_error(Field::Rir), None);
        assert!(editor.can_finish());

        // Also in a group that is added.
        editor.add_group();
        choose(&mut editor, 1, RepTargetKind::Amrap);
        type_in(&mut editor, 1, Field::Count, "2");
        assert!(!editor.can_finish());
        type_in(&mut editor, 1, Field::Rir, "2");
        assert!(editor.can_finish());
    }

    #[test]
    fn headings_number_the_sets_within_the_exercise() {
        let group = |count| sets(count, RepTarget::Amrap);
        let mut editor = editor(vec![group(3), group(1), group(2)]);
        let headings =
            |editor: &SetEditor| [0, 1, 2].map(|index| editor.heading(editor.groups[index].id));
        assert_eq!(headings(&editor), ["Sets 1–3", "Set 4", "Sets 5–6"]);
        type_in(&mut editor, 1, Field::Count, "");
        assert_eq!(headings(&editor), ["Sets 1–3", "Sets", "Sets"]);
    }

    #[test]
    fn removing_a_group_can_be_undone_until_the_next_change() {
        let groups = [1, 2, 3].map(|count| sets(count, RepTarget::Amrap));
        let changes: [fn(&mut SetEditor); 3] = [
            |editor| editor.add_group(),
            |editor| editor.set_rep_target(editor.groups[0].id, RepTargetKind::Exact),
            |editor| {
                type_in(editor, 0, Field::Count, "5");
            },
        ];
        for change in changes {
            let mut editor = editor(groups.to_vec());
            editor.remove(editor.groups[1].id);
            assert_eq!(editor.groups.len(), 2);
            let rows = editor.rows();
            assert_eq!(
                rows.iter().map(|r| r.removed).collect::<Vec<_>>(),
                [false, true, false]
            );
            assert_eq!(editor.heading(rows[1].item.id), "Sets 2–3");
            editor.undo_remove();
            assert_eq!(editor.to_sets(), Some(groups.to_vec()));

            editor.remove(editor.groups[1].id);
            change(&mut editor);
            assert_eq!(editor.rows().len(), editor.groups.len());
        }
    }

    #[test]
    fn the_only_group_cannot_be_removed() {
        let mut editor = editor(vec![]);
        assert!(!editor.can_remove());
        editor.remove(editor.groups[0].id);
        assert_eq!(editor.groups.len(), 1);
    }
}
