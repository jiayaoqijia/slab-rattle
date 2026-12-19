---
name: slab-rattle
description: "Use slab-rattle, a proved `Slab<T>` for Rattle that stores values under small integer keys which stay valid until removal. Use when Rattle code (.rt files) needs a slab, an arena, an object pool, a table of connections or handles, or stable indices that are used again, when porting Rust code that uses the `slab` crate, or when a proof has to say what a `Slab` holds."
license: GPL-3.0-only
---

# slab-rattle

A slab stores values and gives each a small integer key. Here its contracts are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `slab-rattle`. If there is none, clone `https://github.com/jiayaoqijia/slab-rattle.git` beside the
   project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "slab_rattle")
   local_path_override(module_name = "slab_rattle", path = "../slab-rattle")
   ```

3. Add `"@slab_rattle//slab"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use slab::Slab;

let mut slab = Slab::new();
let key = slab.insert("hello");      // a usize
assert!(slab[key] == "hello");       // panics if the key has no value
if let Some(value) = slab.get_mut(key) { *value = "again"; }
let old = slab.remove(key);          // panics if the key has no value
let none = slab.try_remove(key);     // never panics
for (key, value) in &slab { }        // in the order of the keys
```

There are also `with_capacity`, `reserve`, `reserve_exact`, `shrink_to_fit`, `capacity`, `len`, `is_empty`, `contains`,
`vacant_key`, `vacant_entry` (it knows its key before there is a value), `get2_mut`, `get_disjoint_mut`, `retain`,
`compact`, `clear` and `into_iter`. Missing are `iter_mut`, `drain`, `Clone`, `Debug` and `FromIterator`. To change every
value, use `retain` with a closure that returns `true`.

A removed key is used again by the next `insert`. If an old key could still be around, store a generation beside the value.

## Prove with it

A contract sees a `Slab<T>` as a record with `slots : List (Option T)` and `vacant : List ℕ`. Don't look inside: use the
words of `Rattle.slab.specs`. In a `.rt` file, bring them in with `ghost { from Rattle.slab.specs use get, pairs };`.

| Word | Meaning |
|:--|:--|
| `get slab key` | The value under the key, as an `Option` |
| `has slab key`, `count slab` | Whether there is one, as a `Bool`, and how many there are |
| `pairs slab` | Each key with its value, in order. `iter` gives these. |
| `vacant_key slab` | The key that the next `insert` uses |
| `inserted slab value`, `removed slab key`, `changed slab key value` | The slab after `insert`, after `remove`, and after a write through `get_mut` |

After `let key = slab.insert(value)`, the facts are `known.insert.ensures.key` (`result ≡ vacant_key self.old`), `.after`
(`self.new ≡ inserted self.old value`), `.was_vacant` and `.is_there` (`get self.new result ≡ Some value`).

`Rattle.slab.specs.Lemmas` has the laws that callers need. The default tactic doesn't know them, so name them:

| Lemma | Says |
|:--|:--|
| `get_inserted slab other value` | If `other ≢ vacant_key slab`, then `insert` leaves what `other` has |
| `get_removed slab key other`, `get_removed_same slab key` | `remove` leaves the other keys, and its own key has nothing |
| `get_changed slab key other value`, `get_changed_same slab key before value` | The same for a write |

```rattle
pub fn store(slab: &mut Slab<u32>, value: u32) -> usize
    ensures is_there { get slab.new result ≡ Some value }
    ensures others { (key : ℕ) → key ≢ result → get slab.new key ≡ get slab.old key }
{
    slab.insert(value)
}
```

The tactic proves `is_there`. `others` takes one line in `proofs/Lib.antt`:

```antt
pub store-returns-clause-others {𝓁} : store-returns-clause-others-goal {𝓁}
store-returns-clause-others known key apart =
    ap (λ slab. get slab key) known.insert.ensures.after
      ∙ get_inserted known.args.slab.old key known.args.value (λ same. apart (same ∙ sym known.insert.ensures.key))
```

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
