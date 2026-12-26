# SLUGGER Server — Third-Party Notices

Original SLUGGER server code is licensed under **GNU AGPL-3.0-or-later** (see root `LICENSE` and `LICENSE.md`).
Third-party crates retain their own licenses and are not relicensed.

Direct dependencies (justification and license verified from crates.io metadata for the exact resolved versions):

| Crate | Resolved version | License | Purpose |
| --- | --- | --- | --- |
| `tokio` | 1.55.0 | MIT | Async runtime (`rt-multi-thread`, `macros`, `signal`, `time`) for lifecycle and signal handling |
| `tracing` | 0.1.45 | MIT | Structured logging instrumentation |
| `tracing-subscriber` | 0.3.24 | MIT | Structured log formatting/output |

All resolved transitive crates from `server/Cargo.lock` (versions and SPDX expressions from `cargo metadata` / crates.io; all permissive and compatible with AGPL-3.0-or-later):

| Crate | Version | License | Source |
| --- | --- | --- | --- |
| `cfg-if` | 1.0.5 | MIT OR Apache-2.0 | https://github.com/rust-lang/cfg-if |
| `errno` | 0.3.15 | MIT OR Apache-2.0 | https://github.com/lambda-fairy/rust-errno |
| `lazy_static` | 1.5.1 | MIT OR Apache-2.0 | https://github.com/rust-lang-nursery/lazy-static.rs |
| `libc` | 0.2.192 | MIT OR Apache-2.0 | https://github.com/rust-lang/libc |
| `log` | 0.4.35 | MIT OR Apache-2.0 | https://github.com/rust-lang/log |
| `mio` | 1.2.6 | MIT | https://github.com/tokio-rs/mio |
| `nu-ansi-term` | 0.50.3 | MIT | https://github.com/nushell/nu-ansi-term |
| `once_cell` | 1.21.4 | MIT OR Apache-2.0 | https://github.com/matklad/once_cell |
| `pin-project-lite` | 0.2.19 | Apache-2.0 OR MIT | https://github.com/taiki-e/pin-project-lite |
| `proc-macro2` | 1.0.112 | MIT OR Apache-2.0 | https://github.com/dtolnay/proc-macro2 |
| `quote` | 1.0.47 | MIT OR Apache-2.0 | https://github.com/dtolnay/quote |
| `sharded-slab` | 0.1.7 | MIT | https://github.com/hawkw/sharded-slab |
| `signal-hook-registry` | 1.4.9 | MIT OR Apache-2.0 | https://github.com/vorner/signal-hook |
| `smallvec` | 1.16.7 | MIT OR Apache-2.0 | https://github.com/smallvec/smallvec |
| `syn` | 3.0.10 | MIT OR Apache-2.0 | https://github.com/dtolnay/syn |
| `thread_local` | 1.1.10 | MIT OR Apache-2.0 | https://github.com/Amanieu/thread_local-rs |
| `tokio-macros` | 2.7.2 | MIT | https://github.com/tokio-rs/tokio |
| `tracing-attributes` | 0.1.32 | MIT | https://github.com/tokio-rs/tracing |
| `tracing-core` | 0.1.37 | MIT | https://github.com/tokio-rs/tracing |
| `tracing-log` | 0.2.0 | MIT | https://github.com/tokio-rs/tracing |
| `unicode-ident` | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | https://github.com/dtolnay/unicode-ident |
| `valuable` | 0.1.1 | MIT | https://github.com/tokio-rs/valuable |
| `wasi` | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | https://github.com/bytecodealliance/wasi |
| `windows-link` | 0.2.1, 0.101.0 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |
| `windows-sys` | 0.61.2 | MIT OR Apache-2.0 | https://github.com/microsoft/windows-rs |

Notes:
- `wasi` and `windows-*` are resolved in `Cargo.lock` for non-Linux targets only.
- Full upstream license/appraisal texts are distributed with each crate in the Cargo registry cache (`~/.cargo/registry/src/...`), as required by their licenses.
- `tracing-subscriber` 0.3.24 is licensed **MIT** (verified on crates.io, not dual MIT/Apache-2.0).
