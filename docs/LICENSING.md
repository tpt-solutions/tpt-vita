# Licensing policy

This document records the dependency licence policy for tpt-vita, how it is
enforced, and the current dependency list. The design rule is in
[spec.txt](../spec.txt), section 1 ("Pure MIT" mandate). The decisions and
their history are in [todo.md](../todo.md).

tpt-vita itself is dual-licensed **MIT OR Apache-2.0** (see
[LICENSE-MIT](../LICENSE-MIT) and [LICENSE-APACHE](../LICENSE-APACHE)).

## Policy

Allowed, with no conditions:

- MIT
- BSD-2-Clause, BSD-3-Clause
- ISC
- Unlicense
- Unicode-3.0, Unicode-DFS-2016 (permissive, notice-only; decided, see todo.md)

Allowed when the dependency is dual-licensed and MIT is elected:

- `X OR Apache-2.0`, `X OR MIT`, and similar. The MIT alternative is chosen,
  so the Apache-2.0 terms never apply to tpt-vita.

Banned:

- Apache-2.0 only (for example Lean 4, F*, TensorFlow, Swift, and any crate
  whose manifest says only `Apache-2.0`).
- Copyleft: GPL, LGPL, AGPL, MPL.
- Any other licence not on the allow-list. This includes Zlib, BSL-1.0 and
  CC0-1.0 at the time of writing. Adding one needs a decision recorded in
  todo.md first.

## Enforcement

- `deny.toml` holds the allow-list. cargo-deny v2 treats anything not on the
  list as rejected, which covers the banned categories above.
- `cargo deny check` checks licences, advisories, bans and sources. It runs
  locally and in CI (`.github/workflows/ci.yml`). A licence violation fails
  the build.
- Dual licences are satisfied by their MIT alternative, which cargo-deny
  evaluates from the SPDX expression in each crate's manifest.

Run locally:

```
cargo deny check
cargo deny list        # licence summary for every crate in the graph
```

## Decisions that shaped the dependency set

| Crate considered | Outcome | Reason |
|---|---|---|
| `oxigraph` with default features | Rejected | Default feature `rocksdb` pulls `oxrocksdb-sys` (`GPL-2.0 OR Apache-2.0`) and `clang-sys` (Apache-2.0 only). |
| `oxigraph` 0.5.x | Rejected for now | Its `oxjsonld` -> `ryu-js` chain is `Apache-2.0 OR BSL-1.0`, which is not on the allow-list. |
| `oxigraph` 0.4.11, `default-features = false` | **Used** | In-memory store, Turtle only. Carries two open RustSec advisories (see Known exceptions). |
| `tonic` (gRPC) | Replaced | Pulls `prost`, Apache-2.0 only. The API is HTTP + JSON instead. |
| `axum` 0.8 | Rejected | Its `sync_wrapper` (Apache-2.0 only) and `serde_urlencoded` -> `ryu` (`Apache-2.0 OR BSL-1.0`) fail the policy. The server uses `hyper` 1.x directly, which is MIT. |
| `candle-core` 0.8, 0.9, 0.11 | Rejected | Depends on `safetensors` and `tokenizers` (Apache-2.0 only), and on `foldhash` 0.1 (Zlib). No tested version passes. Tensor interface dropped from the bridge. |
| `petgraph` 0.8 | Rejected | `hashbrown` 0.15 -> `foldhash` 0.1.5 (Zlib). `petgraph` 0.7 is used instead; it does not pull `foldhash`. |
| `ed25519-dalek` 2.x | Rejected | `curve25519-dalek` 4.x is affected by RUSTSEC-2026-0620. `ed25519-dalek` 3.x (BSD-3-Clause) is used. |
| `z3` 0.25 (MIT) | **Used** | Links the system Z3 library. See README for the environment variable. |
| `noodles-vcf`, `noodles-fasta` (MIT) | **Used** | |

## Known exceptions

These advisories are ignored in `deny.toml`, with reasons recorded there.
Each one must be re-checked when oxigraph is updated.

| Advisory | Crate | Why it is accepted | Exit condition |
|---|---|---|---|
| RUSTSEC-2026-0194 | `quick-xml` 0.37.5 (via `oxigraph` -> `oxrdfxml`) | Quadratic work on duplicate attribute names. Only reachable through the RDF/XML parser. tpt-vita only calls `OntologyStore::load_turtle`. | oxigraph releases with quick-xml >= 0.41 |
| RUSTSEC-2026-0195 | `quick-xml` 0.37.5 (via `oxigraph` -> `oxrdfxml`) | Unbounded namespace allocation in `NsReader`. Same reachability argument as above. | as above |

If RDF/XML or any other XML input is ever accepted from outside, these
exceptions must be removed and the upgrade made before release.

## Elected-MIT and permissive dependencies

Generated from `cargo metadata` for the lock file at the time of writing.
The Status column states how each crate passes the policy. Regenerate with
`cargo deny list` for the build graph actually compiled.

Notes:

- `zlib-rs` 0.6.10 (Zlib) appears in `Cargo.lock` but is not in the build
  graph. It is only reachable through an optional `flate2` feature. It is not
  on the allow-list, so enabling that feature will make `cargo deny` fail.
- `curve25519-dalek` 5.1.0 and `subtle` 2.6.1 are BSD-3-Clause.

| Crate | Version | License expression | Status |
|---|---|---|---|
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | MIT elected |
| aho-corasick | 1.1.5 | Unlicense OR MIT | MIT elected |
| anstream | 1.0.1 | MIT OR Apache-2.0 | MIT elected |
| anstyle | 1.0.15 | MIT OR Apache-2.0 | MIT elected |
| anstyle-parse | 1.0.1 | MIT OR Apache-2.0 | MIT elected |
| anstyle-query | 1.1.6 | MIT OR Apache-2.0 | MIT elected |
| anstyle-wincon | 3.0.12 | MIT OR Apache-2.0 | MIT elected |
| atomic-waker | 1.1.2 | Apache-2.0 OR MIT | MIT elected |
| bit-vec | 0.8.0 | Apache-2.0 OR MIT | MIT elected |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | MIT elected |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | MIT elected |
| block-buffer | 0.12.3 | MIT OR Apache-2.0 | MIT elected |
| bstr | 1.14.0 | MIT OR Apache-2.0 | MIT elected |
| byteorder | 1.5.1 | Unlicense OR MIT | MIT elected |
| bytes | 1.12.2 | MIT | MIT |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | MIT elected |
| clap | 4.6.10 | MIT OR Apache-2.0 | MIT elected |
| clap_builder | 4.6.10 | MIT OR Apache-2.0 | MIT elected |
| clap_derive | 4.6.9 | MIT OR Apache-2.0 | MIT elected |
| clap_lex | 1.1.2 | MIT OR Apache-2.0 | MIT elected |
| colorchoice | 1.0.6 | MIT OR Apache-2.0 | MIT elected |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | MIT elected |
| cpufeatures | 0.3.2 | MIT OR Apache-2.0 | MIT elected |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | MIT elected |
| crossbeam-channel | 0.5.17 | MIT OR Apache-2.0 | MIT elected |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 | MIT elected |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | MIT elected |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 | MIT elected |
| curve25519-dalek | 5.1.0 | BSD-3-Clause | permitted |
| curve25519-dalek-derive | 0.1.1 | MIT/Apache-2.0 | MIT |
| dashmap | 6.2.1 | MIT | MIT |
| digest | 0.10.7 | MIT OR Apache-2.0 | MIT elected |
| digest | 0.11.3 | MIT OR Apache-2.0 | MIT elected |
| ed25519 | 3.0.0 | Apache-2.0 OR MIT | MIT elected |
| ed25519-dalek | 3.0.0 | BSD-3-Clause | permitted |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | MIT elected |
| fiat-crypto | 0.3.0 | MIT OR Apache-2.0 OR BSD-1-Clause | MIT elected |
| fixedbitset | 0.5.9 | MIT OR Apache-2.0 | MIT elected |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | MIT elected |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | MIT elected |
| generic-array | 0.14.7 | MIT | MIT |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | MIT elected |
| hashbrown | 0.14.5 | MIT OR Apache-2.0 | MIT elected |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | MIT elected |
| heck | 0.5.0 | MIT OR Apache-2.0 | MIT elected |
| hex | 0.4.3 | MIT OR Apache-2.0 | MIT elected |
| http | 1.6.0 | MIT OR Apache-2.0 | MIT elected |
| http-body | 1.1.0 | MIT | MIT |
| http-body-util | 0.1.5 | MIT | MIT |
| httparse | 1.10.1 | MIT OR Apache-2.0 | MIT elected |
| httpdate | 1.0.4 | MIT OR Apache-2.0 | MIT elected |
| hybrid-array | 0.4.16 | MIT OR Apache-2.0 | MIT elected |
| hyper | 1.13.1 | MIT | MIT |
| hyper-util | 0.1.22 | MIT | MIT |
| indexmap | 2.15.0 | Apache-2.0 OR MIT | MIT elected |
| is_terminal_polyfill | 1.70.2 | MIT OR Apache-2.0 | MIT elected |
| itoa | 1.0.19 | MIT OR Apache-2.0 | MIT elected |
| json-event-parser | 0.2.3 | MIT OR Apache-2.0 | MIT elected |
| libc | 0.2.192 | MIT OR Apache-2.0 | MIT elected |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | MIT elected |
| log | 0.4.35 | MIT OR Apache-2.0 | MIT elected |
| md-5 | 0.10.6 | MIT OR Apache-2.0 | MIT elected |
| memchr | 2.8.4 | Unlicense OR MIT | MIT elected |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | MIT elected |
| mio | 1.2.6 | MIT | MIT |
| noodles-bgzf | 0.36.0 | MIT | MIT |
| noodles-core | 0.16.0 | MIT | MIT |
| noodles-csi | 0.44.0 | MIT | MIT |
| noodles-fasta | 0.49.0 | MIT | MIT |
| noodles-tabix | 0.50.0 | MIT | MIT |
| noodles-vcf | 0.74.0 | MIT | MIT |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | MIT elected |
| once_cell_polyfill | 1.70.2 | MIT OR Apache-2.0 | MIT elected |
| oxigraph | 0.4.11 | MIT OR Apache-2.0 | MIT elected |
| oxilangtag | 0.1.6 | MIT | MIT |
| oxiri | 0.2.11 | MIT OR Apache-2.0 | MIT elected |
| oxjsonld | 0.1.0 | MIT OR Apache-2.0 | MIT elected |
| oxrdf | 0.2.4 | MIT OR Apache-2.0 | MIT elected |
| oxrdfio | 0.1.8 | MIT OR Apache-2.0 | MIT elected |
| oxrdfxml | 0.1.7 | MIT OR Apache-2.0 | MIT elected |
| oxsdatatypes | 0.2.2 | MIT OR Apache-2.0 | MIT elected |
| oxttl | 0.1.8 | MIT OR Apache-2.0 | MIT elected |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | MIT elected |
| peg | 0.8.6 | MIT | MIT |
| peg-macros | 0.8.6 | MIT | MIT |
| peg-runtime | 0.8.6 | MIT | MIT |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | MIT elected |
| petgraph | 0.7.1 | MIT OR Apache-2.0 | MIT elected |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | MIT elected |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | MIT elected |
| ppv-lite86 | 0.2.21 | MIT OR Apache-2.0 | MIT elected |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | MIT elected |
| quick-xml | 0.37.5 | MIT | MIT |
| quote | 1.0.47 | MIT OR Apache-2.0 | MIT elected |
| rand | 0.8.8 | MIT OR Apache-2.0 | MIT elected |
| rand_chacha | 0.3.1 | MIT OR Apache-2.0 | MIT elected |
| rand_core | 0.6.4 | MIT OR Apache-2.0 | MIT elected |
| redox_syscall | 0.5.18 | MIT | MIT |
| regex | 1.13.2 | MIT OR Apache-2.0 | MIT elected |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 | MIT elected |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 | MIT elected |
| rustc-hash | 2.1.5 | Apache-2.0 OR MIT | MIT elected |
| rustc_version | 0.4.1 | MIT OR Apache-2.0 | MIT elected |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | MIT elected |
| semver | 1.0.28 | MIT OR Apache-2.0 | MIT elected |
| serde | 1.0.230 | MIT OR Apache-2.0 | MIT elected |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | MIT elected |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | MIT elected |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | MIT elected |
| sha1 | 0.10.7 | MIT OR Apache-2.0 | MIT elected |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | MIT elected |
| sha2 | 0.11.3 | MIT OR Apache-2.0 | MIT elected |
| signature | 3.0.0 | Apache-2.0 OR MIT | MIT elected |
| simd-adler32 | 0.3.10 | MIT | MIT |
| siphasher | 1.0.6 | MIT OR Apache-2.0 | MIT elected |
| smallvec | 1.16.7 | MIT OR Apache-2.0 | MIT elected |
| socket2 | 0.6.7 | MIT OR Apache-2.0 | MIT elected |
| sparesults | 0.2.5 | MIT OR Apache-2.0 | MIT elected |
| spareval | 0.1.4 | MIT OR Apache-2.0 | MIT elected |
| spargebra | 0.3.5 | MIT OR Apache-2.0 | MIT elected |
| sparopt | 0.2.1 | MIT OR Apache-2.0 | MIT elected |
| strsim | 0.11.1 | MIT | MIT |
| subtle | 2.6.1 | BSD-3-Clause | permitted |
| syn | 2.0.119 | MIT OR Apache-2.0 | MIT elected |
| syn | 3.0.10 | MIT OR Apache-2.0 | MIT elected |
| thiserror | 2.0.24 | MIT OR Apache-2.0 | MIT elected |
| thiserror-impl | 2.0.24 | MIT OR Apache-2.0 | MIT elected |
| tokio | 1.55.0 | MIT | MIT |
| tokio-macros | 2.7.2 | MIT | MIT |
| typenum | 1.20.1 | MIT OR Apache-2.0 | MIT elected |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | MIT elected |
| utf8parse | 0.2.2 | Apache-2.0 OR MIT | MIT elected |
| version_check | 0.9.5 | MIT/Apache-2.0 | MIT |
| wasi | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | MIT elected |
| windows-link | 0.101.0 | MIT OR Apache-2.0 | MIT elected |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | MIT elected |
| windows-sys | 0.101.0 | MIT OR Apache-2.0 | MIT elected |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | MIT elected |
| z3 | 0.25.1 | MIT | MIT |
| z3-sys | 0.14.2 | MIT | MIT |
| zerocopy | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | MIT elected |
| zerocopy-derive | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | MIT elected |
| zeroize | 1.9.2 | Apache-2.0 OR MIT | MIT elected |
| zlib-rs | 0.6.10 | Zlib | permitted |
| zmij | 1.0.23 | MIT | MIT |
