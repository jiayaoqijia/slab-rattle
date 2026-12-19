// Copyright 2026 The slab-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times a slab. This file also compiles against the Rust crate `slab`, with which it compares: see README.md.

use slab::Slab;
use std::hint::black_box;
use std::time::Instant;

fn report(name: &str, start: Instant, steps: usize) {
    let nanos = start.elapsed().as_nanos() as u64;
    let hundredths = nanos * 100 / steps as u64;
    println!("{:<34} {:>4}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

fn next(state: u64) -> u64 {
    state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)
}

const SIZE: usize = 1000;

// A slab of `SIZE` values, under keys from 0.
fn full() -> Slab<u64> {
    let mut s: Slab<u64> = Slab::with_capacity(SIZE);
    for i in 0..SIZE {
        s.insert(i as u64);
    }
    s
}

// The order of some keys, which is random.
fn order() -> Vec<usize> {
    let mut keys: Vec<usize> = Vec::new();
    let mut state: u64 = 20261219;
    for _ in 0..SIZE {
        state = next(state);
        keys.push((state >> 40) as usize % SIZE);
    }
    keys
}

fn fill() {
    let start = Instant::now();
    for _ in 0..50000 {
        let mut s: Slab<u64> = Slab::with_capacity(SIZE);
        for i in 0..SIZE {
            black_box(s.insert(i as u64));
        }
        black_box(&s);
    }
    report("insert, into a new slab", start, 50000 * SIZE);
}

fn reuse() {
    let mut s = full();
    let keys = order();
    let start = Instant::now();
    for _ in 0..50000 {
        for &key in &keys {
            let value = s.remove(black_box(key));
            black_box(s.insert(value));
        }
    }
    report("remove, then insert", start, 50000 * SIZE);
}

fn look() {
    let s = full();
    let keys = order();
    let mut sum: u64 = 0;
    let start = Instant::now();
    for _ in 0..200000 {
        for &key in &keys {
            if let Some(value) = s.get(black_box(key)) {
                sum = sum.wrapping_add(*value);
            }
        }
    }
    black_box(sum);
    report("get", start, 200000 * SIZE);
}

fn change() {
    let mut s = full();
    let keys = order();
    let start = Instant::now();
    for _ in 0..200000 {
        for &key in &keys {
            if let Some(value) = s.get_mut(black_box(key)) {
                *value = value.wrapping_add(1);
            }
        }
    }
    black_box(&s);
    report("get_mut", start, 200000 * SIZE);
}

fn disjoint() {
    let mut s = full();
    let start = Instant::now();
    for i in 0..50000000usize {
        let key = i % 990;
        if let Ok([a, b, c, d]) = s.get_disjoint_mut(black_box([key, key + 3, key + 5, key + 9])) {
            *a = b.wrapping_add(*c ^ *d);
        }
    }
    black_box(&s);
    report("get_disjoint_mut, 4 keys", start, 50000000);
}

fn walk() {
    let mut s = full();
    for i in 0..SIZE / 4 {
        s.remove(i * 4);
    }
    let left = s.len();
    let mut sum: u64 = 0;
    let start = Instant::now();
    for _ in 0..200000 {
        for (key, value) in black_box(&s) {
            sum = sum.wrapping_add(key as u64 ^ *value);
        }
    }
    black_box(sum);
    report("iter, with 1 in 4 vacant", start, 200000 * left);
}

pub fn all() {
    fill();
    reuse();
    look();
    change();
    disjoint();
    walk();
}
