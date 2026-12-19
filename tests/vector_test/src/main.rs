// Copyright 2026 The slab-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Replays the runs of calls in the files named on the command line, which tests/oracle wrote. It compares
// what each call gives and leaves with what the Rust crate's slab gave and had.

use slab::GetDisjointMutError;
use slab::Slab;
use std::mem;
use std::rc::Rc;

struct Call<'a> {
    name: &'a [u8],
    a: usize,
    b: usize,
    items: Vec<usize>,
    answer: Vec<usize>,
    next: usize,
    left: Vec<usize>,
}

fn number(shown: &[u8]) -> usize {
    let mut n = 0;
    for &c in shown {
        n = n * 10 + (c - b'0') as usize;
    }
    n
}

fn numbers(shown: &[u8]) -> Vec<usize> {
    let mut all: Vec<usize> = Vec::new();
    if shown == b"-" {
        return all;
    }
    let mut start = 0;
    let mut i = 0;
    while i <= shown.len() {
        if i == shown.len() || shown[i] == b',' {
            all.push(number(&shown[start..i]));
            start = i + 1;
        }
        i += 1;
    }
    all
}

// The words of a line.
fn words(line: &[u8]) -> Vec<&[u8]> {
    let mut all: Vec<&[u8]> = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i <= line.len() {
        if i == line.len() || line[i] == b' ' {
            all.push(&line[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    all
}

fn call_of<'a>(line: &'a [u8]) -> Call<'a> {
    let w = words(line);
    Call {
        name: w[0],
        a: number(w[1]),
        b: number(w[2]),
        items: numbers(w[3]),
        answer: numbers(w[5]),
        next: number(w[6]),
        left: numbers(w[7]),
    }
}

fn code(error: GetDisjointMutError) -> usize {
    match error {
        GetDisjointMutError::IndexVacant => 1000,
        GetDisjointMutError::IndexOutOfBounds => 1001,
        GetDisjointMutError::OverlappingIndices => 1002,
    }
}

// Every key and value, in order.
fn contents(s: &Slab<usize>) -> Vec<usize> {
    let mut all: Vec<usize> = Vec::new();
    for (key, value) in s {
        all.push(key);
        all.push(*value);
    }
    all
}

fn copied(s: &Slab<usize>) -> Slab<usize> {
    let left = s.iter();
    let mut copy: Slab<usize> = Slab::new();
    // Every key up to the last is used once, and then those that should be vacant are removed.
    let mut vacant: Vec<usize> = Vec::new();
    for (key, value) in left {
        while copy.vacant_key() < key {
            vacant.push(copy.insert(0));
        }
        copy.insert(*value);
    }
    for key in vacant {
        copy.remove(key);
    }
    copy
}

fn do_call(s: &mut Slab<usize>, call: &Call) -> Vec<usize> {
    let mut answer: Vec<usize> = Vec::new();
    let (name, a, b) = (call.name, call.a, call.b);
    if name == b"new" {
        *s = Slab::new();
    } else if name == b"insert" {
        answer.push(s.insert(a));
    } else if name == b"try_remove" {
        if let Some(value) = s.try_remove(a) {
            answer.push(value);
        }
    } else if name == b"remove" {
        answer.push(s.remove(a));
    } else if name == b"get" {
        if let Some(value) = s.get(a) {
            answer.push(*value);
        }
    } else if name == b"get_mut" {
        if let Some(value) = s.get_mut(a) {
            answer.push(*value);
            *value = b;
        }
    } else if name == b"contains" {
        answer.push(s.contains(a) as usize);
    } else if name == b"vacant_entry" {
        let entry = s.vacant_entry();
        let key = entry.key();
        answer.push(key);
        let value = entry.insert(a);
        *value += key;
    } else if name == b"vacant_key" {
        answer.push(s.vacant_entry().key());
    } else if name == b"clear" {
        s.clear();
    } else if name == b"retain" {
        s.retain(|key: usize, value: &mut usize| {
            answer.push(key);
            answer.push(*value);
            *value = (*value + 1) % 100;
            (key + *value) % a != b
        });
    } else if name == b"compact" {
        s.compact(|value: &mut usize, from: usize, to: usize| {
            answer.push(*value);
            answer.push(from);
            answer.push(to);
            *value = (*value + 1) % 100;
            to != a
        });
    } else if name == b"shrink_to_fit" {
        s.shrink_to_fit();
    } else if name == b"reserve" {
        s.reserve(a);
        assert!(s.capacity() >= s.len() + a);
    } else if name == b"get_disjoint_mut" {
        match s.get_disjoint_mut([call.items[0], call.items[1], call.items[2]]) {
            Ok([one, two, three]) => {
                answer.push(*one);
                answer.push(*two);
                answer.push(*three);
                mem::swap(one, three);
                *two = (*two + 1) % 100;
            }
            Err(error) => answer.push(code(error)),
        }
    } else if name == b"get2_mut" {
        if let Some((one, other)) = s.get2_mut(a, b) {
            answer.push(*one);
            answer.push(*other);
            mem::swap(one, other);
        }
    } else if name == b"iter_rev" {
        for (key, value) in s.iter().rev() {
            answer.push(key);
            answer.push(*value);
        }
    } else if name == b"into_iter" {
        let mut left = copied(s).into_iter();
        loop {
            answer.push(left.len());
            let Some((key, value)) = left.next() else { break };
            answer.push(key);
            answer.push(value);
            let Some((key, value)) = left.next_back() else { break };
            answer.push(key);
            answer.push(value);
        }
    } else if name == b"iter_both" {
        let mut left = s.iter();
        loop {
            answer.push(left.len());
            let Some((key, value)) = left.next_back() else { break };
            answer.push(key);
            answer.push(*value);
            let Some((key, value)) = left.next() else { break };
            answer.push(key);
            answer.push(*value);
        }
    } else if name == b"index" {
        answer.push(s[a]);
        s[a] = b;
    } else {
        panic!("no such call");
    }
    answer
}

fn passes(s: &mut Slab<usize>, call: &Call) -> bool {
    let answer = do_call(s, call);
    answer == call.answer
        && s.vacant_key() == call.next
        && contents(s) == call.left
        && s.len() == call.left.len() / 2
        && s.is_empty() == call.left.is_empty()
        && s.capacity() >= s.len()
}

fn replay(data: &[u8]) -> (usize, usize) {
    let mut s: Slab<usize> = Slab::new();
    let (mut passed, mut failed) = (0, 0);
    let mut start = 0;
    let mut i = 0;
    while i < data.len() {
        if data[i] == b'\n' {
            let line = &data[start..i];
            let call = call_of(line);
            if passes(&mut s, &call) {
                passed += 1;
            } else {
                failed += 1;
                if failed <= 10 {
                    println!("failed: {}", String::from_utf8_lossy(line));
                }
            }
            start = i + 1;
        }
        i += 1;
    }
    (passed, failed)
}

// Counts the clones of an `Rc` that are alive, so a value that is dropped twice or never shows.
fn counts() {
    let one = Rc::new(7u32);
    {
        let mut s: Slab<Rc<u32>> = Slab::with_capacity(4);
        assert!(s.capacity() >= 4);
        for _ in 0..10 {
            s.insert(one.clone());
        }
        assert!(Rc::strong_count(&one) == 11);
        drop(s.remove(2));
        assert!(s.try_remove(2).is_none());
        assert!(s.try_remove(10).is_none());
        assert!(Rc::strong_count(&one) == 10);
        s.vacant_entry().insert(one.clone());
        assert!(s.contains(2) && s.len() == 10);
        s.retain(|key: usize, _: &mut Rc<u32>| key % 3 != 0);
        assert!(s.len() == 6);
        assert!(Rc::strong_count(&one) == 7);
        s.compact(|_: &mut Rc<u32>, _: usize, _: usize| true);
        assert!(s.len() == 6 && s.vacant_key() == 6);
        assert!(Rc::strong_count(&one) == 7);
        let mut left = s.into_iter();
        drop(left.next());
        drop(left.next_back());
        assert!(left.len() == 4);
        assert!(Rc::strong_count(&one) == 5);
        drop(left);
        assert!(Rc::strong_count(&one) == 1);

        let mut s: Slab<Rc<u32>> = Slab::new();
        s.insert(one.clone());
        s.insert(one.clone());
        s.clear();
        assert!(s.is_empty() && Rc::strong_count(&one) == 1);
        s.insert(one.clone());
    }
    assert!(Rc::strong_count(&one) == 1);
}

// RUSTSEC-2025-0047: slab 0.4.10 compared the keys with the capacity, not with the number of entries, and so
// lent memory that was never written.
fn past_the_end() {
    let mut s: Slab<u64> = Slab::with_capacity(16);
    s.insert(1);
    s.insert(2);
    assert!(s.capacity() >= 16);
    assert!(matches!(s.get_disjoint_mut([0, 5]), Err(GetDisjointMutError::IndexOutOfBounds)));
    assert!(s.get2_mut(0, 5).is_none());
    assert!(s.get_disjoint_mut([0, 1]).is_ok());
}

fn main() {
    counts();
    past_the_end();

    let (mut passed, mut failed) = (0, 0);
    for path in std::env::args().skip(1) {
        let data = std::fs::read(&path).unwrap();
        let (p, f) = replay(&data);
        passed += p;
        failed += f;
    }
    println!("vector_test: {passed} passed, {failed} failed");
    if failed > 0 {
        std::process::exit(1);
    }
}
