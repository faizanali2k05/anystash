//! Dependency-free microbenchmark for common stash operations.

use anystash::{Stash, SyncStash};
use std::{hint::black_box, time::Instant};

fn measure(name: &str, rounds: u32, mut operation: impl FnMut(u32)) {
    let start = Instant::now();
    for i in 0..rounds {
        operation(black_box(i));
    }
    let ns_per_op = start.elapsed().as_secs_f64() * 1e9 / f64::from(rounds);
    println!("{name}: {ns_per_op:.2} ns/op ({rounds} iterations)");
}

fn main() {
    let rounds = 200_000;
    let mut stash = Stash::new();
    stash.insert(42u32);
    measure("Stash get hit", rounds, |_| {
        black_box(stash.get::<u32>());
    });
    measure("Stash get miss", rounds, |_| {
        black_box(stash.get::<u64>());
    });
    measure("Stash replace", rounds, |i| {
        black_box(stash.insert(i));
    });
    measure("Stash lazy initializer hit", rounds, |i| {
        black_box(stash.get_or_insert_with(|| i));
    });

    let mut sync_stash = SyncStash::new();
    sync_stash.insert(42u32);
    measure("SyncStash get hit", rounds, |_| {
        black_box(sync_stash.get::<u32>());
    });
    measure("SyncStash replace", rounds, |i| {
        black_box(sync_stash.insert(i));
    });
}
