# slab-rattle

Storage in [Rattle](https://github.com/anthropics/rattle) that picks a small integer key for each value, with
the interface of the Rust crate [`slab`](https://github.com/tokio-rs/slab). Inserting, finding and removing a
value take constant time, and a removed value's key is used again.

```rust
let mut slab = Slab::new();
let hello = slab.insert("hello");
let world = slab.insert("world");
assert!(slab[hello] == "hello");
slab.remove(hello);
assert!(slab.insert("again") == hello);
```

**Status: proved.** `bazel build` checks the proofs of every contract below, and it passes with Rattle
`3237c1496` on x86-64 Linux. There is no `unsafe`, no axiom and no unproved function in this repository. The
proof rests on Rattle itself, on its standard library and on the contracts.

## What the contracts say

A contract sees a `Slab` as what each key has, from key 0 up, and the list of vacant keys in the order in which
`insert` will use them. [`slab/specs/Lib.antt`](slab/specs/Lib.antt) says what each function does to that. The
contracts promise, for every `T`:

- `insert` gives a key that was vacant, and the value is there afterwards. `get`, `get_mut`, `contains` and
  `slab[key]` then find it, until the key is removed.
- `remove` and `try_remove` take out the value of that key only. `remove` and `slab[key]` panic only if the key
  has no value, and `try_remove` never does.
- `vacant_entry` knows its key before there is a value, and `insert` on it uses that key.
- `get_disjoint_mut` lends a value for each key, each goes back under its own key, and nothing else changes. If
  it fails, it says why for the first key without a value, and the slab is as it was. `get2_mut` panics only if
  its two keys are the same.
- `iter` and `into_iter` give each key that has a value once, with its value, in the order of the keys, or from
  the end. Their `len` is exact.
- `retain` calls its closure once for each value in order, and removes those that it doesn't want. `compact`
  moves values from the end to the lowest vacant keys, and tells its closure of each move first. If the closure
  stops it, that value stays where it was.
- `shrink_to_fit` changes no key of a value.
- No list of vacant keys has a loop or leads to a key in use, nothing overflows or reads outside the memory, and
  every call ends if the closures and the destructors do.

[`slab/specs/Lemmas.antt`](slab/specs/Lemmas.antt) has laws for callers: inserting, changing or removing under
one key leaves what every other key has.

[RUSTSEC-2025-0047](https://rustsec.org/advisories/RUSTSEC-2025-0047.html) reports that `get_disjoint_mut` of
`slab` 0.4.10 compared the keys with the capacity instead of the length, and so lent memory without a value. It is
fixed in 0.4.11. Here, the build refuses code with that error.

## What it doesn't do

- `iter_mut`, `drain`, `Clone`, `Debug`, `FromIterator`, `key_of`, `get_unchecked` and the crate's `serde` and
  `no_std` features are missing. An `iter_mut` that is as lazy as the crate's would have to promise its caller's
  changes before they are made, which Rattle's contracts can't say yet. `retain` can change each value.
- A contract says that the capacity is enough for the values, not how much memory there is.
- The contracts don't say that removed values are dropped. The tests count that.
- The program ends if there is no memory left.

## Tests

The proved program replays 250,010 random calls. After each it compares the answer, the next key and every key
and value with those of the Rust crate 0.4.12. It also counts the drops of `Rc`s.

```sh
bazel build //slab //tests/vector_test
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/slab.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/slab.txt
```

In 1,947 of those calls the Rust crate itself panicked. Its documentation says that `get2_mut` returns `None` if
one of the keys has no value, and panics if the keys are the same. But it also panics if the higher key is
greater than the number of its entries. No memory is at risk. This crate returns `None`, as its contract says.

As a check on the contracts, ten bugs were planted one at a time, and the build refused each of them:

- `get_disjoint_mut` lets a key past the end through, as in the advisory, or two equal keys
- a reused key stays the next one, or a removed entry leads to itself
- `remove` doesn't count down
- `retain` stops after as many keys as there are values
- a stopped `compact`, or a `shrink_to_fit`, keeps the old list of vacant keys
- `next_back` gives a key that is one too high
- `VacantEntry::key` gives the number of values

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

Rattle's compiler runs on x86-64 Linux. Set the path of your Rattle checkout in `MODULE.bazel` first.

## Speed

Nanoseconds for one call, the best of three runs, on a shared cloud machine (Intel Xeon at 2.2 GHz), with 1,000
values of 8 bytes. `rust` is `slab` 0.4.12, compiled by rustc 1.75 with LTO.

| | this | rust |
|:--|--:|--:|
| `insert`, into a new slab | 2.4 | 2.5 |
| `remove`, then `insert` | 2.0 | 1.6 |
| `get` | 1.9 | 1.2 |
| `get_mut` | 1.6 | 2.0 |
| `get_disjoint_mut`, 4 keys | 13.0 | 8.8 |
| `iter`, with 1 in 4 vacant | 1.2 | 1.4 |

`get_disjoint_mut` checks the keys twice, once itself and once in the slice's own method, because that needs no
`unsafe`. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## Licence

MIT or Apache-2.0, as you prefer.
