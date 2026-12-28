---
project: project01-verovioxide
status: historical
depends-on: ["Verovio 5.7.0 (native library and resources)"]
blocks: []
related: ["oxur/verovioxide", "rism-digital/verovio"]
---

# Verovioxide · Rust access to music engraving

The original goal in [0001](arc01-bindings-and-packaging/arc-plan.md) was to
load MusicXML, MEI, ABC and Humdrum in Rust and engrave SVG through Verovio.
Three crates divide the work between native bindings, fonts and other resources,
and a safe Toolkit. Later designs extend that same Toolkit to typed rendering,
element queries and PNG. The record concerns the bindings and their distribution.
It establishes no separate project for the engine or for any release.

## Capability map

| Arc | Required input and delivery | Historical evidence |
| --- | --- | --- |
| [01 · Bindings and packaging](arc01-bindings-and-packaging/arc-plan.md) | Verovio C wrapper and resources → sys, data and safe crates, examples and packaging | 0001 phases 1–8. First usable Rust load → SVG path with fixtures in `3f0e4c3`. Packaging continues through 0.1.1. |
| [02 · Toolkit API](arc02-toolkit-api/arc-plan.md) | Uses the first arc’s Toolkit and native operations. Expands wrappers and adds typed load, render, get and PNG in the safe crate | 0.2.0 and 0.3.0 source plus 0002–0004. PNG extends the render traits. |

Each arc links its three document-backed slices. Numbering is retrospective.
The [ledger](ledger.md) locates the surviving checks. The sources recorded individual goals and checks. No combined acceptance
standard, historical gate review or Operator acceptance was found. No arc or slice is active under this import. **Historical**
means source changes are identifiable and formal closure is unknown.

## Release boundaries

The links preserve local workbench notes in the relevant arc. Dates below are
Git author dates at the tags. They do not establish publication dates or the
contents of external releases. Inspect with `git show <tag>:Cargo.toml` and
`git diff <earlier> <later> --stat` in the implementation checkout.

| Tag and local note | Tagged commit | Date | What changed |
| --- | --- | --- | --- |
| [0.1.0](arc01-bindings-and-packaging/artifacts/release-0.1.0.md) | `ba3f62756da60dc71eca0325fde9000405398afa` | 2026-01-31 | Safe, sys and data crates, examples, resource vendoring and native source fallback |
| [0.1.1](arc01-bindings-and-packaging/artifacts/release-0.1.1.md) | `22ba0f043e9f48a68d25a5f311e1f19f11ef6153` | 2026-02-01 | Packaging fixes, prebuilt option, Windows path handling |
| [0.2.0](arc02-toolkit-api/artifacts/release-0.2.0.md) | `30b7ece0355f43777abd2ebe5d549e183ab5c09f` | 2026-02-02 | Expanded safe API |
| [0.3.0](arc02-toolkit-api/artifacts/release-0.3.0.md) | `b2692947baf8cf62fb52e0c8fccd8db16ff5060b` | 2026-02-06 | Unified API, PNG and dependency compatibility |

The sole subsequent commit at intake, `4ed1710`, changes ignores only.
See the [source inventory](artifacts/migration-inventory.md) for recovery
instructions and the [January documentation audit](artifacts/documentation-audit.md)
for observations across the three crates. Its seven recommendations retain their
original priorities. `5623d61` touches runnable data examples, links, getter
examples, performance and architecture. The extent of return-semantics and
troubleshooting follow-through is unknown. No follow-up is assigned.

## Authority and evidence

Duncan authorised Part I archival migration and scoped housekeeping only. Codex
performed the reconstruction and its own checks. No historical contributor roles
are inferred. The current default is CDC + CC, with a separate CDC slice review
in `cdc-verification.md`, independent higher-scale checks and Operator project
acceptance. No implementation assignment or review was issued here. Material
changes and any resumption require the Operator. The review of Part I remains
with Duncan.

## Version History

- 2026-12-28 · v1.0 · Reconstructed both arcs from the four designs, workbench
  records and implementation history at `4ed1710`. The original dates and states
  remain attached to each source. No historical closure is implied.
