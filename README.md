<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">slab-rattle</h1>

<p align="center">
  <strong>A slab of values with stable keys, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/tokio-rs/slab"><code>slab</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20slab%200.4.12-250%2C010%20calls-blue" alt="tested against slab 0.4.12: 250,010 calls" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/tokio-rs/slab"><img src="https://img.shields.io/badge/port%20of-slab-dea584?logo=rust&amp;logoColor=white" alt="port of: slab" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

A slab stores values and picks a small integer key for each. Inserting, finding and removing a value take constant
time, and a removed value's key is used again. Event loops and connection pools use one to refer to their entries.

```rust
use slab::Slab;

let mut slab = Slab::new();
let hello = slab.insert("hello");
let world = slab.insert("world");
assert!(slab[hello] == "hello");

slab.remove(hello);
assert!(!slab.contains(hello));
assert!(slab.insert("again") == hello);  // the key is used again

for (key, value) in &slab {
    println!("{key}: {value}");
}
```

| Claim | Basis |
|:--|:--|
| Each function does what its contract says, and nothing reads or writes memory that it shouldn't | **Proved**, for every input |
| It behaves as the Rust crate does, on 250,010 random calls | **Tested** |
| How long a call takes, how much memory it uses, and what its timing gives away | **No claim** |

## Features

- **Proved for every `T`**: each function does what its contract says, for all inputs and not only for tested ones.
- **No `unsafe`**: not even in `get_disjoint_mut`, which lends several values at once.
- **Every call ends**, if the closures and destructors that you pass in do.
- **The interface of the Rust crate**, without [a few parts](#what-is-missing).
- **About as fast** as the Rust crate in most [benchmarks](#benchmarks).

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/slab-rattle.git
cd slab-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/slab.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/slab.txt
```

The first build also checks the proofs of Rattle's standard library, and took 29 minutes on 8 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "slab_rattle")
local_path_override(module_name = "slab_rattle", path = "../slab-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@slab_rattle//slab",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees a `Slab` as
what each key has, from key 0 up, and the list of vacant keys in the order in which `insert` will use them.
[`slab/specs/Lib.antt`](slab/specs/Lib.antt) says what each function does to that.

```mermaid
flowchart LR
    src["<b>slab/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>slab/specs</b><br/>what the contracts mean"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>slab/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `insert` | The key was vacant, and the value is there afterwards. |
| `get`, `get_mut`, `contains`, `slab[key]` | They find the value until its key is removed. `slab[key]` panics only if there is none. |
| `remove`, `try_remove` | They take out the value of that key only. `remove` panics only if there is none, and `try_remove` never does. |
| `vacant_entry` | It knows its key before there is a value, and `insert` on it uses that key. |
| `get_disjoint_mut` | It lends a value for each key, each goes back under its own key, and nothing else changes. If it fails, it says why, and the slab is as it was. |
| `get2_mut` | The same for two keys. It panics only if they are equal. |
| `iter`, `into_iter` | They give each value once with its key, in the order of the keys or from the end. Their `len` is exact. |
| `retain` | It calls its closure once for each value in order, and removes those that it doesn't want. |
| `compact` | It moves values from the end to the lowest vacant keys, and tells its closure of each move first. If the closure stops it, that value stays where it was. |
| `shrink_to_fit` | No value's key changes. |

The list of vacant keys never has a loop or leads to a key in use, nothing overflows, and nothing reads outside its
memory. [`slab/specs/Lemmas.antt`](slab/specs/Lemmas.antt) has laws for callers: inserting, changing or removing under
one key leaves what every other key has.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the ones in [`slab/src`](slab/src) and the 220 lines of [`slab/specs/Lib.antt`](slab/specs/Lib.antt).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, how much memory it uses or what can be learnt from its timing. A
program can still end because it has no stack or heap left. Nor do the contracts
say that removed values are dropped. The tests count that.
[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

### A bug that can't happen here

[RUSTSEC-2025-0047](https://rustsec.org/advisories/RUSTSEC-2025-0047.html) reports that `get_disjoint_mut` of `slab`
0.4.10 compared the keys with the capacity instead of the length, and so lent memory without a value. It was fixed in
0.4.11. Here, the build refuses code with that error.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 512 | 260 | 2,626 |

That is about five lines of proof for each line of code. Most of them are about the list of vacant keys: that it has each
vacant key once, and that this is still so after every function. A reader can skip them, since the build checks them.
The contracts and the specification have to be read.

## Design

A slab is one `Vec` of entries, and a key is an index into it. The vacant entries form a list: each has the key of the
next one, and the slab has the first. So `insert` needs no search.

```mermaid
flowchart LR
    next(["next = 3"]) --> e3
    subgraph entries["entries, a Vec"]
        direction LR
        e0["<b>0</b><br/>Occupied<br/>'hello'"]
        e1["<b>1</b><br/>Vacant<br/>next = 4"]
        e2["<b>2</b><br/>Occupied<br/>'world'"]
        e3["<b>3</b><br/>Vacant<br/>next = 1"]
    end
    e3 --> e1
    e1 --> push(["4, the length:<br/>push a new entry"])
    classDef used fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef free fill:#f1f3f5,stroke:#868e96,color:#1b1b1b
    class e0,e2 used
    class e1,e3 free
```

Here `insert` will use key 3, then 1, then 4. The proof shows that this list has each vacant key exactly once and
always ends, after every function.

## API

| Part | Available |
|:--|:--|
| Create and size | `new`, `with_capacity`, `capacity`, `reserve`, `reserve_exact`, `shrink_to_fit`, `len`, `is_empty` |
| One value | `insert`, `vacant_key`, `vacant_entry`, `get`, `get_mut`, `contains`, `remove`, `try_remove`, `slab[key]` |
| Several values | `get2_mut`, `get_disjoint_mut` |
| All values | `iter`, `into_iter`, `for` over `&slab` and `slab`, `retain`, `compact`, `clear` |

### What is missing

- `iter_mut`, `drain`, `Clone`, `Debug`, `FromIterator`, `key_of`, `get_unchecked`, and the crate's `serde` and
  `no_std` features.
- An `iter_mut` that is as lazy as the crate's would have to promise its caller's changes before they are made, which
  Rattle's contracts can't say yet. `retain` can change each value.

## Use it with an AI model

[`skills/slab-rattle`](skills/slab-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/slab-rattle
/plugin install slab-rattle@slab-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/slab-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Keep the open connections in a slab, and prove that closing one leaves the others alone.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`slab/src`](slab/src) | The code, with its contracts |
| [`slab/specs`](slab/specs) | The definitions that the contracts use, and laws for callers |
| [`slab/proofs`](slab/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that records what the Rust crate does |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays it |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 250,010 random calls. After each it compares the answer, the next key and every key and
value with those of the Rust crate 0.4.12. It also counts the drops of `Rc`s. The [quickstart](#quickstart) has the
commands.

In 1,947 of those calls the Rust crate itself panicked. Its documentation says that `get2_mut` returns `None` if one of
the keys has no value, and panics if the keys are the same. But it also panics if the higher key is greater than the
number of its entries. No memory is at risk. This crate returns `None`, as the documentation says.

<details>
<summary><b>Ten planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `get_disjoint_mut` lets a key past the end through, as in the advisory
- `get_disjoint_mut` lets two equal keys through
- a reused key stays the next one
- a removed entry leads to itself
- `remove` doesn't count down
- `retain` stops after as many keys as there are values
- a stopped `compact` keeps the old list of vacant keys
- `shrink_to_fit` keeps the old list of vacant keys
- `next_back` gives a key that is one too high
- `VacantEntry::key` gives the number of values

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

Nanoseconds for one call with 1,000 values of 8 bytes, and the lower the better. `Rust` is `slab` 0.4.12, compiled by
rustc 1.97 with LTO. A Rattle program always needs a processor with AVX2, and Rust's default is any x86-64, so there is
a column for each.

| | This crate | Rust, with AVX2 | Rust, as it comes |
|:--|--:|--:|--:|
| `insert`, into a new slab | 2.5 | **2.4** | 2.5 |
| `remove`, then `insert` | 2.0 | **1.9** | 2.3 |
| `get` | 1.9 | **1.4** | **1.4** |
| `get_mut` | **1.6** | 1.7 | **1.6** |
| `get_disjoint_mut`, 4 keys | 13.1 | **8.3** | 8.4 |
| `iter`, with 1 in 4 vacant | **1.2** | 2.0 | 1.4 |

These are the best of three runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
`get_disjoint_mut` checks the keys twice, once itself and once in the slice's own method, because that needs no
`unsafe`. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source. For AVX2 in Rust, set
`RUSTFLAGS="-C target-feature=+avx2"`.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use it there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //slab:slab.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/slab-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

slab-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The interface, and the design with a list of vacant entries, follow [`slab`](https://github.com/tokio-rs/slab),
copyright (c) 2019 Carl Lerche, which is under the [MIT license](licenses/slab/LICENSE). Its authors have no part in
this port.

[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
