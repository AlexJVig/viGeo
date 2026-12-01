//! Work done on several threads, with the results taken in order.
//!
//! Each thread has a worker of its own, which holds what the work needs and
//! cannot be shared: an open file, buffers. The threads take the items in
//! turn. One more thread, the caller's, takes the results in the items' own
//! order, whichever thread finished first. So what is made from the results
//! does not depend on the number of threads or on their timing.
//!
//! A thread does not start an item that is too far ahead of the last result
//! taken. That bounds the results that wait their turn, and with them the
//! memory, when one item takes much longer than those after it.
//!
//! The threads are the standard library's. With one thread the work is done
//! by the caller, and no thread is started.

use std::collections::BTreeMap;
use std::error::Error;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;

/// How many items may be started beyond the last result taken, for each
/// thread.
const AHEAD_PER_THREAD: usize = 2;

/// What the threads share.
struct Shared<R> {
    state: Mutex<State<R>>,
    changed: Condvar,
}

struct State<R> {
    /// The next item to start.
    next: usize,
    /// The number of results taken so far.
    taken: usize,
    /// The results that wait their turn, by item.
    done: BTreeMap<usize, Result<R, String>>,
    /// Why the work as a whole cannot go on, if it cannot.
    failed: Option<String>,
    /// Set when no more items are to be started.
    stop: bool,
}

impl<R> Shared<R> {
    /// The state, whether or not a thread died while it held the lock.
    fn lock(&self) -> MutexGuard<'_, State<R>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Stops the work for a reason, and wakes everyone.
    fn fail(&self, why: String) {
        let mut state = self.lock();
        state.failed.get_or_insert(why);
        state.stop = true;
        drop(state);
        self.changed.notify_all();
    }
}

/// Tells the others when its thread dies in the middle of the work, so
/// that nobody waits for a result that will not come.
struct Alarm<'a, R>(&'a Shared<R>);

impl<R> Drop for Alarm<'_, R> {
    fn drop(&mut self) {
        if thread::panicking() {
            self.0
                .fail("a thread stopped in the middle of its work".to_string());
        }
    }
}

/// Does `work` on every item with `threads` threads, and hands each result
/// to `take` in the items' order.
///
/// `open` makes a thread's worker, once for each thread. The first error,
/// from `open`, `work` or `take`, ends the whole and is returned.
pub fn in_order<T, R, W>(
    items: &[T],
    threads: usize,
    open: impl Fn() -> Result<W, String> + Sync,
    work: impl Fn(&mut W, &T) -> Result<R, String> + Sync,
    mut take: impl FnMut(R) -> Result<(), Box<dyn Error>>,
) -> Result<(), Box<dyn Error>>
where
    T: Sync,
    R: Send,
{
    let threads = threads.min(items.len());
    if threads <= 1 {
        if items.is_empty() {
            return Ok(());
        }
        let mut worker = open()?;
        for item in items {
            take(work(&mut worker, item)?)?;
        }
        return Ok(());
    }

    let shared = Shared {
        state: Mutex::new(State {
            next: 0,
            taken: 0,
            done: BTreeMap::new(),
            failed: None,
            stop: false,
        }),
        changed: Condvar::new(),
    };
    let ahead = threads * AHEAD_PER_THREAD;

    thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                let _alarm = Alarm(&shared);
                let mut worker = match open() {
                    Ok(worker) => worker,
                    Err(why) => return shared.fail(why),
                };
                loop {
                    let index = {
                        let mut state = shared.lock();
                        loop {
                            if state.stop || state.next >= items.len() {
                                return;
                            }
                            if state.next < state.taken + ahead {
                                break;
                            }
                            state = shared
                                .changed
                                .wait(state)
                                .unwrap_or_else(PoisonError::into_inner);
                        }
                        state.next += 1;
                        state.next - 1
                    };
                    let result = work(&mut worker, &items[index]);
                    shared.lock().done.insert(index, result);
                    shared.changed.notify_all();
                }
            });
        }

        // The caller's thread takes the results, in order.
        let mut outcome = Ok(());
        for index in 0..items.len() {
            let result = {
                let mut state = shared.lock();
                loop {
                    if let Some(why) = state.failed.take() {
                        break Err(why);
                    }
                    if let Some(result) = state.done.remove(&index) {
                        state.taken = index + 1;
                        break result;
                    }
                    state = shared
                        .changed
                        .wait(state)
                        .unwrap_or_else(PoisonError::into_inner);
                }
            };
            shared.changed.notify_all();
            outcome = match result {
                Ok(result) => take(result),
                Err(why) => Err(why.into()),
            };
            if outcome.is_err() {
                break;
            }
        }
        // Whatever happened, the threads are told to stop before the scope
        // waits for them.
        shared.lock().stop = true;
        shared.changed.notify_all();
        outcome
    })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use std::time::Duration;

    use super::{AHEAD_PER_THREAD, in_order};

    /// Squares the numbers up to `count` on `threads` threads and returns
    /// them as they were taken.
    fn squares(count: usize, threads: usize) -> Vec<usize> {
        let items: Vec<usize> = (0..count).collect();
        let mut taken = Vec::new();
        in_order(
            &items,
            threads,
            || Ok(()),
            |(), item| {
                // Early items take longest, so that later ones finish first.
                std::thread::sleep(Duration::from_micros(((count - item) % 7) as u64 * 200));
                Ok(item * item)
            },
            |result| {
                taken.push(result);
                Ok(())
            },
        )
        .unwrap();
        taken
    }

    #[test]
    fn the_results_come_in_the_items_order_whatever_the_threads() {
        let expected: Vec<usize> = (0..200).map(|item| item * item).collect();
        for threads in [1, 2, 3, 8, 64] {
            assert_eq!(squares(200, threads), expected, "{threads} threads");
        }
        assert_eq!(squares(0, 4), Vec::<usize>::new());
        assert_eq!(squares(1, 4), [0]);
    }

    #[test]
    fn every_thread_gets_a_worker_of_its_own() {
        let opened = AtomicUsize::new(0);
        let items: Vec<usize> = (0..100).collect();
        let mut sum = 0;
        in_order(
            &items,
            4,
            || Ok(opened.fetch_add(1, SeqCst)),
            |worker, item| {
                std::thread::sleep(Duration::from_micros(300));
                Ok((*worker, *item))
            },
            |(worker, item)| {
                assert!(worker < 4);
                sum += item;
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(sum, 4950);
        assert_eq!(opened.load(SeqCst), 4);
    }

    #[test]
    fn no_thread_runs_far_ahead_of_the_results_taken() {
        let started = AtomicUsize::new(0);
        let taken = AtomicUsize::new(0);
        let items: Vec<usize> = (0..300).collect();
        let threads = 4;
        in_order(
            &items,
            threads,
            || Ok(()),
            |(), item| {
                // The item is started: how far is it ahead of the results
                // taken? One result may be on its way to being counted here.
                let ahead = *item + 1 - taken.load(SeqCst);
                assert!(ahead <= threads * AHEAD_PER_THREAD + 1, "{ahead} ahead");
                started.fetch_add(1, SeqCst);
                // The first of every few is slow, to let the others run on.
                if item % 10 == 0 {
                    std::thread::sleep(Duration::from_millis(2));
                }
                Ok(*item)
            },
            |_| {
                taken.fetch_add(1, SeqCst);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(started.load(SeqCst), 300);
    }

    #[test]
    fn an_error_in_the_work_ends_the_whole() {
        for threads in [1, 4] {
            let items: Vec<usize> = (0..1000).collect();
            let mut taken = 0;
            let error = in_order(
                &items,
                threads,
                || Ok(()),
                |(), item| {
                    if *item == 37 {
                        Err("item 37 cannot be done".to_string())
                    } else {
                        Ok(*item)
                    }
                },
                |_| {
                    taken += 1;
                    Ok(())
                },
            )
            .unwrap_err();
            assert_eq!(error.to_string(), "item 37 cannot be done");
            // Everything before it was taken, and nothing after it.
            assert_eq!(taken, 37);
        }
    }

    #[test]
    fn an_error_in_taking_or_in_opening_ends_the_whole() {
        for threads in [1, 4] {
            let items: Vec<usize> = (0..1000).collect();
            let error = in_order(
                &items,
                threads,
                || Ok(()),
                |(), item| Ok(*item),
                |item| {
                    if item == 5 {
                        Err("the sink is full".into())
                    } else {
                        Ok(())
                    }
                },
            )
            .unwrap_err();
            assert_eq!(error.to_string(), "the sink is full");

            let error = in_order(
                &items,
                threads,
                || Err::<(), String>("the file is gone".to_string()),
                |(), item| Ok(*item),
                |_| Ok(()),
            )
            .unwrap_err();
            assert_eq!(error.to_string(), "the file is gone");
        }
    }

    #[test]
    fn a_thread_that_dies_does_not_leave_the_others_waiting() {
        let items: Vec<usize> = (0..50).collect();
        let outcome = std::panic::catch_unwind(|| {
            in_order(
                &items,
                4,
                || Ok(()),
                |(), item| {
                    if *item == 20 {
                        panic!("a test's thread dies on purpose");
                    }
                    Ok(*item)
                },
                |_| Ok(()),
            )
            .map_err(|error| error.to_string())
        });
        // The scope passes the thread's death on. What matters is that the
        // call came back at all.
        assert!(outcome.is_err() || outcome.unwrap().is_err());
    }
}
