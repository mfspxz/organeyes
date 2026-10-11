# Cargo manifest contract — organeyes

Inspected 2026-10-10 (work order A-03). Source of truth: `Cargo.toml` (read-only per brief),
`Cargo.lock`, `cargo tree` (cargo 1.99.0, edition 2024).

## Package

- name `organeyes`, version `0.1.0`, edition `2024`
- No `[dev-dependencies]`, no `[build-dependencies]`, no features section.
- `Cargo.lock` is committed: 40 locked packages.

## Direct dependencies (5 — every one load-bearing)

| Crate | Locked | Purpose | Essential? |
|---|---|---|---|
| `anyhow` | 1.0.104 | Ergonomic error propagation (`Result`/`Error`/`Context`) across CLI, store, analytics layers | Yes — replaces ad-hoc `Box<dyn Error>` |
| `clap` | 4.6.7 (`derive`) | CLI argument parsing for the `organeyes` command surface (`board`, queries, export) | Yes — the entire CLI contract |
| `serde` | 1.0.229 (`derive`) | Serialization framework for nodes, edges, claims, receipts | Yes — JSONL store I/O |
| `serde_json` | 1.0.152 | JSON encode/decode (JSONL node/edge files, receipt envelopes, board export) | Yes — the on-disk format |
| `sha2` | 0.11.0 | SHA-256 for the finding-ledger hash chain (`integrity.append_chained` parity) and receipt seals | Yes — crypto doctrine: industry-standard primitive, no hand-rolled crypto |

**Non-essential flags: none.** All five direct dependencies are required by the deterministic
core. Nothing to remove.

## Transitive dependencies

34 transitive crates resolve on Linux (x86_64-unknown-linux-gnu), grouped by parent:

- via `clap`: `clap_builder`, `clap_derive` (proc-macro), `clap_lex`, `strsim`, `heck`,
  `anstream`, `anstyle`, `anstyle-parse`, `anstyle-query`, `colorchoice`,
  `is_terminal_polyfill`, `utf8parse`, `proc-macro2`, `quote`, `syn`, `unicode-ident`
- via `serde`: `serde_core`, `serde_derive` (proc-macro)
- via `serde_json`: `itoa`, `memchr`, `zmij` (+ `serde_core` shared)
- via `sha2`: `digest`, `block-buffer`, `crypto-common`, `const-oid`, `cfg-if`,
  `cpufeatures`, `hybrid-array`, `typenum`

5 further packages are **locked but not built on Linux** (Windows-only transitive deps,
kept in `Cargo.lock` for cross-platform resolution): `anstyle-wincon` 3.0.11,
`windows-sys` 0.61.2, `windows-link` 0.2.1, `once_cell_polyfill` 1.70.2, `libc` 0.2.190.

## `cargo tree` (full, 2026-10-10)

```
organeyes v0.1.0 (/home/hatch/workspace/organeyes)
├── anyhow v1.0.104
├── clap v4.6.7
│   ├── clap_builder v4.6.7
│   │   ├── anstream v1.0.0
│   │   │   ├── anstyle v1.0.14
│   │   │   ├── anstyle-parse v1.0.0
│   │   │   │   └── utf8parse v0.2.2
│   │   │   ├── anstyle-query v1.1.5
│   │   │   ├── colorchoice v1.0.5
│   │   │   ├── is_terminal_polyfill v1.70.2
│   │   │   └── utf8parse v0.2.2
│   │   ├── anstyle v1.0.14
│   │   ├── clap_lex v1.1.1
│   │   └── strsim v0.11.1
│   └── clap_derive v4.6.7 (proc-macro)
│       ├── heck v0.5.0
│       ├── proc-macro2 v1.0.107
│       │   └── unicode-ident v1.0.26
│       ├── quote v1.0.47
│       │   └── proc-macro2 v1.0.107 (*)
│       └── syn v3.0.7
│           ├── proc-macro2 v1.0.107 (*)
│           ├── quote v1.0.47 (*)
│           └── unicode-ident v1.0.26
├── serde v1.0.229
│   ├── serde_core v1.0.229
│   └── serde_derive v1.0.229 (proc-macro)
│       ├── proc-macro2 v1.0.107 (*)
│       ├── quote v1.0.47 (*)
│       └── syn v3.0.7 (*)
├── serde_json v1.0.152
│   ├── itoa v1.0.18
│   ├── memchr v2.8.3
│   ├── serde_core v1.0.229
│   └── zmij v1.0.23
└── sha2 v0.11.0
    ├── cfg-if v1.0.5
    ├── cpufeatures v0.3.1
    └── digest v0.11.3
        ├── block-buffer v0.12.1
        │   └── hybrid-array v0.4.15
        │       └── typenum v1.20.1
        ├── const-oid v0.10.2
        └── crypto-common v0.2.2
            └── hybrid-array v0.4.15 (*)
```

## Deliberately absent (not gaps — future work orders own them)

- No async runtime (`tokio`): the deterministic core is synchronous. Event-driven
  components (eventd-style watchers) would add it under their own work order.
- No signature crate (`ed25519-dalek`): receipt signing currently goes through the
  existing `pl` envelope binary (`~/workspace/bin/sign-receipt.sh`), per the no-second-envelope
  rule. Native signing inside organeyes is a later workstream's decision.
- No graph crate (`petgraph`): graph analytics are hand-rolled deterministic algorithms
  (workstream C owns this choice).

## Done-state check

`docs/contracts/manifest.md` lists all dependencies with purposes; no dependency
without a documented purpose. ✅
