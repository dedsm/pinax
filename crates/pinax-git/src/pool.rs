//! The adapter's worker pool: the blobs it decrypts or judges, each a git process and its git-crypt runs, up to
//! `WORKERS` at a time (brain's `_DECRYPT_WORKERS`). std's scoped threads do it; rayon is not worth a dependency for
//! its two callers (D-003).

/// How many git processes the pool runs at once.
pub(crate) const WORKERS: usize = 8;

/// `f` over each of `items`, up to `WORKERS` at a time, in their order. Each worker takes a share of them in turn and
/// stops after the first answer `stop` holds for, so a failure costs no more reads of its share. None for an item no
/// worker read: one after a stop in its share (always later in `items` than that answer), or one whose worker
/// panicked, which read nothing it can vouch for.
pub(crate) fn parallel_map<T: Sync, R: Send>(
    items: &[T],
    f: impl Fn(&T) -> R + Sync,
    stop: impl Fn(&R) -> bool + Sync,
) -> Vec<Option<R>> {
    let size = items.len().div_ceil(WORKERS).max(1);
    let (f, stop) = (&f, &stop);
    std::thread::scope(|scope| {
        let workers: Vec<_> = items
            .chunks(size)
            .map(|part| {
                let worker = scope.spawn(move || {
                    let mut done = Vec::with_capacity(part.len());
                    for item in part {
                        let answer = f(item);
                        let stopped = stop(&answer);
                        done.push(answer);
                        if stopped {
                            break;
                        }
                    }
                    done
                });
                (part.len(), worker)
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|(len, worker)| {
                let done: Vec<R> = worker.join().unwrap_or_default();
                let read = done.len();
                done.into_iter().map(Some).chain(std::iter::repeat_with(|| None).take(len - read)).collect::<Vec<_>>()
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
        let doubled = parallel_map(&items, |n| n * 2, |_| false);
        assert_eq!(doubled, items.iter().map(|n| Some(n * 2)).collect::<Vec<_>>());
        let failed = parallel_map(&items, |n| if *n == 0 { panic!("worker") } else { *n }, |_| false);
        // 20 items over 8 workers: 3 a share, so the first worker's three are lost, the rest kept.
        assert_eq!(&failed[..4], [None, None, None, Some(3)]);
        assert!(parallel_map(&[] as &[usize], |n| *n, |_| false).is_empty());
    }

    #[test]
    fn a_worker_stops_its_share_at_the_first_answer_stop_holds_for() {
        let items: Vec<usize> = (0..20).collect();
        let read = std::sync::atomic::AtomicUsize::new(0);
        let answers = parallel_map(
            &items,
            |n| {
                read.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                *n
            },
            |n| *n == 4,
        );
        // 4 is the second item of the second share (3, 4, 5): 5 is never read, every other share is read whole.
        assert_eq!(&answers[3..7], [Some(3), Some(4), None, Some(6)]);
        assert_eq!(read.load(std::sync::atomic::Ordering::SeqCst), 19);
    }
}
