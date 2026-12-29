//! Choosing the exercises to add to a workout.

use uuid::Uuid;

use crate::shared::data_model::{EquipmentType, Exercise, MuscleGroup};

/// The state of the list, from opening it until adding or cancelling.
#[derive(Debug)]
pub struct ExercisePicker {
    /// Sorted by name.
    exercises: Vec<Exercise>,
    in_workout: Vec<Uuid>,
    /// In the order they were chosen.
    selected: Vec<Uuid>,
    search: String,
    /// Shows only this muscle group.
    muscle_group: Option<MuscleGroup>,
    /// Shows only this equipment type.
    equipment: Option<EquipmentType>,
}

impl ExercisePicker {
    /// `in_workout` are the exercises already in the workout.
    pub fn new(mut exercises: Vec<Exercise>, in_workout: Vec<Uuid>) -> Self {
        exercises.sort_by_cached_key(|exercise| exercise.name.to_lowercase());
        Self {
            exercises,
            in_workout,
            selected: Vec::new(),
            search: String::new(),
            muscle_group: None,
            equipment: None,
        }
    }

    pub fn search(&self) -> &str {
        &self.search
    }

    pub fn set_search(&mut self, search: String) {
        self.search = search;
    }

    pub fn muscle_group(&self) -> Option<MuscleGroup> {
        self.muscle_group
    }

    pub fn set_muscle_group(&mut self, muscle_group: Option<MuscleGroup>) {
        self.muscle_group = muscle_group;
    }

    /// Those that an exercise has, to filter by.
    pub fn muscle_groups(&self) -> impl Iterator<Item = MuscleGroup> {
        let has = |group| {
            self.exercises
                .iter()
                .any(|e| e.primary_muscle_group == group)
        };
        MuscleGroup::ALL.iter().copied().filter(move |&g| has(g))
    }

    pub fn equipment(&self) -> Option<EquipmentType> {
        self.equipment
    }

    pub fn set_equipment(&mut self, equipment: Option<EquipmentType>) {
        self.equipment = equipment;
    }

    /// Those that an exercise has, to filter by.
    pub fn equipment_types(&self) -> impl Iterator<Item = EquipmentType> {
        let has = |equipment| self.exercises.iter().any(|e| e.equipment_type == equipment);
        EquipmentType::ALL.iter().copied().filter(move |&e| has(e))
    }

    /// The exercises that match the search and the filters, sorted by name.
    pub fn shown(&self) -> Vec<&Exercise> {
        let found = self.found().into_iter();
        found
            .filter(|e| {
                self.muscle_group
                    .is_none_or(|g| e.primary_muscle_group == g)
            })
            .filter(|e| self.equipment.is_none_or(|t| e.equipment_type == t))
            .collect()
    }

    /// The exercises that match the search, whatever the filters are.
    fn found(&self) -> Vec<&Exercise> {
        let search = self.search.to_lowercase();
        let words: Vec<&str> = search.split_whitespace().collect();
        let exercises = self.exercises.iter();
        exercises.filter(|e| matches(e, &words)).collect()
    }

    pub fn is_in_workout(&self, exercise: Uuid) -> bool {
        self.in_workout.contains(&exercise)
    }

    /// The place in the order of choosing, from 1, or `None` if not selected.
    pub fn number(&self, exercise: Uuid) -> Option<usize> {
        let index = self.selected.iter().position(|&id| id == exercise)?;
        Some(index + 1)
    }

    /// Selects the exercise, or deselects it if it was selected.
    pub fn toggle(&mut self, exercise: Uuid) {
        match self.number(exercise) {
            Some(number) => {
                self.selected.remove(number - 1);
            }
            None => self.selected.push(exercise),
        }
    }

    pub fn selected_count(&self) -> usize {
        self.selected.len()
    }

    /// The selected exercises, in the order they were chosen.
    pub fn selected(&self) -> Vec<Exercise> {
        let find = |id: &Uuid| self.exercises.iter().find(|exercise| exercise.id == *id);
        self.selected.iter().filter_map(find).cloned().collect()
    }
}

/// Whether every word is in the name, muscle group or equipment type.
fn matches(exercise: &Exercise, words: &[&str]) -> bool {
    let text = format!(
        "{}\n{}\n{}",
        exercise.name,
        exercise.primary_muscle_group.label(),
        exercise.equipment_type.label()
    );
    let text = text.to_lowercase();
    words.iter().all(|word| text.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::data_model::EquipmentType;

    fn exercise(name: &str, group: MuscleGroup, equipment: EquipmentType) -> Exercise {
        Exercise {
            id: Uuid::new_v4(),
            name: name.into(),
            primary_muscle_group: group,
            equipment_type: equipment,
        }
    }

    fn picker() -> ExercisePicker {
        let exercises = vec![
            exercise(
                "Overhead press",
                MuscleGroup::Shoulders,
                EquipmentType::Dumbbell,
            ),
            exercise("push-up", MuscleGroup::Chest, EquipmentType::Bodyweight),
            exercise("Squat press", MuscleGroup::Chest, EquipmentType::Other),
            exercise("Seated row", MuscleGroup::Back, EquipmentType::Cable),
            exercise("Bench press", MuscleGroup::Chest, EquipmentType::Barbell),
        ];
        ExercisePicker::new(exercises, Vec::new())
    }

    fn id(picker: &ExercisePicker, name: &str) -> Uuid {
        let mut exercises = picker.exercises.iter();
        exercises.find(|e| e.name == name).unwrap().id
    }

    fn shown(picker: &ExercisePicker) -> Vec<&str> {
        let exercises = picker.shown().into_iter();
        exercises.map(|exercise| exercise.name.as_str()).collect()
    }

    fn selected(picker: &ExercisePicker) -> Vec<String> {
        picker.selected().into_iter().map(|e| e.name).collect()
    }

    const ALL: [&str; 5] = [
        "Bench press",
        "Overhead press",
        "push-up",
        "Seated row",
        "Squat press",
    ];

    #[test]
    fn sorts_by_name_ignoring_case() {
        assert_eq!(shown(&picker()), ALL);
    }

    #[test]
    fn filters_by_muscle_group_equipment_type_and_search_together() {
        let mut picker = picker();
        picker.set_muscle_group(Some(MuscleGroup::Chest));
        assert_eq!(shown(&picker), ["Bench press", "push-up", "Squat press"]);
        picker.set_search("press".into());
        assert_eq!(shown(&picker), ["Bench press", "Squat press"]);
        picker.set_equipment(Some(EquipmentType::Barbell));
        assert_eq!(shown(&picker), ["Bench press"]);
        picker.set_equipment(Some(EquipmentType::Dumbbell));
        assert!(shown(&picker).is_empty());
        picker.set_muscle_group(None);
        assert_eq!(shown(&picker), ["Overhead press"]);
    }

    #[test]
    fn only_muscle_groups_and_equipment_types_of_an_exercise_can_be_chosen() {
        let mut picker = picker();
        // Also when a search or filter hides them.
        picker.set_search("cable".into());
        picker.set_muscle_group(Some(MuscleGroup::Chest));
        let groups: Vec<_> = picker.muscle_groups().map(MuscleGroup::label).collect();
        assert_eq!(groups, ["Chest", "Back", "Shoulders"]);
        let types: Vec<_> = picker.equipment_types().map(EquipmentType::label).collect();
        let expected = ["Barbell", "Dumbbell", "Cable", "Bodyweight", "Other"];
        assert_eq!(types, expected);
    }

    #[test]
    fn searches_name_muscle_group_and_equipment_type() {
        let mut picker = picker();
        let cases: [(&str, &[&str]); 6] = [
            (" PRESS ", &["Bench press", "Overhead press", "Squat press"]),
            ("chest", &["Bench press", "push-up", "Squat press"]),
            ("cable", &["Seated row"]),
            ("chest barbell", &["Bench press"]),
            ("deadlift", &[]),
            ("  ", &ALL),
        ];
        for (search, expected) in cases {
            picker.set_search(search.into());
            assert_eq!(shown(&picker), expected, "{search:?}");
        }
    }

    #[test]
    fn numbers_the_selection_in_the_order_of_choosing() {
        let mut picker = picker();
        let [press, row, push_up] =
            ["Bench press", "Seated row", "push-up"].map(|name| id(&picker, name));
        assert_eq!(picker.selected_count(), 0);
        for exercise in [row, press, push_up] {
            picker.toggle(exercise);
        }
        assert_eq!(picker.number(press), Some(2));
        assert_eq!(selected(&picker), ["Seated row", "Bench press", "push-up"]);

        picker.toggle(row);
        assert_eq!(picker.number(row), None);
        assert_eq!(picker.number(press), Some(1));
        assert_eq!(picker.number(push_up), Some(2));
    }

    #[test]
    fn searching_and_filtering_keep_hidden_exercises_selected() {
        let mut picker = picker();
        picker.toggle(id(&picker, "Seated row"));
        picker.set_search("bench".into());
        picker.toggle(id(&picker, "Bench press"));
        picker.set_search(String::new());
        picker.set_muscle_group(Some(MuscleGroup::Shoulders));
        picker.set_equipment(Some(EquipmentType::Dumbbell));
        assert_eq!(picker.selected_count(), 2);
        assert_eq!(selected(&picker), ["Seated row", "Bench press"]);
    }

    #[test]
    fn exercises_in_the_workout_are_marked_and_can_be_selected() {
        let bench_press = exercise("Bench press", MuscleGroup::Chest, EquipmentType::Barbell);
        let push_up = exercise("Push-up", MuscleGroup::Chest, EquipmentType::Bodyweight);
        let exercises = vec![bench_press.clone(), push_up.clone()];
        let mut picker = ExercisePicker::new(exercises, vec![bench_press.id]);
        assert!(picker.is_in_workout(bench_press.id));
        assert!(!picker.is_in_workout(push_up.id));
        assert_eq!(picker.number(bench_press.id), None);
        picker.toggle(bench_press.id);
        assert_eq!(picker.selected(), [bench_press]);
    }
}
