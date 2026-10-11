# Contract: Rust toolchain (`docs/contracts/toolchain.md`)

Work order A-02 — verified 2026-10-10. Source of truth: the toolchain itself,
queried from a clean shell (no inherited environment beyond `HOME`).

## Measured versions

| Tool | Version | Source |
|---|---|---|
| `cargo` | `cargo 1.99.0 (5f94df478 2026-08-27)` | `cargo --version` |
| `rustc` | `rustc 1.99.0 (b940084d7 2026-09-28)` | `rustc --version` |

## PATH export requirement

The toolchain is pre-installed at `~/.cargo/bin` and is **NOT** on the default
exec PATH. Every shell session that invokes `cargo`/`rustc` MUST first run:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
```

Verified working from a clean shell:

```sh
env -i HOME="$HOME" bash -lc 'export PATH="$HOME/.cargo/bin:$PATH"; cargo --version; rustc --version'
# cargo 1.99.0 (5f94df478 2026-08-27)
# rustc 1.99.0 (b940084d7 2026-09-28)
```

## Hard rules

- **Never download rustup.** The toolchain is already on the VM. Do not waste
  time on the slow proxy to `static.rust-lang.org`; do not reinstall, update,
  or switch toolchains without an explicit operator order.
- `/tmp` is a 512 MB tmpfs — keep `target/` dirs on real disk
  (e.g. `~/workspace/...`), never under `/tmp`.
- This is a $0 build: no paid toolchains, no cloud build minutes.

## Usage for this workstream

All Rust builds, tests, and `pl` binary invocations in OrganEyes (workstreams
B–H) run with the PATH export above. The `pl` envelope binary used by the
receipt tooling was built against this same toolchain.
