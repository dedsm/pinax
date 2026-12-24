// D-031

pub(crate) const WORKERS: usize = 8;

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
        assert_eq!(&answers[3..7], [Some(3), Some(4), None, Some(6)]);
        assert_eq!(read.load(std::sync::atomic::Ordering::SeqCst), 19);
    }
}
