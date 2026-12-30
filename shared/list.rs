//! Removing, restoring and moving what is in a list.

use uuid::Uuid;

/// Something that was removed, and the place to put it back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Removed<T> {
    pub index: usize,
    pub item: T,
}

impl<T> Removed<T> {
    pub fn take_from(list: &mut Vec<T>, index: usize) -> Self {
        Self {
            index,
            item: list.remove(index),
        }
    }

    pub fn put_back(self, list: &mut Vec<T>) {
        list.insert(self.index, self.item);
    }
}

/// An item of a list to show, or what was removed last in its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row<'a, T> {
    pub item: &'a T,
    pub removed: bool,
}

pub fn rows<'a, T>(list: &'a [T], removed: Option<&'a Removed<T>>) -> Vec<Row<'a, T>> {
    let shown = list.iter().map(|item| Row {
        item,
        removed: false,
    });
    let mut rows: Vec<_> = shown.collect();
    if let Some(Removed { index, item }) = removed {
        let removed = true;
        rows.insert(*index, Row { item, removed });
    }
    rows
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
}

impl Direction {
    /// One place from `index`, or `None` at the end of a list with `len` items.
    pub fn from(self, index: usize, len: usize) -> Option<usize> {
        let to = match self {
            Direction::Up => index.checked_sub(1)?,
            Direction::Down => index + 1,
        };
        (to < len).then_some(to)
    }
}

/// Whether the user is reordering a list, and what moved last since that began.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reordering {
    is_on: bool,
    last_moved: Option<Uuid>,
}

impl Reordering {
    pub fn is_on(&self) -> bool {
        self.is_on
    }

    /// Begins or ends.
    pub fn set(&mut self, is_on: bool) {
        *self = Self {
            is_on,
            last_moved: None,
        };
    }

    /// Call after moving the item with this id.
    pub fn moved(&mut self, id: Uuid) {
        self.last_moved = Some(id);
    }

    pub fn last_moved(&self) -> Option<Uuid> {
        self.last_moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_moved_last_is_known_until_reordering_begins_or_ends() {
        let mut reordering = Reordering::default();
        assert!(!reordering.is_on());
        reordering.set(true);
        assert!(reordering.is_on());
        assert_eq!(reordering.last_moved(), None);
        for id in [Uuid::from_u128(1), Uuid::from_u128(2)] {
            reordering.moved(id);
            assert_eq!(reordering.last_moved(), Some(id));
        }
        reordering.set(false);
        assert!(!reordering.is_on());
        assert_eq!(reordering.last_moved(), None);
        reordering.moved(Uuid::from_u128(1));
        reordering.set(true);
        assert_eq!(reordering.last_moved(), None);
    }

    #[test]
    fn moves_one_place_and_stops_at_the_ends() {
        assert_eq!(Direction::Up.from(0, 3), None);
        assert_eq!(Direction::Up.from(2, 3), Some(1));
        assert_eq!(Direction::Down.from(1, 3), Some(2));
        assert_eq!(Direction::Down.from(2, 3), None);
    }
}
