// Copyright 2026 The slab-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes random runs of calls on a `Slab`, with what the Rust crate's slab gives and has after each call.
//
// A line is `CALL A B ITEMS = ANSWER NEXT LEFT`. Lists are numbers with commas between them, and `-` is an
// empty list or no answer. NEXT is the key that the next value will have, and LEFT has each key that is in
// use, followed by its value. `new` starts a run.

use slab::{GetDisjointMutError, Slab};
use std::fmt::Write;
use std::panic::{AssertUnwindSafe, catch_unwind};

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limit as u64) as usize
    }
}

fn shown(items: &[usize]) -> String {
    if items.is_empty() {
        return "-".to_string();
    }
    let words: Vec<String> = items.iter().map(|x| x.to_string()).collect();
    words.join(",")
}

fn code(error: GetDisjointMutError) -> usize {
    match error {
        GetDisjointMutError::IndexVacant => 1000,
        GetDisjointMutError::IndexOutOfBounds => 1001,
        GetDisjointMutError::OverlappingIndices => 1002,
    }
}

fn run(random: &mut Random, calls: usize, grows: usize, panics: &mut usize, out: &mut String) {
    let mut s: Slab<usize> = Slab::new();
    writeln!(out, "new 0 0 - = - 0 -").unwrap();
    for _ in 0..calls {
        let end = s.iter().next_back().map_or(0, |(key, _)| key + 1);
        let (mut a, mut b) = (0, 0);
        let mut items: Vec<usize> = Vec::new();
        let mut answer: Vec<usize> = Vec::new();
        // A key that is mostly in range, and may be vacant.
        let some_key = random.below(end + 2);
        let name = match random.below(26 + grows) {
            0 | 1 => {
                a = some_key;
                answer.extend(s.try_remove(a));
                "try_remove"
            }
            2 | 3 if s.contains(some_key) => {
                a = some_key;
                answer.push(s.remove(a));
                "remove"
            }
            4 => {
                a = some_key;
                answer.extend(s.get(a).copied());
                "get"
            }
            5 | 6 => {
                (a, b) = (some_key, random.below(100));
                if let Some(value) = s.get_mut(a) {
                    answer.push(*value);
                    *value = b;
                }
                "get_mut"
            }
            7 => {
                a = some_key;
                answer.push(s.contains(a) as usize);
                "contains"
            }
            8 | 9 => {
                a = random.below(100);
                let entry = s.vacant_entry();
                let key = entry.key();
                answer.push(key);
                let value = entry.insert(a);
                *value += key;
                "vacant_entry"
            }
            10 => {
                // It is dropped without a value.
                answer.push(s.vacant_entry().key());
                "vacant_key"
            }
            11 if random.below(8) == 0 => {
                s.clear();
                "clear"
            }
            12 => {
                (a, b) = (2 + random.below(4), random.below(2));
                s.retain(|key, value| {
                    answer.push(key);
                    answer.push(*value);
                    *value = (*value + 1) % 100;
                    (key + *value) % a != b
                });
                "retain"
            }
            13 | 14 => {
                // It stops at some key, or never.
                a = random.below(end + 2);
                s.compact(|value, from, to| {
                    answer.push(*value);
                    answer.push(from);
                    answer.push(to);
                    *value = (*value + 1) % 100;
                    to != a
                });
                "compact"
            }
            15 => {
                s.shrink_to_fit();
                "shrink_to_fit"
            }
            16 => {
                a = random.below(20);
                s.reserve(a);
                "reserve"
            }
            17 | 18 => {
                items = (0..3).map(|_| random.below(end + 1)).collect();
                match s.get_disjoint_mut([items[0], items[1], items[2]]) {
                    Ok([one, two, three]) => {
                        answer.extend([*one, *two, *three]);
                        std::mem::swap(one, three);
                        *two = (*two + 1) % 100;
                    }
                    Err(error) => answer.push(code(error)),
                }
                "get_disjoint_mut"
            }
            19 => {
                a = some_key;
                b = random.below(end + 2);
                if b == a {
                    b = a + 1;
                }
                // Its documentation says `None` for a key without a value, but it panics if the higher key is past
                // the end. It hasn't changed anything then, so the line has what it should have given.
                let called = catch_unwind(AssertUnwindSafe(|| {
                    if let Some((one, other)) = s.get2_mut(a, b) {
                        answer.extend([*one, *other]);
                        std::mem::swap(one, other);
                    }
                }));
                *panics += called.is_err() as usize;
                "get2_mut"
            }
            20 => {
                for (key, value) in s.iter().rev() {
                    answer.extend([key, *value]);
                }
                "iter_rev"
            }
            21 => {
                // From both ends in turn.
                let mut left = s.clone().into_iter();
                loop {
                    answer.push(left.len());
                    let Some((key, value)) = left.next() else { break };
                    answer.extend([key, value]);
                    let Some((key, value)) = left.next_back() else { break };
                    answer.extend([key, value]);
                }
                "into_iter"
            }
            22 => {
                let mut left = s.iter();
                loop {
                    answer.push(left.len());
                    let Some((key, value)) = left.next_back() else { break };
                    answer.extend([key, *value]);
                    let Some((key, value)) = left.next() else { break };
                    answer.extend([key, *value]);
                }
                "iter_both"
            }
            23 if s.contains(some_key) => {
                (a, b) = (some_key, random.below(100));
                answer.push(s[a]);
                s[a] = b;
                "index"
            }
            _ => {
                a = random.below(100);
                answer.push(s.insert(a));
                "insert"
            }
        };
        let mut left: Vec<usize> = Vec::new();
        for (key, value) in &s {
            left.extend([key, *value]);
        }
        assert_eq!(left.len(), 2 * s.len());
        writeln!(
            out,
            "{name} {a} {b} {} = {} {} {}",
            shown(&items),
            shown(&answer),
            s.vacant_key(),
            shown(&left)
        )
        .unwrap();
    }
}

fn main() {
    let mut random = Random(20261219);
    let mut out = String::new();
    let mut panics = 0;
    std::panic::set_hook(Box::new(|_| ()));
    for _ in 0..3000 {
        run(&mut random, 40, 4, &mut panics, &mut out);
        run(&mut random, 40, 30, &mut panics, &mut out);
    }
    for _ in 0..10 {
        run(&mut random, 400, 20, &mut panics, &mut out);
    }
    print!("{out}");
    eprintln!("{panics} calls of get2_mut panicked, with a key past the end");
}
