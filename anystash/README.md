# anystash

[![crates.io](https://img.shields.io/crates/v/anystash.svg)](https://crates.io/crates/anystash)
[![docs.rs](https://docs.rs/anystash/badge.svg)](https://docs.rs/anystash)
[![CI](https://github.com/faizanali2k05/anystash/actions/workflows/ci.yml/badge.svg)](https://github.com/faizanali2k05/anystash/actions/workflows/ci.yml)
[![license](https://img.shields.io/crates/l/anystash.svg)](#license)

A modern, zero-dependency, zero-`unsafe` **heterogeneous type map** for Rust.

Store at most one value of each type; retrieve it by type. This is the building
block behind HTTP request extensions, plugin registries, dependency-injection
containers and per-entity data — an alternative to the [`typemap`] crate without requiring a key trait.

```toml
[dependencies]
anystash = "0.1.1"
```

## Example

```rust
use anystash::Stash;

#[derive(Debug, PartialEq)]
struct Config { retries: u32 }

let mut stash = Stash::new();
stash.insert(Config { retries: 3 });
stash.insert("hello");

assert_eq!(stash.get::<Config>(), Some(&Config { retries: 3 }));
assert_eq!(stash.get::<&str>(), Some(&"hello"));

stash.get_mut::<Config>().unwrap().retries = 5;
assert_eq!(stash.remove::<Config>(), Some(Config { retries: 5 }));
```

## Choosing a map

Both types expose an identical API and differ only in the bound on stored values.

| Type        | Value bound             | Map is `Send + Sync` | Use when                                  |
|-------------|-------------------------|----------------------|-------------------------------------------|
| `Stash`     | `'static`               | no                   | Single-threaded; values may be `!Send`    |
| `SyncStash` | `'static + Send + Sync` | yes                  | Shared across threads, using a lock for shared mutation |

Prefer `Stash` unless the map must cross a thread boundary — it accepts strictly
more types, including `Rc` and `RefCell`.

## API

| Method                       | Description                                        |
|------------------------------|----------------------------------------------------|
| `new` / `with_capacity`      | Create an empty map                                |
| `insert(value)`              | Store a value, returning any previous one          |
| `get::<T>` / `get_mut::<T>`  | Borrow the stored value of type `T`                |
| `get_or_default::<T>`        | Borrow, inserting `T::default()` if absent         |
| `get_or_insert(value)`       | Borrow, inserting the supplied value if absent    |
| `try_insert(value)`          | Insert only if absent; return the incoming value on conflict |
| `get_or_try_insert_with(f)`  | Lazily initialize with a fallible closure          |
| `get_or_insert_with(f)`      | Borrow, inserting `f()` if absent                  |
| `remove::<T>`                | Take the value of type `T` back out                |
| `contains::<T>`              | Test whether a value of type `T` is present        |
| `len` / `is_empty` / `clear` | Inspect or empty the map                           |
| `append(&mut other)`         | Move values from another stash; incoming types win |
| `type_ids()`                 | Iterate over stored `TypeId`s in arbitrary order   |
| `capacity` / `reserve` / `try_reserve` / `shrink_to_fit` | Manage map bucket allocation |

## Fallible and non-overwriting initialization

```rust
use anystash::Stash;

let mut stash = Stash::new();
let value = stash.get_or_try_insert_with(|| Ok::<_, &str>(42u32)).unwrap();
assert_eq!(*value, 42);

// An existing value is never replaced by try_insert.
assert_eq!(stash.try_insert(99u32), Err(99));
assert_eq!(stash.get::<u32>(), Some(&42));

// An error leaves the type absent and allows a later retry.
assert_eq!(
    stash.get_or_try_insert_with(|| Err::<String, _>("not ready")),
    Err("not ready"),
);
assert!(!stash.contains::<String>());
```

## Merging and inspecting maps

```rust
use anystash::Stash;
use std::any::TypeId;

let mut base = Stash::new();
base.insert(1u32);
let mut overrides = Stash::new();
overrides.insert(2u32);
overrides.insert("enabled");

base.append(&mut overrides);
assert_eq!(base.get::<u32>(), Some(&2));
assert!(overrides.is_empty());
assert!(base.type_ids().any(|id| id == TypeId::of::<&str>()));
```

Incoming values replace any existing value of the same type; the source is
emptied while retaining its allocation. Type IDs are for runtime inspection,
not serialization or cross-version persistence.

## The newtype pattern

Lookup is keyed by type, so two logically distinct values sharing a type collide.
Wrap them to keep them apart:

```rust
use anystash::Stash;

struct RequestId(String);
struct TraceId(String);

let mut stash = Stash::new();
stash.insert(RequestId("req-1".into()));
stash.insert(TraceId("trace-9".into()));

assert_eq!(stash.len(), 2); // two `String`s coexist
```

## Why anystash

- **No dependencies.** Nothing beyond `std` — minimal build time and supply-chain surface.
- **No `unsafe`.** `#![forbid(unsafe_code)]`; downcasting goes through `std::any`.
- **No trait to implement.** Unlike `typemap`, values need no `Key` impl — any
  `'static` type works, including types from other crates.
- **Documented.** Every public method carries a compiling example.

## Performance

Lazy initialization uses one hash-map entry lookup instead of a second lookup.
Replacing an existing type reuses its box. New non-zero-sized values still
allocate a box; the capacity methods manage hash-map buckets, not value boxes.
There is no promise of a particular lookup speed or iteration order.

The included benchmark reports per-operation timings for lookups, replacement,
and lazy initialization. Run it on your own machine:

```sh
cargo bench -p anystash --bench operations --locked
```

## Examples

```sh
cargo run -p anystash --example request_extensions
```

Shows middleware layers attaching typed data to a request without knowing about
one another.

See [CHANGELOG.md](CHANGELOG.md) for release history.

## Minimum supported Rust version

Rust **1.75**. An MSRV bump is treated as a breaking change and will come with a
minor version bump before 1.0.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

[`typemap`]: https://crates.io/crates/typemap
