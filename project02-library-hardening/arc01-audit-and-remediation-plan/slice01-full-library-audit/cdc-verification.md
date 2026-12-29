# CDC verification · accepted diagnosis · 2026-12-28

Sol, CDC, independently reviewed Luna's audit commit
`90194c218a52b142335e370770b29c2addbb5d02` against the issued prompt at
`2bcde370a69260725bef4c7d6e9919895ad01023`. **Accepted as diagnosis**,
with the precise reviewer qualifications below carried into the remediation
roadmap. This does not accept the defective library or establish release
readiness. No material report repair or corrective iteration was necessary.

## State and reviewed scope

Implementation `hardening/0.4.0` remains
`a2be888a958c96c88b1f9fec49c24d844058695f`; native remains
`7135340c3cbcdf3980e1c11c5311dab59fc17094`. Both had empty tracked and
untracked source statuses before and after review. Existing ignored outputs
were preserved. The audit commit touches only six dated workbench reports,
its ledger and CC closing report, with both required commit trailers. All
eight opening rows remain identifiable. This two-contributor review is CDC
review of CC diagnosis; Sofie's independent arc composition is still pending.

CDC read every changed report, proposed close and ledger, checked the current
open set and source/native state, and inspected the primary source witnesses
for all root groups. The prior read-only preparatory boundary inspection also
covered native constructors/destruction, strings, log/global/locale state,
shared Humdrum storage, build/cache/target paths, dependencies and workflows.
This is independent source/report reconciliation and focused reproduction,
not a second claim to have reread every one of CC's 13,348 Rust lines.
Intake/readback and reading extents remain CC-attested; their obligations match
the assignment. Tool receipts do not prove attention or comprehension.

## Independently checked evidence

All commands ran locally against the stated source on Darwin arm64. Source
inspection and incidental inline queries are the proof method for static
claims; no new verification tool product was introduced.

- `git ls-files -z`, complete non-resource paths, clean status and Rust line
  counts reproduced **2,656 entries = 2,614 resources + one gitlink + 41 other
  entries**, and **13,348 Rust lines** including examples/tests/build.rs.
- A complete declaration query normalized Rust return/argument types and
  parameter order against both `tools/c_wrapper.h` and `.cpp`: **61 / 61 / 61,
  zero mismatches**. This proves declaration agreement, not native safety.
- All 2,614 tracked resource files were byte-compared to their corresponding
  pinned `verovio/data` paths: **zero mismatches**. Feature claims still fail
  independently of provenance.
- Existing `.crate` archives were inspected directly: safe 15 entries, data
  2,620, sys eight; no `test-fixtures/` or top-level LICENSE/NOTICE/COPYING
  entries. This confirms the package omissions without claiming legal advice
  or a successful independent packaged build.
- The exact option projection is the set of keys at
  `$.groups.*.options` in the native response, compared to all 37 typed fields
  under their serde camelCase rule. Reproduced **210 native names**, with the
  six reported spellings absent. An initial reviewer query mistakenly read
  group `name` values and returned eight group names; it was corrected to the
  actual option-key projection before drawing a conclusion. Name agreement
  alone still cannot prove supported values or behavior.
- Sofie's inspected `target/p02-evidence/public.rs` binary was rerun with an
  isolated cwd `/private/tmp/verovioxide-p02-cdc-0d0pdd6i`, a read-only fixture
  symlink and new output directory. Exit zero, with the expected caught debug
  panics: missing-parent MIDI `Ok` and no file; invalid SVG `Ok` and sentinel
  replaced; both typed MEI controls kept score output, while raw
  `scoreBased:false` added pages; both reversed SVG/PNG file ranges returned
  `Ok` and created directories while memory ranges panicked; scale zero
  returned `Ok` alongside native rejection. This independently reproduces
  C03/R03/R05/R06. The MEI probe's crude score substring can also match a
  nested score inside page-based output; **presence of pages and native
  GetMEI's scoreBased reader**, not absence of that substring, discriminate.
- An additional sequential public-path witness constructed and loaded two
  handles from the existing MEI fixture; the second fixture changed only the
  first note's pname c to g. Distinct conversions were a positive control.
  After B converted its fixture, **A.get_humdrum equalled B's conversion and
  differed from A's**. Exit zero. This strengthens C05 without concurrent UB.
  Temporary source/stdout/stderr remain at the directory above; the minimal
  reproducer below makes the observation independently repeatable.
- `cargo +1.85.0 check --workspace --locked --offline` independently rejected
  resvg/usvg 0.46.0 requiring Rust 1.87 before native compilation. This is a
  genuine declared-MSRV failure, not an unavailable-tool assumption.
- `make -n publish-dry-run` again expanded to per-crate `cargo package --list`.
  No publish or push recipe was executed. Current Cargo help/documentation
  independently confirms `cargo package --workspace` and
  `cargo publish --workspace --dry-run`; a custom registry is **not a mandated
  remedy** for the sibling-package problem when these native commands suffice.
- All local audit Markdown links resolved. Result headings give **25 unique
  roots: four Blocker, eighteen High, three Medium**. R02/R04 remain deliberate
  unused IDs. Commit scope, attribution and whitespace checks passed.

The original full default suite, lint and coverage runs remain **Sofie-attested
execution evidence independently inspected by CDC**, not fresh CDC runs. The
baseline log's passing groups sum 303+80+23+8+80+4+1 = 499; 414 runtime and
85 doc tests. Coverage is 3,829/4,046 included lines, **94.64%**, with 217
missed; native/sys exclusion and the lack of threshold enforcement remain.
No identical lengthy native build was rerun merely to copy that result.
The existing no-default all-targets failure and external release inventory
also retain their original attribution. No remote action occurred in review.

### Minimal C05 witness

Run from the pinned source with the existing compiled library (or a normal
subsequent build). Use local fixture content; no external musical source is
needed. `with_resource_path` avoids unrelated repeated extraction.

```rust
use std::path::Path;
use verovioxide::Toolkit;
fn main() -> verovioxide::Result<()> {
    let mut a = Toolkit::with_resource_path(Path::new("verovio/data"))?;
    let mut b = Toolkit::with_resource_path(Path::new("verovio/data"))?;
    let original = std::fs::read_to_string("test-fixtures/mei/simple.mei")?;
    let changed = original.replacen("pname=\"c\"", "pname=\"g\"", 1);
    a.load_data(&original)?;
    b.load_data(&changed)?;
    let expected_a = a.convert_mei_to_humdrum(&original)?;
    let expected_b = b.convert_mei_to_humdrum(&changed)?;
    assert_ne!(expected_a, expected_b);
    assert_eq!(a.get_humdrum()?, expected_b); // Baseline defect witness.
    Ok(())
}
```

The runtime witness was compiled with `rustc --edition=2024`, the existing
`target/debug/deps/libverovioxide-4d7c8959d6e03eb8.rlib` and
`-L dependency=target/debug/deps`; no C++ rebuild was needed. Its verbose
native conversion warnings are retained in the temporary stderr and do not
supply the asserted cross-handle comparison.

## Reviewer qualifications and repair handoff

Preserve Luna's reports as the original diagnosis; these points qualify their
application without retroactively rewriting the doer's record.

1. **R09 is absent from the synthesis table.** Its report/index finding is
   sound; carry it explicitly into the remediation map, with c_char and
   AArch64 Linux target checks. This closes the synthesis omission for handoff.
2. **R06 repeats R12's escaping paragraph.** Own MEI option spelling under
   R06 and arbitrary feature-query JSON escaping under R12, exactly once each.
   The root count remains 25.
3. **R10's data test location is imprecise.** The five vacuous `has_*` tests
   are `data/src/lib.rs:329–351`; the nearby Bravura/Times content tests do
   contain assertions. Preserve those useful content tests and repair the
   actual vacuous functions. The PNG suite already includes image decoding;
   improve exact dimensions/pixels rather than claiming no decoder exists.
4. **B10's runtime wording needs care.** Compiled Rust dependencies are not,
   merely by existing, separately installed runtime dependencies. Preserve the
   useful promise that no separately installed Verovio is required, while
   accurately describing system C++ runtime linkage and other real constraints.
5. **R08 contains policy-sensitive observations.** Legacy unloaded all-pages
   returning an empty vector is demonstrably different from the typed error,
   but whether to unify it is a compatibility decision, not automatic evidence
   that every empty/sentinel result is defective. Preserve documented sentinels
   unless an approved change says otherwise. Invalid UTF-8 and native exception
   status still need distinct handling.
6. **Native global state and exceptions interact.** In addition to the C01/C04
   report traces, `Toolkit::LogRedirectStart/Stop` at native
   `toolkit.cpp:1590–1620` replaces global `std::cerr.rdbuf()` with per-instance
   storage. Conversion calls can throw between start/stop; the destructor
   does not restore that stream buffer. A catch-only shim can therefore leave
   global partial state and eventual dangling redirection. Carry this as
   expanded C01/C04 repair scope. A binding-only mutex does not synchronize
   unrelated host users of std::cerr or std::locale::global. Narrow source
   overlay design must remove/contain those host-global effects and validate
   exception cleanup, not merely prevent exceptions entering Rust.
7. **Build/packaging recommendations are alternatives, not mandates.** Prefer
   OUT_DIR/Cargo input tracking and cc parallelism before a new persistent
   cache product; current Cargo workspace package/dry-run support before custom
   local-registry machinery. Preserve existing overrides and feature contracts.

Unsettled Operator choices on licensing, public options and native policy stay
explicit. Conservative recommendations are to retain current Apache-2.0
package metadata, builder signatures and JSON representation, return specific
errors for unsupported effective options, reject setLocale:true, and use a
checked narrow OUT_DIR native overlay plus guarded ABI and matching new
prebuilt archives. **Recommendations are not new approvals.** Rust 1.85 and
publication pause are already binding. The next planning slice must describe
ready work and held decisions without requiring a new permission ritual for
unaffected authorised tasks.

## Row walk and verdict

| Row | Independent verification and result |
| --- | --- |
| P02-S01-01 | Complete inventory reconciled; report source/concept/concern map and intake/readback inspected against assignment. Accepted; reading receipts remain attested, not proof of comprehension. |
| P02-S01-02 | All ABI signatures compared; native lifetime/global/locale/exception/buffer traces checked, with new sequential C05 reproduction and C01/C04 expansion. Accepted within declared native scope. |
| P02-S01-03 | Production paths/native consumers and all Rust root witnesses inspected; public failures and exact option projection reproduced. Accepted with R06/R12/R08 qualifications. |
| P02-S01-04 | Every resource byte compared, feature/extraction/native font paths inspected; correct TempDir lifetime retained. Accepted; package legal conclusions remain with their owner. |
| P02-S01-05 | Build branches, source/cache/link/target evidence and Cargo/dependency behavior inspected; 1.85 failure and archive omissions reproduced. Accepted; foreign target runs remain unperformed. |
| P02-S01-06 | Test/doc/Make/CI claims reconciled, actual baseline figures inspected, test-oracle locations qualified. Accepted diagnosis; failing readiness gates are not repaired or waived. |
| P02-S01-07 | All reports/links/root counts reconciled; explicit supplemental R09, duplicate-root and source-location dispositions above complete the handoff. Accepted without changing Luna's report text. |
| P02-S01-08 | Eight scoped CC paths and both trailers checked, all rows walked, source/native unchanged, bubble-up examined and next plan amended. Accepted. |

All eight diagnosis criteria are **done with reproduced review evidence** as
specified above; retained baseline executions remain attributed at their
original strength. No source or release approval is implied. Native race
sanitizers, unsigned-c_char target compilation, other platform execution and
full independent packaged-consumer execution remain named validation gaps for
repair/release work. Broad engine assurance remains outside the audit.

The slice delivered its Arc01 diagnosis piece; the second slice can now plan
all 25 roots and the explicit reviewer qualifications. Arc structure is unchanged;
its current status and remediation-plan entry are updated. Sofie still owns
independent arc composition after that plan is reviewed. See the separate
[CDC retrospective](cdc-retrospective.md).
