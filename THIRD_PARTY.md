# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `slab`

Copyright (c) 2019 Carl Lerche, under the [MIT license](licenses/slab/LICENSE).

| Files | Follow |
|:--|:--|
| `slab/src` | The interface of version 0.4.12, in its `src/lib.rs`, and its design with a list of vacant entries |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## A pool in Rattle by someone else

[apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/4e7ee0d92c29f66f9c19b4340a8e11a98b28b30d/slab_pool) has a pool of handles with generations, with a proof about its
bounds. It has another interface. Nothing here comes from it.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
