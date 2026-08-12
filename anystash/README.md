# anystash

A modern, zero-dependency, `#![forbid(unsafe_code)]` heterogeneous type map — the niche once served by the long-unmaintained `typemap` crate.

Store at most one value of each Rust type; retrieve it by type. Useful for HTTP request extensions, plugin registries, DI containers and per-entity data.

- `Stash` — single-threaded, `!Send` values allowed
- `SyncStash` — `Send + Sync` values; the map itself is `Send + Sync`

```rust
use anystash::Stash;

let mut stash = Stash::new();
stash.insert(42u32);
stash.insert("hello");
assert_eq!(stash.get::<u32>(), Some(&42));
```

License: MIT OR Apache-2.0
