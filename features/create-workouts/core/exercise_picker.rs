//! Choosing the exercises to add to a workout.

use uuid::Uuid;

use super::Entry;
use crate::shared::data_model::{Exercise, MuscleGroup};

/// The state of the list, from opening it until adding or cancelling.
#[derive(Debug)]
pub struct ExercisePicker {
    /// Sorted by name.
    exercises: Vec<Exercise>,
    in_workout: Vec<Uuid>,
    /// In the order they were chosen.
    selected: Vec<Uuid>,
    search: String,
}

impl ExercisePicker {
    /// `entries` are the exercises already in the workout.
    pub fn new(mut exercises: Vec<Exercise>, entries: &[Entry]) -> Self {
        exercises.sort_by_cached_key(|exercise| exercise.name.to_lowercase());
        Self {
            exercises,
            in_workout: entries.iter().map(|entry| entry.exercise.id).collect(),
            selected: Vec::new(),
            search: String::new(),
        }
    }

    pub fn search(&self) -> &str {
        &self.search
    }

    pub fn set_search(&mut self, search: String) {
        self.search = search;
    }

    /// The exercises that match the search, by muscle group. Leaves out empty
    /// groups.
    pub fn groups(&self) -> Vec<(MuscleGroup, Vec<&Exercise>)> {
        let search = self.search.to_lowercase();
        let words: Vec<&str> = search.split_whitespace().collect();
        let matching = |group| {
            let exercises = self.exercises.iter();
            exercises
                .filter(|exercise| exercise.primary_muscle_group == group)
                .filter(|exercise| matches(exercise, &words))
                .collect::<Vec<_>>()
        };
        let groups = MuscleGroup::ALL.iter();
        groups
            .map(|&group| (group, matching(group)))
            .filter(|(_, exercises)| !exercises.is_empty())
            .collect()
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
        ExercisePicker::new(exercises, &[])
    }

    fn id(picker: &ExercisePicker, name: &str) -> Uuid {
        let mut exercises = picker.exercises.iter();
        exercises.find(|e| e.name == name).unwrap().id
    }

    fn shown(picker: &ExercisePicker) -> Vec<&str> {
        let groups = picker.groups().into_iter();
        groups
            .flat_map(|(_, exercises)| exercises)
            .map(|exercise| exercise.name.as_str())
            .collect()
    }

    fn selected(picker: &ExercisePicker) -> Vec<String> {
        picker.selected().into_iter().map(|e| e.name).collect()
    }

    #[test]
    fn groups_by_muscle_group_and_sorts_by_name_ignoring_case() {
        let picker = picker();
        let groups = picker.groups();
        let labels: Vec<_> = groups.iter().map(|(group, _)| group.label()).collect();
        assert_eq!(labels, ["Chest", "Back", "Shoulders"]);
        assert_eq!(
            shown(&picker),
            [
                "Bench press",
                "push-up",
                "Squat press",
                "Seated row",
                "Overhead press"
            ]
        );
    }

    #[test]
    fn searches_name_muscle_group_and_equipment_type() {
        let mut picker = picker();
        let all = [
            "Bench press",
            "push-up",
            "Squat press",
            "Seated row",
            "Overhead press",
        ];
        let cases: [(&str, &[&str]); 6] = [
            (" PRESS ", &["Bench press", "Squat press", "Overhead press"]),
            ("chest", &["Bench press", "push-up", "Squat press"]),
            ("cable", &["Seated row"]),
            ("chest barbell", &["Bench press"]),
            ("deadlift", &[]),
            ("  ", &all),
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
    fn searching_keeps_hidden_exercises_selected() {
        let mut picker = picker();
        picker.toggle(id(&picker, "Seated row"));
        picker.set_search("bench".into());
        picker.toggle(id(&picker, "Bench press"));
        assert_eq!(picker.selected_count(), 2);
        assert_eq!(selected(&picker), ["Seated row", "Bench press"]);
    }

    #[test]
    fn exercises_in_the_workout_are_marked_and_can_be_selected() {
        let bench_press = exercise("Bench press", MuscleGroup::Chest, EquipmentType::Barbell);
        let push_up = exercise("Push-up", MuscleGroup::Chest, EquipmentType::Bodyweight);
        let entry = Entry {
            id: Uuid::new_v4(),
            exercise: bench_press.clone(),
            sets: Vec::new(),
        };
        let mut picker = ExercisePicker::new(vec![bench_press.clone(), push_up.clone()], &[entry]);
        assert!(picker.is_in_workout(bench_press.id));
        assert!(!picker.is_in_workout(push_up.id));
        assert_eq!(picker.number(bench_press.id), None);
        picker.toggle(bench_press.id);
        assert_eq!(picker.selected(), [bench_press]);
    }
}
