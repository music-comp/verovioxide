# Slice12 · fork/FFI integration acceptance ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P02-A02-S12-01 | Actual source producer and fallback use the exact accepted fork | Verify gitlink/URL/archive/root/hash, consumed-source/header checks, generated-header placement and stock/stale-source negatives | serious | B01/B04/B05; S7/S10/S11 | open | | No shared Git config or fork mutation |
| P02-A02-S12-02 | Safe Rust preserves host stderr and locale during real operations | Instrument actual private adapter, conversion/cache/error/interleaving/drop and both effective locale routes, including host-change controls | serious | C01/C02; Duncan decision | open | | Remove safe restoration guard; raw defaults separate |
| P02-A02-S12-03 | Every Rust-facing CXX/raw native entry has a complete exception boundary | Inventory all routes/73 legacy raw names and new diagnostic routes; inject standard/nonstandard/bad_alloc failures, sentinel/error/cleanup and destructor limits | serious | C04 | open | | Allocation-free raw diagnostics; no false successful Result |
| P02-A02-S12-04 | Lifecycle, binding coordination and public compatibility remain sound | Check shared raw/safe entry guard, factory/drop, reentry, Send/!Sync transfer, owned resources, aliases/receivers/sticky errors and unsafe contract | serious | C01/C04/R08/R09 | open | | No guarantee for arbitrary foreign clients |
| P02-A02-S12-05 | Native repairs compose in current safe/raw consumers | Default/repeat/reload/fraction timing, distinct Humdrum/clear/drop, nine real write-failure families and diagnostics, existing fonts/options/Paul/API regressions | serious | P02-D01/C03/C05; 25 roots | open | | No expandNever workaround for default timing |
| P02-A02-S12-06 | Matching new local prebuilt/source contracts work and reject stale ABI | Export/consume per-bundle trusted core/source/header/target/recipe; raw-only and CXX outside consumers, stock/mixed-header negatives, fallback and rebuild/reuse | serious | B02/B03/B09 | open | | No remote asset assumption or byte reproducibility claim |
| P02-A02-S12-07 | Current integration passes practical quality/MSRV/package gates | Make format/lint/test/coverage >=95% included lines, locked/fresh 1.85, supported features/packages, affected target links and real local consumers | serious | B06/B07/B08/R10 | open | | Sys/native and unavailable runtimes explicitly excluded |
| P02-A02-S12-08 | Documents, root reconciliation and review handoff reflect actual guarantees | Update safety/migration/freshness/producer notices/CI recipes, 25+1 root walk, exact pins/trailers and preserved evidence/limits | correctness-grade | B10; framework | open | | Arc02/Arc03 and external actions remain separate |

Transfer evidence · [T01/T03/T04/T05](../../../project04-verovio-rs-comparison/arc02-comparison-and-transfer/slice01-engineering-comparison-and-transfer/artifacts/comparison-and-transfer.md).
Existing rows 01–08 remain open. T01 reinforces rows 01–05, T03 rows 04/05,
T04 rows 06–08 and T05 rows 05/07/08. No implementation acceptance is implied.

Current continuation01 · 2026-12-29: all eight rows stay open. Row07 additionally
reconciles accepted Project03 CI through a history-preserving local merge and
retains fresh1.85/manual/release/cache/inventory/feature gates; row08 records both
merge parents, T01–T07 consumption, badge and inherited warning limits. No criterion
or earlier native/ABI/raw/safe guarantee is dropped. [Assignment](cc-prompt-iteration01.md).
