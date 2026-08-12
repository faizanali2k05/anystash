//! # anystash
//!
//! A modern, zero-dependency, `#![forbid(unsafe_code)]` heterogeneous type map.
//!
//! Store at most one value of each Rust type, retrieve it by type. This is the
//! classic building block behind HTTP request extensions, plugin registries,
//! dependency-injection containers and per-entity data — a niche previously
//! served by the long-unmaintained `typemap` crate.
//!
//! Two flavors are provided:
//! - [`Stash`] — single-threaded (`!Send` values allowed)
//! - [`SyncStash`] — values must be `Send + Sync`; the map itself is `Send + Sync`
//!
//! ```
//! use anystash::Stash;
//!
//! #[derive(Debug, PartialEq)]
//! struct Config { retries: u32 }
//!
//! let mut stash = Stash::new();
//! stash.insert(Config { retries: 3 });
//! stash.insert("hello");
//!
//! assert_eq!(stash.get::<Config>(), Some(&Config { retries: 3 }));
//! assert_eq!(stash.get::<&str>(), Some(&"hello"));
//! assert_eq!(stash.len(), 2);
//!
//! stash.get_mut::<Config>().unwrap().retries = 5;
//! assert_eq!(stash.remove::<Config>(), Some(Config { retries: 5 }));
//! assert!(stash.get::<Config>().is_none());
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::fmt;

macro_rules! define_stash {
    ($(#[$doc:meta])* $name:ident, $bound:tt $(+ $bounds:tt)*) => {
        $(#[$doc])*
        #[derive(Default)]
        pub struct $name {
            map: HashMap<TypeId, Box<dyn $bound $(+ $bounds)*>>,
        }

        impl $name {
            /// Creates an empty map.
            #[must_use]
            pub fn new() -> Self {
                Self { map: HashMap::new() }
            }

            /// Creates an empty map with at least the specified capacity.
            #[must_use]
            pub fn with_capacity(capacity: usize) -> Self {
                Self { map: HashMap::with_capacity(capacity) }
            }

            /// Inserts a value, returning the previous value of the same type, if any.
            pub fn insert<T: $bound $(+ $bounds)*>(&mut self, value: T) -> Option<T> {
                self.map
                    .insert(TypeId::of::<T>(), Box::new(value))
                    .and_then(|b| b.into_any().downcast().ok().map(|b| *b))
            }

            /// Returns a reference to the value of type `T`, if present.
            #[must_use]
            pub fn get<T: $bound $(+ $bounds)*>(&self) -> Option<&T> {
                self.map
                    .get(&TypeId::of::<T>())
                    .and_then(|b| (**b).as_any().downcast_ref())
            }

            /// Returns a mutable reference to the value of type `T`, if present.
            #[must_use]
            pub fn get_mut<T: $bound $(+ $bounds)*>(&mut self) -> Option<&mut T> {
                self.map
                    .get_mut(&TypeId::of::<T>())
                    .and_then(|b| (**b).as_any_mut().downcast_mut())
            }

            /// Returns a reference to the value of type `T`, inserting `T::default()`
            /// first if absent.
            pub fn get_or_default<T: $bound $(+ $bounds)* + Default>(&mut self) -> &mut T {
                self.get_or_insert_with(T::default)
            }

            /// Returns a mutable reference to the value of type `T`, inserting the
            /// result of `f()` first if absent.
            pub fn get_or_insert_with<T: $bound $(+ $bounds)*>(
                &mut self,
                f: impl FnOnce() -> T,
            ) -> &mut T {
                self.map
                    .entry(TypeId::of::<T>())
                    .or_insert_with(|| Box::new(f()));
                // The entry above guarantees presence and correct type.
                self.get_mut::<T>().expect("value just ensured")
            }

            /// Removes and returns the value of type `T`, if present.
            pub fn remove<T: $bound $(+ $bounds)*>(&mut self) -> Option<T> {
                self.map
                    .remove(&TypeId::of::<T>())
                    .and_then(|b| b.into_any().downcast().ok().map(|b| *b))
            }

            /// Returns `true` if a value of type `T` is present.
            #[must_use]
            pub fn contains<T: $bound $(+ $bounds)*>(&self) -> bool {
                self.map.contains_key(&TypeId::of::<T>())
            }

            /// Number of stored values (one per distinct type).
            #[must_use]
            pub fn len(&self) -> usize {
                self.map.len()
            }

            /// Returns `true` if the map holds no values.
            #[must_use]
            pub fn is_empty(&self) -> bool {
                self.map.is_empty()
            }

            /// Removes all values.
            pub fn clear(&mut self) {
                self.map.clear();
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.debug_struct(stringify!($name))
                    .field("len", &self.len())
                    .finish_non_exhaustive()
            }
        }
    };
}

/// Object-safe helper trait: upcast to `dyn Any`.
trait AsAny: Any {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
    fn into_any(self: Box<Self>) -> Box<dyn Any>;
}

impl<T: Any> AsAny for T {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
}

define_stash!(
    /// A single-threaded heterogeneous map. Values need only be `'static`.
    Stash,
    AsAny
);

define_stash!(
    /// A thread-safe heterogeneous map. Values must be `Send + Sync`, making
    /// the map itself `Send + Sync` and safe to share behind a lock or `Arc`.
    SyncStash,
    AsAny + Send + Sync
);

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Default, Clone)]
    struct Counter(u64);

    #[test]
    fn insert_get_remove_roundtrip() {
        let mut s = Stash::new();
        assert!(s.is_empty());
        assert_eq!(s.insert(Counter(1)), None);
        assert_eq!(s.insert(Counter(2)), Some(Counter(1)));
        assert_eq!(s.get::<Counter>(), Some(&Counter(2)));
        assert!(s.contains::<Counter>());
        assert_eq!(s.remove::<Counter>(), Some(Counter(2)));
        assert!(!s.contains::<Counter>());
    }

    #[test]
    fn distinct_types_coexist() {
        let mut s = Stash::new();
        s.insert(1u8);
        s.insert(1u16);
        s.insert(String::from("x"));
        assert_eq!(s.len(), 3);
        assert_eq!(s.get::<u8>(), Some(&1));
        assert_eq!(s.get::<u16>(), Some(&1));
        assert_eq!(s.get::<String>().map(String::as_str), Some("x"));
    }

    #[test]
    fn get_or_default_and_with() {
        let mut s = Stash::new();
        s.get_or_default::<Counter>().0 += 10;
        assert_eq!(s.get::<Counter>(), Some(&Counter(10)));
        let v = s.get_or_insert_with(|| String::from("seed"));
        v.push('!');
        assert_eq!(s.get::<String>().map(String::as_str), Some("seed!"));
    }

    #[test]
    fn non_send_values_allowed_in_stash() {
        use std::rc::Rc;
        let mut s = Stash::new();
        s.insert(Rc::new(5u32));
        assert_eq!(**s.get::<Rc<u32>>().unwrap(), 5);
    }

    #[test]
    fn sync_stash_is_send_sync_and_shareable() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<SyncStash>();

        let mut s = SyncStash::new();
        s.insert(Counter(7));
        let s = std::sync::Arc::new(std::sync::Mutex::new(s));
        let s2 = s.clone();
        std::thread::spawn(move || {
            assert_eq!(s2.lock().unwrap().get::<Counter>(), Some(&Counter(7)));
        })
        .join()
        .unwrap();
    }

    #[test]
    fn clear_empties_map() {
        let mut s = Stash::new();
        s.insert(1u8);
        s.insert("a");
        s.clear();
        assert!(s.is_empty());
    }
}
