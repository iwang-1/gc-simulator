# gc-simulator

[![CI](https://github.com/iwang-1/gc-simulator/actions/workflows/ci.yml/badge.svg)](https://github.com/iwang-1/gc-simulator/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

Three garbage collection strategies on a small simulated heap, in Rust.

- **Reference counting**: replays a text script (`Ref Stack 1 2`, `Ref Heap 3 1 4`, `Pop`) and tracks per-cell counts, freeing cells recursively when a count reaches zero.
- **Mark and sweep**: walks the stack roots with a depth-first search and clears every unreachable heap cell.
- **Stop and copy**: compacts reachable cells into the other half of the heap and rewrites stack and heap pointers to the new addresses.

The heap is a `Vec` of cells, each a name plus the indices it points to, so the collectors are easy to step through in a test.

```bash
cargo test
```

Layout: `src/garbage_coll.rs` has the three collectors, `src/types.rs` the memory types, `tests/gc.rs` one test per collector.
