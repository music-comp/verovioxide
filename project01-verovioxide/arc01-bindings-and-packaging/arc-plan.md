# Arc 01 · Bindings and packaging

[Project](../project-plan.md) · [Verification checklist](ledger.md)

Give a Rust caller a safe path from a score to SVG using the Verovio C
wrapper, packaged music fonts and typed options. The initial workspace
predates 0001. The following groupings use that plan’s detailed steps and
the corresponding file changes. They do not claim historical branch names.

| Slice and steps | Input → result | Source |
| --- | --- | --- |
| [01 · Resources and FFI](slice01-resources-and-ffi/slice-plan.md) · [ledger](slice01-resources-and-ffi/ledger.md) | Workspace, C wrapper and fonts → native and data crates | 0001 phases 1–3 |
| [02 · Safe API and fixtures](slice02-safe-api-and-fixtures/slice-plan.md) · [ledger](slice02-safe-api-and-fixtures/ledger.md) | Both crates → Toolkit, options and fixture tests | 0001 phases 4–5 |
| [03 · Examples, CI and docs](slice03-examples-ci-and-docs/slice-plan.md) · [ledger](slice03-examples-ci-and-docs/ledger.md) | Toolkit and fixtures → examples, CI and user guide | 0001 phases 6–8 |

Arc 02 builds on the safe methods. Packaging continued across release boundaries
without a separate recovered slice plan.

## Delivery evidence

- [0.1.0](artifacts/release-0.1.0.md) · `d2cc4a4` adds compilation caching,
  `99e1f05` corrects feature detection and `82de473` adjusts Make targets.
  `50a2f69` vendors 2,614 resource files and provides a Verovio 5.7.0 source
  download fallback. See `git ls-tree -r 0.1.0 -- crates/verovioxide-data/data`.
  The note claims 256 tests and Windows CI. The tag’s `.github/workflows/ci.yml`
  test matrix lists Ubuntu and macOS on stable and beta.
- [0.1.1](artifacts/release-0.1.1.md) · The diff from 0.1.0 includes path
  dependency versions (`429d9de`), keyword limits (`7cad5fe`), prebuilt native
  binaries with fallback and a release workflow (`7de1391`), crate readmes
  (`e379b4a`), a runner change (`756ff01`) and Windows path handling
  (`b05e216`). The workflow definition alone cannot show binary availability.
  Later `21a99ae` isolates publish directories and `b269294` changes the ureq
  response API in `crates/verovioxide-sys/build.rs`.
- Historical wording conflicts. 0001 and NOTICE describe dual licensing and
  LGPL-2.1-or-later for Verovio. The 0.1.0 note and intake README say Apache-2.0
  and LGPL-3.0. The tagged workspace declares Apache-2.0. The migration leaves
  the published material and license files untouched.

## Provenance

`e7e3c27:crates/design/docs/01-draft/0001-verovioxide-implementation-plan.md`
was Draft on 2026-01-31. `git show -M ae4d85a -- crates/design/docs` records
the move to Final on 2026-02-02 with only state and update date changed.
The original overview, including author and directory sketch, follows.
The [ledger](ledger.md) preserves the unchecked list. Additional fixture
requests and estimates accompany slice 02. See the [inventory](../artifacts/migration-inventory.md)
for the complete line map.

## Version History

- 2026-12-28 · v1.0 · Historical reconstruction from 0001 at `4ed1710`.
  The original record below is preserved as evidence, including its terminology.

<details>
<summary>Historical source · crates/design/docs/06-final/0001-verovioxide-implementation-plan.md · lines 1–83</summary>

<!-- original crates/design/docs/06-final/0001-verovioxide-implementation-plan.md 1-83 -->
---
number: 1
title: "`verovioxide` Implementation Plan"
author: "RISM Digital"
component: All
tags: [change-me]
created: 2026-01-31
updated: 2026-02-02
state: Final
supersedes: null
superseded-by: null
version: 1.0
---

# `verovioxide` Implementation Plan

## Project Overview

Create Rust bindings for the Verovio music notation engraving library, enabling Rust applications to render MusicXML, MEI, ABC, and Humdrum notation to SVG.

**Repository:** `oxur/verovioxide` (GitHub and Codeberg)
**License:** MIT OR Apache-2.0 (dual-licensed)

---

## Directory Structure

```
verovioxide/
├── .github/
│   └── workflows/
│       └── ci.yml
├── crates/
│   ├── verovioxide/           # High-level safe Rust API
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── toolkit.rs     # Safe wrapper around Toolkit
│   │   │   ├── options.rs     # Typed options with serde
│   │   │   ├── error.rs       # Error types
│   │   │   └── input.rs       # Input format helpers
│   │   └── examples/
│   │       ├── render_musicxml.rs
│   │       ├── render_mei.rs
│   │       └── render_abc.rs
│   │
│   ├── verovioxide-sys/       # Raw FFI bindings
│   │   ├── Cargo.toml
│   │   ├── build.rs           # Compiles verovio, handles source fetching
│   │   ├── src/
│   │   │   ├── lib.rs         # Raw unsafe bindings
│   │   │   └── bindings.rs    # Generated or hand-written FFI
│   │   └── wrapper.h          # C header for bindgen (if used)
│   │
│   └── verovioxide-data/      # Bundled fonts and resources
│       ├── Cargo.toml
│       ├── build.rs           # Copies/embeds font data
│       ├── src/
│       │   └── lib.rs         # Resource path helpers
│       └── data/              # Extracted from verovio/data
│           ├── Leipzig/
│           ├── Bravura/
│           ├── Gootville/
│           ├── Leland/
│           ├── Petaluma/
│           └── text/
│
├── verovio/                   # Git submodule (optional for dev)
├── test-fixtures/             # Test MusicXML, MEI, ABC files
│   ├── musicxml/
│   ├── mei/
│   └── abc/
├── Cargo.toml                 # Workspace manifest
├── LICENSE-MIT
├── LICENSE-APACHE
├── README.md
└── NOTICE                     # Attribution for verovio (LGPL) and fonts (OFL)
```

---

## Implementation Steps

<!-- end original -->

</details>
