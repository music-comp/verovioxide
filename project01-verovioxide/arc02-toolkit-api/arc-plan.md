# Arc 02 · Toolkit API

[Project](../project-plan.md) · [Original TODO ledger](ledger.md)

Build on the safe Toolkit from [Arc 01](../arc01-bindings-and-packaging/arc-plan.md).
Expose more native operations and use typed dispatch for input, output and
queries. The output path also supplies the SVG consumed by PNG rendering.

## Expansion and loading

- [0.2.0](artifacts/release-0.2.0.md) · `0d63f82` expands the safe wrapper.
  Comparing public function names in `crates/verovioxide/src/toolkit.rs`
  between 0.1.1 and 0.2.0 finds 26 additions across output, conversion,
  queries, format control, ZIP, PAE and utilities. The note asserts 60/60
  native and safe coverage. The name delta alone cannot establish that ratio.
  `6b48255` reports 75.92% → 95.04% coverage, a dependency version correction
  and removal of hanging empty-input conversion tests. The note reports 242
  unit tests. These are different measures.
- [0.3.0](artifacts/release-0.3.0.md) · `aa3527c` adds LoadSource and
  Toolkit::load. `d9a7c49` updates documentation and `328a6a8` adds example
  tests. Some note examples use string filenames and plain bytes. Inspect
  `0.3.0:crates/verovioxide/src/toolkit.rs` lines 120–153. Strings dispatch
  to load_data, paths to load_file, and ZIP data has ZipBase64 and ZipBuffer
  wrappers. No separate expansion or load slice plan was located.

## Documented increments

| Slice | Dependency and delivery | Plan and source |
| --- | --- | --- |
| [01 · Unified render](slice01-unified-render/slice-plan.md) · [ledger](slice01-unified-render/ledger.md) | Existing renderers → typed in-memory and file output | 0002 · `f0a19ea` |
| [02 · Unified query](slice02-unified-query/slice-plan.md) · [ledger](slice02-unified-query/ledger.md) | Existing getters and render idiom → typed queries | 0003 · `f296e04` |
| [03 · PNG rendering](slice03-png-rendering/slice-plan.md) · [ledger](slice03-png-rendering/ledger.md) | Slice 01 SVG and render traits → PNG bytes and files, independent of query dispatch | 0004 · `922d080`, `b269294` |

Each source specifies its own files, steps and verification. All three have
implementation evidence. The [TODO](ledger.md) marks all six entries complete.
`d04e2ae` reports 93.78% → 95.34% coverage before PNG and adds version
annotations and tests. That result cannot establish coverage at the tag.
The 0.3.0 notes assert full compatibility and 95%+ coverage. Independent
results and composition acceptance are unknown.

## Version History

- 2026-12-28 · v1.0 · Reconstructed expansion, loading and three documented
  increments from 0002–0004, the TODO, release notes and tagged source.
