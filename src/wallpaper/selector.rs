use std::collections::HashSet;
use std::path::{Path, PathBuf};

use rand::seq::SliceRandom;

/// Shuffle bag: every wallpaper is handed out once before any of them can be
/// picked again. When the bag runs empty it is refilled with the whole library,
/// leaving out the wallpaper that was applied last (so the cycle does not
/// restart with the same image).
#[derive(Debug, Default)]
pub struct ShuffleBag {
    pending: Vec<PathBuf>,
}

impl ShuffleBag {
    pub fn new() -> Self {
        Self::default()
    }

    /// Forgets the whole cycle. Used when the library is replaced.
    pub fn clear(&mut self) {
        self.pending.clear();
    }

    /// Drops wallpapers that are no longer part of the library.
    pub fn retain(&mut self, available: &[PathBuf]) {
        self.pending.retain(|path| available.contains(path));
    }

    /// Wallpapers still waiting in the current cycle, in draw order.
    pub fn pending(&self) -> &[PathBuf] {
        &self.pending
    }

    /// Restores a cycle saved in the config. The current wallpaper and
    /// duplicated entries are dropped.
    pub fn restore(&mut self, pending: Vec<PathBuf>, current: Option<&Path>) {
        let mut seen = HashSet::new();
        self.pending = pending
            .into_iter()
            .filter(|path| Some(path.as_path()) != current)
            .filter(|path| seen.insert(path.clone()))
            .collect();
    }

    /// Takes the next wallpaper. Refills the bag when it is empty.
    pub fn next(&mut self, all: &[PathBuf], current: Option<&Path>) -> Option<PathBuf> {
        if all.is_empty() {
            return None;
        }
        if self.pending.is_empty() {
            self.refill(all, current);
        }
        self.pending.pop()
    }

    fn refill(&mut self, all: &[PathBuf], current: Option<&Path>) {
        let mut candidates: Vec<PathBuf> = all
            .iter()
            .filter(|path| !self.pending.contains(path))
            .cloned()
            .collect();

        // Never start a fresh cycle with the image that was just applied,
        // unless it is the only one available.
        if candidates.len() > 1 {
            candidates.retain(|path| Some(path.as_path()) != current);
        }

        candidates.shuffle(&mut rand::thread_rng());
        self.pending.extend(candidates);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(n: usize) -> Vec<PathBuf> {
        (0..n).map(|i| PathBuf::from(format!("{i}.jpg"))).collect()
    }

    #[test]
    fn empty_library_yields_nothing() {
        let mut bag = ShuffleBag::new();
        assert!(bag.next(&[], None).is_none());
    }

    #[test]
    fn every_wallpaper_is_used_once_before_repeating() {
        let all = paths(5);
        let mut bag = ShuffleBag::new();
        let mut cycle: Vec<PathBuf> = (0..5).filter_map(|_| bag.next(&all, None)).collect();
        cycle.sort();
        let mut expected = all.clone();
        expected.sort();
        assert_eq!(cycle, expected);
    }

    #[test]
    fn current_wallpaper_is_not_repeated_at_cycle_boundary() {
        let all = paths(4);
        for _ in 0..50 {
            let mut bag = ShuffleBag::new();
            let cycle: Vec<PathBuf> = (0..4).filter_map(|_| bag.next(&all, None)).collect();
            assert_eq!(cycle.len(), 4);
            // The next cycle starts while `cycle[3]` is the current wallpaper.
            let next = bag.next(&all, Some(&cycle[3])).unwrap();
            assert_ne!(next, cycle[3]);
        }
    }

    #[test]
    fn single_wallpaper_stays_selectable() {
        let all = paths(1);
        let mut bag = ShuffleBag::new();
        assert_eq!(bag.next(&all, Some(&all[0])), Some(all[0].clone()));
        assert_eq!(bag.next(&all, Some(&all[0])), Some(all[0].clone()));
    }

    #[test]
    fn retain_drops_removed_wallpapers() {
        let all = paths(3);
        let mut bag = ShuffleBag::new();
        bag.next(&all, None);
        bag.next(&all, None);
        bag.retain(&all[..1]);
        assert!(bag.pending.iter().all(|p| all[..1].contains(p)));
    }

    #[test]
    fn restore_keeps_draw_order_and_drops_current_and_duplicates() {
        let all = paths(4);
        let mut bag = ShuffleBag::new();
        bag.restore(
            vec![
                all[0].clone(),
                all[1].clone(),
                all[0].clone(),
                all[2].clone(),
            ],
            Some(&all[2]),
        );
        assert_eq!(bag.pending(), &[all[0].clone(), all[1].clone()]);
        // Drawing continues from the end of the restored list.
        assert_eq!(bag.next(&all, Some(&all[2])), Some(all[1].clone()));
        assert_eq!(bag.next(&all, Some(&all[2])), Some(all[0].clone()));
    }
}
