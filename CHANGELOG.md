# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-08-15

Initial release.

### Added

- `Stash` — single-threaded heterogeneous type map; values need only be `'static`,
  so `!Send` types such as `Rc` and `RefCell` are accepted.
- `SyncStash` — thread-safe variant requiring `Send + Sync` values, making the map
  itself `Send + Sync`.
- Core API on both types: `new`, `with_capacity`, `insert`, `get`, `get_mut`,
  `get_or_default`, `get_or_insert_with`, `remove`, `contains`, `len`, `is_empty`
  and `clear`.
- `Debug` and `Default` implementations for both maps.

### Notes

- Zero dependencies and `#![forbid(unsafe_code)]`.
- Minimum supported Rust version: 1.75.

[Unreleased]: https://github.com/faizanali2k05/anystash/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/faizanali2k05/anystash/releases/tag/v0.1.0
