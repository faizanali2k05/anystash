//! Integration tests exercising `anystash` exactly as a downstream crate would:
//! through the public API only, with no access to private internals.

use anystash::{Stash, SyncStash};

#[derive(Debug, PartialEq, Default)]
struct Config {
    retries: u32,
}

#[derive(Debug, PartialEq)]
struct RequestId(String);

#[derive(Debug, PartialEq)]
struct TraceId(String);

#[test]
fn public_api_is_reachable_from_outside_the_crate() {
    let mut stash = Stash::new();
    stash.insert(Config { retries: 3 });

    assert_eq!(stash.get::<Config>(), Some(&Config { retries: 3 }));
    assert!(stash.contains::<Config>());
    assert_eq!(stash.len(), 1);
}

#[test]
fn newtypes_keep_same_underlying_type_distinct() {
    let mut stash = Stash::new();
    stash.insert(RequestId("req-1".into()));
    stash.insert(TraceId("trace-9".into()));

    // Both wrap a `String`, yet neither displaces the other.
    assert_eq!(stash.len(), 2);
    assert_eq!(stash.get::<RequestId>().unwrap().0, "req-1");
    assert_eq!(stash.get::<TraceId>().unwrap().0, "trace-9");
}

#[test]
fn insert_returns_and_replaces_previous_value_of_same_type() {
    let mut stash = Stash::new();

    assert_eq!(stash.insert(Config { retries: 1 }), None);
    assert_eq!(
        stash.insert(Config { retries: 2 }),
        Some(Config { retries: 1 })
    );
    assert_eq!(stash.len(), 1, "replacement must not grow the map");
    assert_eq!(stash.get::<Config>(), Some(&Config { retries: 2 }));
}

#[test]
fn missing_types_report_absent_rather_than_panicking() {
    let mut stash = Stash::new();
    stash.insert(1u32);

    assert_eq!(stash.get::<String>(), None);
    assert_eq!(stash.get_mut::<String>(), None);
    assert_eq!(stash.remove::<String>(), None);
    assert!(!stash.contains::<String>());
}

#[test]
fn get_or_insert_with_only_calls_the_closure_when_absent() {
    let mut calls = 0;
    let mut stash = Stash::new();

    for _ in 0..3 {
        let value = stash.get_or_insert_with(|| {
            calls += 1;
            String::from("built")
        });
        value.push('.');
    }

    assert_eq!(calls, 1, "closure must run only on the first call");
    assert_eq!(stash.get::<String>().map(String::as_str), Some("built..."));
}

#[test]
fn get_or_default_seeds_then_reuses() {
    let mut stash = Stash::new();

    stash.get_or_default::<Config>().retries += 1;
    stash.get_or_default::<Config>().retries += 1;

    assert_eq!(stash.get::<Config>(), Some(&Config { retries: 2 }));
    assert_eq!(stash.len(), 1);
}

#[test]
fn remove_then_reinsert_round_trips() {
    let mut stash = Stash::new();
    stash.insert(Config { retries: 7 });

    let taken = stash.remove::<Config>().unwrap();
    assert!(stash.is_empty());

    stash.insert(taken);
    assert_eq!(stash.get::<Config>(), Some(&Config { retries: 7 }));
}

#[test]
fn clear_drops_every_type() {
    let mut stash = Stash::new();
    stash.insert(1u32);
    stash.insert(String::from("x"));
    stash.insert(Config::default());
    assert_eq!(stash.len(), 3);

    stash.clear();

    assert!(stash.is_empty());
    assert!(!stash.contains::<u32>());
    assert_eq!(stash.get::<String>(), None);
}

#[test]
fn with_capacity_behaves_like_new() {
    let mut stash = Stash::with_capacity(16);
    assert!(stash.is_empty());
    stash.insert(1u32);
    assert_eq!(stash.get::<u32>(), Some(&1));
}

#[test]
fn default_impl_matches_new() {
    let stash = Stash::default();
    assert!(stash.is_empty());

    let sync_stash = SyncStash::default();
    assert!(sync_stash.is_empty());
}

#[test]
fn debug_output_reports_length_without_exposing_values() {
    let mut stash = Stash::new();
    stash.insert(1u32);

    let rendered = format!("{stash:?}");
    assert!(rendered.contains("Stash"), "got {rendered}");
    assert!(rendered.contains("len"), "got {rendered}");
}

#[test]
fn stash_accepts_non_send_values() {
    use std::cell::RefCell;
    use std::rc::Rc;

    let mut stash = Stash::new();
    stash.insert(Rc::new(5u32));
    stash.insert(RefCell::new(vec![1, 2, 3]));

    assert_eq!(**stash.get::<Rc<u32>>().unwrap(), 5);
    assert_eq!(stash.get::<RefCell<Vec<i32>>>().unwrap().borrow().len(), 3);
}

#[test]
fn sync_stash_can_be_shared_across_threads() {
    use std::sync::{Arc, Mutex};

    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<SyncStash>();

    let mut stash = SyncStash::new();
    stash.insert(0u32);

    let shared = Arc::new(Mutex::new(stash));
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let shared = Arc::clone(&shared);
            std::thread::spawn(move || {
                *shared.lock().unwrap().get_or_default::<u32>() += 1;
            })
        })
        .collect();

    for handle in handles {
        handle.join().unwrap();
    }

    assert_eq!(shared.lock().unwrap().get::<u32>(), Some(&8));
}

#[test]
fn values_are_dropped_when_removed_and_when_map_is_dropped() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    struct DropCounter(Arc<AtomicUsize>);
    impl Drop for DropCounter {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    let drops = Arc::new(AtomicUsize::new(0));

    // Explicit removal drops the value once it goes out of scope.
    let mut stash = Stash::new();
    stash.insert(DropCounter(Arc::clone(&drops)));
    drop(stash.remove::<DropCounter>().unwrap());
    assert_eq!(drops.load(Ordering::SeqCst), 1);

    // Dropping the map drops what it still holds.
    let mut stash = Stash::new();
    stash.insert(DropCounter(Arc::clone(&drops)));
    drop(stash);
    assert_eq!(drops.load(Ordering::SeqCst), 2);

    // Replacing a value hands the old one back rather than leaking it.
    let mut stash = Stash::new();
    stash.insert(DropCounter(Arc::clone(&drops)));
    let old = stash.insert(DropCounter(Arc::clone(&drops))).unwrap();
    drop(old);
    assert_eq!(drops.load(Ordering::SeqCst), 3);
}
