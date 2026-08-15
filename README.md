# rust-crates workspace

A Cargo workspace of small, focused crates targeting researched gaps in the Rust
ecosystem.

## Published

| Crate | Description | Deps |
|---|---|---|
| [`anystash`](anystash/) | Modern heterogeneous type map — successor niche of the unmaintained `typemap` | none |

[![crates.io](https://img.shields.io/crates/v/anystash.svg)](https://crates.io/crates/anystash)
[![docs.rs](https://docs.rs/anystash/badge.svg)](https://docs.rs/anystash)

## Planned

Sketched but not yet implemented; add each to `members` in the root
`Cargo.toml` as it lands.

| Crate | Gap it would fill | Deps |
|---|---|---|
| `segfen` | Generic monoid segment tree + Fenwick tree, `no_std` | none |
| `voxelops` | Scientific voxel processing (listed in not-yet-awesome-rust) | none |
| `ogc-gml` | OGC GML 3.2 ↔ geo-types (listed in not-yet-awesome-rust) | quick-xml, geo-types |
| `sentencize` | Sentence segmentation for RAG/NLP pipelines | none |

## Development

```sh
cargo test --workspace      # unit, integration and doc tests
cargo clippy --all-targets  # lints (workspace-wide config in Cargo.toml)
cargo fmt --all             # formatting
cargo doc --open            # render the docs locally
```

Shared package metadata (license, repository, MSRV, lint configuration) lives in
`[workspace.package]` and `[workspace.lints]` in the root `Cargo.toml`; member
crates inherit it with `field.workspace = true`.

## Publishing a crate

```sh
cargo publish -p <crate> --dry-run   # verify packaging
cargo publish -p <crate>             # publish
```

Each crate needs its own `LICENSE-MIT` and `LICENSE-APACHE` copies, since only
the crate directory is packaged into the uploaded `.crate` file.

## License

All crates are dual licensed under MIT or Apache-2.0, at your option.
