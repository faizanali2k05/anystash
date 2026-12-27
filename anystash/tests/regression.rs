//! Regression tests for both variants of the public type-map API.

use anystash::{Stash, SyncStash};

macro_rules! exercise_map {
    ($module:ident, $stash:ident) => {
        mod $module {
            use super::*;
            use std::any::TypeId;
            use std::collections::HashSet;
            use std::panic::{catch_unwind, AssertUnwindSafe};
            use std::sync::{
                atomic::{AtomicUsize, Ordering},
                Arc,
            };

            #[test]
            fn non_overwriting_insert_returns_original_value() {
                let mut stash = $stash::new();
                let inserted = stash.try_insert(String::from("initial")).unwrap();
                inserted.push('!');
                assert_eq!(
                    stash.try_insert(String::from("replacement")),
                    Err(String::from("replacement"))
                );
                assert_eq!(stash.get::<String>().map(String::as_str), Some("initial!"));
                assert_eq!(stash.len(), 1);
                assert_eq!(stash.get_or_insert(8u32), &8);
                assert_eq!(stash.get_or_insert(9u32), &8);
            }

            #[test]
            fn fallible_initializer_preserves_state_and_retries() {
                let mut stash = $stash::new();
                stash.insert(17u8);
                let mut calls = 0;
                let result = stash.get_or_try_insert_with(|| {
                    calls += 1;
                    Err::<String, _>("failed")
                });
                assert_eq!(result, Err("failed"));
                assert!(!stash.contains::<String>());
                assert_eq!(stash.get::<u8>(), Some(&17));
                let value = stash
                    .get_or_try_insert_with(|| {
                        calls += 1;
                        Ok::<_, &str>(String::from("ready"))
                    })
                    .unwrap();
                value.push('!');
                let value = stash
                    .get_or_try_insert_with(|| {
                        calls += 1;
                        Err::<String, _>("must not run")
                    })
                    .unwrap();
                assert_eq!(value, "ready!");
                assert_eq!(calls, 2);
                assert_eq!(stash.len(), 2);
            }

            #[test]
            fn panicking_initializer_leaves_map_usable() {
                let mut stash = $stash::new();
                stash.insert(22u32);
                let result = catch_unwind(AssertUnwindSafe(|| {
                    stash.get_or_insert_with::<String>(|| panic!("initializer"));
                }));
                assert!(result.is_err());
                assert!(!stash.contains::<String>());
                assert_eq!(stash.get::<u32>(), Some(&22));
                assert_eq!(stash.get_or_insert(String::from("retry")), "retry");
            }

            #[test]
            fn append_replaces_duplicates_and_empties_source() {
                let mut target = $stash::new();
                target.insert(1u32);
                target.insert(false);
                let mut source = $stash::with_capacity(32);
                source.insert(2u32);
                source.insert(String::from("incoming"));
                let source_capacity = source.capacity();
                target.append(&mut source);
                assert_eq!(target.len(), 3);
                assert_eq!(target.get::<u32>(), Some(&2));
                assert_eq!(target.get::<bool>(), Some(&false));
                assert_eq!(target.get::<String>().map(String::as_str), Some("incoming"));
                assert!(source.is_empty());
                assert!(source.capacity() >= source_capacity);
                source.insert(3u32);
                assert_eq!(source.get::<u32>(), Some(&3));
                assert_eq!(target.get::<u32>(), Some(&2));
                target.append(&mut $stash::new());
                assert_eq!(target.len(), 3);
            }

            #[test]
            fn capacity_and_type_ids_track_distinct_values() {
                let mut stash = $stash::with_capacity(64);
                let initial_capacity = stash.capacity();
                stash.insert(1u32);
                stash.insert(2u32);
                stash.insert("hello");
                stash.insert(());
                let expected = HashSet::from([
                    TypeId::of::<u32>(),
                    TypeId::of::<&str>(),
                    TypeId::of::<()>(),
                ]);
                assert_eq!(stash.type_ids().len(), 3);
                assert_eq!(stash.type_ids().collect::<HashSet<_>>(), expected);
                assert_eq!(stash.capacity(), initial_capacity);
                stash.reserve(initial_capacity + 1);
                assert!(stash.capacity() > initial_capacity);
                assert!(stash.try_reserve(usize::MAX).is_err());
                stash.try_reserve(8).unwrap();
                stash.shrink_to_fit();
                assert_eq!(stash.len(), 3);
                assert_eq!(stash.type_ids().collect::<HashSet<_>>(), expected);
                stash.remove::<&str>();
                assert!(!stash.type_ids().any(|id| id == TypeId::of::<&str>()));
                stash.clear();
                assert_eq!(stash.type_ids().len(), 0);
            }

            #[test]
            fn replacement_and_append_drop_exactly_once() {
                #[derive(Debug)]
                struct Counter(Arc<AtomicUsize>);

                impl Drop for Counter {
                    fn drop(&mut self) {
                        self.0.fetch_add(1, Ordering::SeqCst);
                    }
                }

                let drops = Arc::new(AtomicUsize::new(0));
                let mut target = $stash::new();
                target.insert(Counter(Arc::clone(&drops)));
                let old = target.insert(Counter(Arc::clone(&drops))).unwrap();
                assert_eq!(drops.load(Ordering::SeqCst), 0);
                drop(old);
                assert_eq!(drops.load(Ordering::SeqCst), 1);
                let rejected = target.try_insert(Counter(Arc::clone(&drops))).unwrap_err();
                assert_eq!(drops.load(Ordering::SeqCst), 1);
                drop(rejected);
                assert_eq!(drops.load(Ordering::SeqCst), 2);
                let mut source = $stash::new();
                source.insert(Counter(Arc::clone(&drops)));
                target.append(&mut source);
                assert_eq!(drops.load(Ordering::SeqCst), 3);
                drop(source);
                assert_eq!(drops.load(Ordering::SeqCst), 3);
                drop(target);
                assert_eq!(drops.load(Ordering::SeqCst), 4);
            }

            #[test]
            fn supports_boxed_and_zero_sized_types() {
                #[derive(Debug, PartialEq)]
                struct Marker;

                let mut stash = $stash::new();
                stash.insert(Box::new(42u32));
                stash.insert(Marker);
                assert_eq!(stash.get::<Box<u32>>().map(|v| **v), Some(42));
                assert_eq!(stash.try_insert(Marker), Err(Marker));
                assert_eq!(stash.remove::<Marker>(), Some(Marker));
                assert_eq!(stash.remove::<Box<u32>>(), Some(Box::new(42)));
            }
        }
    };
}

exercise_map!(local, Stash);
exercise_map!(shared, SyncStash);

#[test]
fn non_send_values_work_with_new_apis() {
    use std::rc::Rc;

    let mut stash = Stash::new();
    let value = Rc::new(String::from("local"));
    stash.try_insert(Rc::clone(&value)).unwrap();
    let mut other = Stash::new();
    other
        .get_or_try_insert_with(|| Ok::<_, ()>(Rc::new(String::from("new"))))
        .unwrap();
    stash.append(&mut other);
    assert_eq!(stash.get::<Rc<String>>().unwrap().as_str(), "new");
    assert_eq!(Rc::strong_count(&value), 1);
}
