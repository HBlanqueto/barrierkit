/// The tabs of one window in their order and the one it shows, as Finder's tab bar: a new tab goes last.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TabGroup<T> {
    tabs: Vec<T>,
    selected: usize,
}

impl<T: Clone + PartialEq> TabGroup<T> {
    pub(crate) fn new(first: T) -> Self {
        Self {
            tabs: vec![first],
            selected: 0,
        }
    }

    pub(crate) fn tabs(&self) -> &[T] {
        &self.tabs
    }

    pub(crate) fn selected(&self) -> &T {
        &self.tabs[self.selected]
    }

    pub(crate) fn append(&mut self, tab: T) {
        self.tabs.push(tab);
        self.selected = self.tabs.len() - 1;
    }

    pub(crate) fn select(&mut self, tab: &T) -> bool {
        let found = self.tabs.iter().position(|own| own == tab);
        if let Some(at) = found {
            self.selected = at;
        }
        found.is_some()
    }

    /// The tab after the shown one, or the first after the last.
    pub(crate) fn next(&self) -> &T {
        &self.tabs[(self.selected + 1) % self.tabs.len()]
    }

    pub(crate) fn previous(&self) -> &T {
        &self.tabs[(self.selected + self.tabs.len() - 1) % self.tabs.len()]
    }

    /// Drops `tab`; when it was shown, its right neighbor is shown, or its left one at the end. False for the last tab,
    /// which closes with its window.
    pub(crate) fn remove(&mut self, tab: &T) -> bool {
        let Some(at) = self.tabs.iter().position(|own| own == tab) else {
            return false;
        };
        if self.tabs.len() == 1 {
            return false;
        }
        self.tabs.remove(at);
        if at < self.selected || self.selected == self.tabs.len() {
            self.selected -= 1;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appended_tab_goes_last_and_is_shown_whichever_was_shown() {
        let mut group = TabGroup::new('a');
        group.append('b');
        group.select(&'a');
        group.append('c');
        assert_eq!(group.tabs(), ['a', 'b', 'c']);
        assert_eq!(*group.selected(), 'c');
    }

    #[test]
    fn next_and_previous_wrap_around() {
        let mut group = TabGroup::new('a');
        group.append('b');
        group.append('c');
        assert_eq!(*group.next(), 'a');
        assert_eq!(*group.previous(), 'b');
        group.select(&'a');
        assert_eq!(*group.previous(), 'c');
    }

    #[test]
    fn removing_the_shown_tab_shows_its_right_neighbor_or_the_left_one_at_the_end() {
        let mut group = TabGroup::new('a');
        group.append('b');
        group.append('c');
        group.select(&'b');
        assert!(group.remove(&'b'));
        assert_eq!(*group.selected(), 'c');
        assert!(group.remove(&'c'));
        assert_eq!(*group.selected(), 'a');
    }

    #[test]
    fn removing_a_tab_before_the_shown_one_keeps_it_shown() {
        let mut group = TabGroup::new('a');
        group.append('b');
        group.append('c');
        assert!(group.remove(&'a'));
        assert_eq!(*group.selected(), 'c');
        assert_eq!(group.tabs(), ['b', 'c']);
    }

    #[test]
    fn the_last_tab_and_unknown_tabs_are_not_removed() {
        let mut group = TabGroup::new('a');
        assert!(!group.remove(&'a'));
        assert!(!group.remove(&'z'));
        assert_eq!(group.tabs(), ['a']);
    }
}
