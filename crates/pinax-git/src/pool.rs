//! The adapter's worker pool: the blobs it decrypts or judges, each a git process and its git-crypt runs, up to
//! `WORKERS` at a time (brain's `_DECRYPT_WORKERS`). std's scoped threads do it; rayon is not worth a dependency for
//! its two callers (D-003).

/// How many git processes the pool runs at once.
pub(crate) const WORKERS: usize = 8;

/// `f` over each of `items`, up to `WORKERS` at a time, in their order: none for an item whose worker panicked, which
/// read nothing it can vouch for.
pub(crate) fn parallel_map<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<Option<R>> {
    let size = items.len().div_ceil(WORKERS).max(1);
    let f = &f;
    std::thread::scope(|scope| {
        let workers: Vec<_> = items
            .chunks(size)
            .map(|part| (part.len(), scope.spawn(move || part.iter().map(f).collect::<Vec<R>>())))
            .collect();
        workers
            .into_iter()
            .flat_map(|(len, worker)| match worker.join() {
                Ok(done) => done.into_iter().map(Some).collect::<Vec<_>>(),
                Err(_) => std::iter::repeat_with(|| None).take(len).collect(),
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_item_keeps_its_place_and_a_panicked_worker_answers_none() {
        let items: Vec<usize> = (0..20).collect();
        let doubled = parallel_map(&items, |n| n * 2);
        assert_eq!(doubled, items.iter().map(|n| Some(n * 2)).collect::<Vec<_>>());
        let failed = parallel_map(&items, |n| if *n == 0 { panic!("worker") } else { *n });
        // 20 items over 8 workers: 3 an item, so the first worker's three are lost, the rest kept.
        assert_eq!(&failed[..4], [None, None, None, Some(3)]);
        assert!(parallel_map(&[] as &[usize], |n| *n).is_empty());
    }
}
