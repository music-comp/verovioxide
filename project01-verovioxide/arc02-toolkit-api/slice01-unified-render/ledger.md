# Unified render · verification

These are the 5 original checks in design 0002. No per-check results
were supplied with the plan. Commands describe the historical method.

Status refers to independent acceptance. An em dash marks an unrecorded field.
No significance grades or independent results were recorded. See the
[plan](slice-plan.md) for implementation evidence.

| ID | Criterion or source step | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R-01 | `cargo build` - Compilation | As specified below | — | 0002 L253 | open | — | Result unknown |
| R-02 | `cargo test` - All tests pass | As specified below | — | 0002 L254 | open | — | Result unknown |
| R-03 | `cargo clippy` - No warnings | As specified below | — | 0002 L255 | open | — | Result unknown |
| R-04 | `cargo tarpaulin` - Maintain 95%+ coverage | As specified below | — | 0002 L256 | open | — | Result unknown |
| R-05 | Manual test: render a MusicXML file to SVG, MIDI, MEI | As specified below | — | 0002 L257 | open | — | Result unknown |

<details>
<summary>Historical source · crates/design/docs/06-final/0002-unified-render-api-with-builder-pattern.md · lines 251–257</summary>

<!-- original crates/design/docs/06-final/0002-unified-render-api-with-builder-pattern.md 251-257 -->
## Verification

1. `cargo build` - Compilation
2. `cargo test` - All tests pass
3. `cargo clippy` - No warnings
4. `cargo tarpaulin` - Maintain 95%+ coverage
5. Manual test: render a MusicXML file to SVG, MIDI, MEI
<!-- end original -->

</details>
