use rand::seq::SliceRandom;

/// Returns indices `0..len` in random order, leaving out `exclude` when other
/// candidates exist (avoids picking the same wallpaper twice in a row).
pub fn random_order(len: usize, exclude: Option<usize>) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..len).collect();
    if len > 1 {
        if let Some(ex) = exclude {
            indices.retain(|&i| i != ex);
        }
    }
    indices.shuffle(&mut rand::thread_rng());
    indices
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_list_gives_no_candidates() {
        assert!(random_order(0, None).is_empty());
    }

    #[test]
    fn single_item_is_still_selectable() {
        assert_eq!(random_order(1, Some(0)), vec![0]);
    }

    #[test]
    fn current_item_is_excluded_when_alternatives_exist() {
        for _ in 0..50 {
            let order = random_order(5, Some(2));
            assert_eq!(order.len(), 4);
            assert!(!order.contains(&2));
        }
    }
}
