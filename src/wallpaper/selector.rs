use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};

use rand::seq::SliceRandom;

/// Maximum number of recently applied wallpapers remembered across cycles.
const MAX_HISTORY: usize = 64;

/// Smart shuffle bag:
/// - every wallpaper is handed out once before any of them can be picked again;
/// - when the bag is refilled, recently applied wallpapers are left out so
///   short-term repeats do not happen across cycle boundaries or restarts;
/// - when possible, two consecutive wallpapers come from different folders.
#[derive(Debug, Default)]
pub struct ShuffleBag {
    pending: Vec<PathBuf>,
    /// Applied wallpapers, oldest first.
    history: VecDeque<PathBuf>,
}

impl ShuffleBag {
    pub fn new() -> Self {
        Self::default()
    }

    /// Forgets the whole cycle and history. Used when the library changes.
    pub fn clear(&mut self) {
        self.pending.clear();
        self.history.clear();
    }

    /// Drops wallpapers that are no longer part of the library.
    pub fn retain(&mut self, available: &[PathBuf]) {
        let available: HashSet<&Path> = available.iter().map(PathBuf::as_path).collect();
        self.pending
            .retain(|path| available.contains(path.as_path()));
        self.history
            .retain(|path| available.contains(path.as_path()));
    }

    /// Wallpapers still waiting in the current cycle, in draw order.
    pub fn pending(&self) -> &[PathBuf] {
        &self.pending
    }

    /// Applied wallpapers remembered across cycles, oldest first.
    pub fn history(&self) -> Vec<PathBuf> {
        self.history.iter().cloned().collect()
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

    /// Restores the recent-history list saved in the config.
    pub fn restore_history(&mut self, history: Vec<PathBuf>) {
        self.history.clear();
        for path in history {
            self.push_history(path, MAX_HISTORY);
        }
    }

    /// Remembers a successfully applied wallpaper.
    pub fn record(&mut self, path: &Path) {
        self.push_history(path.to_path_buf(), MAX_HISTORY);
    }

    fn push_history(&mut self, path: PathBuf, max: usize) {
        if let Some(pos) = self.history.iter().position(|p| p == &path) {
            self.history.remove(pos);
        }
        self.history.push_back(path);
        while self.history.len() > max.max(1) {
            self.history.pop_front();
        }
    }

    /// How many recent wallpapers to avoid at the start of a new cycle.
    fn history_limit(total: usize) -> usize {
        if total <= 1 {
            0
        } else {
            (total / 3).clamp(2, 32).min(total - 1)
        }
    }

    /// Takes the next wallpaper. Refills the bag when it is empty.
    pub fn next(&mut self, all: &[PathBuf], current: Option<&Path>) -> Option<PathBuf> {
        if all.is_empty() {
            return None;
        }
        if self.pending.is_empty() {
            self.refill(all, current);
        }

        // Avoid placing two images from the same folder next to each other
        // when the current cycle still has an alternative.
        if let Some(current_dir) = current.and_then(Path::parent) {
            let last = self.pending.len() - 1;
            if self.pending[last].parent() == Some(current_dir) {
                if let Some(alt) = self
                    .pending
                    .iter()
                    .position(|path| path.parent() != Some(current_dir))
                {
                    self.pending.swap(last, alt);
                }
            }
        }

        self.pending.pop()
    }

    fn refill(&mut self, all: &[PathBuf], current: Option<&Path>) {
        let limit = Self::history_limit(all.len());
        let recent: HashSet<&Path> = self
            .history
            .iter()
            .rev()
            .take(limit)
            .map(PathBuf::as_path)
            .collect();

        let mut candidates: Vec<PathBuf> = all
            .iter()
            .filter(|path| Some(path.as_path()) != current)
            .filter(|path| !recent.contains(path.as_path()))
            .cloned()
            .collect();

        // Tiny libraries can have every candidate in the recent window;
        // fall back to everything except the current wallpaper.
        if candidates.is_empty() {
            candidates = all
                .iter()
                .filter(|path| Some(path.as_path()) != current)
                .cloned()
                .collect();
        }
        if candidates.is_empty() {
            candidates = all.to_vec();
        }

        candidates.shuffle(&mut rand::thread_rng());
        self.pending = candidates;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(n: usize) -> Vec<PathBuf> {
        (0..n).map(|i| PathBuf::from(format!("{i}.jpg"))).collect()
    }

    fn paths_in_dirs(dirs: &[&str], per_dir: usize) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for dir in dirs {
            for i in 0..per_dir {
                out.push(PathBuf::from(format!("{dir}/{i}.jpg")));
            }
        }
        out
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

    #[test]
    fn recent_history_is_avoided_when_refilling() {
        let all = paths(6);
        let recent = vec![all[4].clone(), all[5].clone()];
        for _ in 0..30 {
            let mut bag = ShuffleBag::new();
            bag.restore_history(recent.clone());
            let next = bag.next(&all, None).unwrap();
            assert!(!recent.contains(&next));
        }
    }

    #[test]
    fn history_survives_restore_without_duplicates() {
        let all = paths(3);
        let mut bag = ShuffleBag::new();
        bag.restore_history(vec![all[0].clone(), all[1].clone(), all[0].clone()]);
        assert_eq!(bag.history(), vec![all[1].clone(), all[0].clone()]);
    }

    #[test]
    fn avoids_same_folder_consecutively_when_possible() {
        let all = paths_in_dirs(&["a", "b"], 3);
        for _ in 0..30 {
            let mut bag = ShuffleBag::new();
            let current = all[0].clone(); // folder "a"
            let next = bag.next(&all, Some(&current)).unwrap();
            assert_ne!(next.parent(), current.parent());
        }
    }
}
