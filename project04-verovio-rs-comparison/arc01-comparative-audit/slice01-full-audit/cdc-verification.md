# CDC verification · continuation01 · 2026-12-29

**Verdict: returned for correction02; slice and Arc01 remain open.** Sol is the
independent CDC reviewer of Luna's audit, planning
021d0d700262171e5a1e6d85e85bcc2337e28d54, against both preserved assignments.
No audit report has been silently repaired or accepted by this review. See
[the corrective assignment](cc-prompt-iteration02.md). No higher-scale close,
retrospective of completed work or Arc02 execution is asserted.

## Independent checks and limits

Original candidate remains clean at eaa3c2512c44b323441edf86882cb99073eec3f1.
I reconciled 69 tracked entries and 43 Rust files, and compared every original
regular-file byte with the prior independent scratch candidate: all match.
Its native checkout is 8d42439dc9231f6c87779287b542febcb3d609b3. I inspected the
actual manifests, public MIDI/lookup/Toolkit contracts, bridge/build reports,
all five language/tool reports, maps, index, synthesis and verification receipt,
and the consumed native logging and timing definitions. This is a review of
the submitted full audit; it does not claim a second full engine audit.

I executed the existing main, extra and layout witness binaries in fresh scratch
/private/tmp/p04-cdc-review.eqzgkc9z, each exit 0. [Retained outputs](artifacts/workbench/cdc-continuation01/main.log),
[extra](artifacts/workbench/cdc-continuation01/extra.log) and
[layout](artifacts/workbench/cdc-continuation01/layout.log) are fresh executions
of CC-built binaries, not fresh CDC builds. Their candidate source was matched;
I did not independently reconstruct the binaries. Main prints unknown-option
Ok and absent-ID Some(0); long-track solo leaves 32/33 audible. Extra prints a
lyric after EndOfTrack and catches the large-octave debug overflow. Layout
observes unchanged 2100px overlay versus a 1000px explicit-options control.
Program/channel and late-lyric observations need supported Format-1 controls:
the current one-track builders select Format 0 despite the helper's documented
Format-1 contract. Repeated IDs currently return the correct first (0,100)
lifespan, so that witness does not establish V12 as written.

Main also prints all-zero ElementTimes for notes n1/n2 while the score timemap
has n2 at 500ms and quarter durations. This discrepancy is absent from the
findings. Native 6.2.1 GetTimesForElement resolves the element in m_doc but
calculates the timemap on m_midiDoc. This is a source-grounded lead requiring
the clean controls prescribed in correction02, not inherited 6.5 diagnosis.
ResetLogBuffer unconditionally clears the global vector, including ordinary
render/load/query callers; V01 needs this default-path exposure accounted for.

The prior default/optional test totals, lint/docs/package/archive comparisons,
1.85 builds and unloaded abort remain CC-attested logs. I inspected the exact
MSRV failures and successful fallback default-library check; I did not rerun
full builds, aborts, sanitizers, hardware or cross-platform checks. No timing
experiment, source edit, original metadata mutation or external action occurred.

## Material return findings

- R01: audit-v2 requires Blocker/High/Medium/Low, consequence justification,
  ordered findings and direct witness links. The alternative high/serious/
  moderate taxonomy, detached receipts and late appended higher-risk roots fail
  that contract. Root count 27 is mechanically consistent, not yet accepted.
- R02: midly is an unconditional dependency and midi an unconditional public
  module. Rewriting is optional by API invocation, not a Cargo feature. Default
  1.85 fallback passes; a modern-generated lock rejection is bounded evidence,
  not proof that fresh compatible resolution is impossible. V15 lacks an actual
  platform failure. V25's optional raster 1.87 requirement has stronger evidence.
- R03: MIDI policy and lookup witnesses need the contracts/controls above;
  unsupported inputs or a passing control cannot establish the claimed defect.
  Retain original code/output at 021d0d7, replace active handwritten SMF builders
  with midly APIs and explicit independent event expectations.
- R04: account for the omitted timing discrepancy and default log-buffer writes
  with pinned native controls, without forcing a new root or a historical cause.
- R05: strengthen structural judgement: separate crate dependencies from runtime
  flow, trace ownership/change propagation, and distinguish systemic failures
  from local defects and intentional scope. V11 currently groups independent
  staff identity and curve geometry causes; reconcile roots without a quota.
- R06: the CC closing report has no explicit eight-ID row walk/artifact inventory/
  scope diff. Guidance receipts name broad sets without bounded pass extents;
  actual build macro/layout assumptions need evidence or explicit limits.

## All eight rows accounted for

| Row | Independent disposition and remaining correction |
| --- | --- |
| P04-A01-S01-01 | Open: pins/population reproduced; maps need R04/R05/R06 reconciliation. |
| P04-A01-S01-02 | Open: useful contracts inspected and several observations repeated; R02/R03/R04/R05 affect conclusions. |
| P04-A01-S01-03 | Open: native timing/global paths inspected; R01/R04/R06 remain. |
| P04-A01-S01-04 | Open: actual manifests/MSRV logs inspected; R02/R06 qualify delivery claims. |
| P04-A01-S01-05 | Open: workflow source and report reviewed; R01/R02/R06 require calibrated defects versus coverage limits. |
| P04-A01-S01-06 | Open: three witnesses executed with explicit provenance; R03/R04 and direct evidence links remain. |
| P04-A01-S01-07 | Open: provenance analysis is appropriately non-inferential; R06 must account for it in the close. No copying/licence finding requested. |
| P04-A01-S01-08 | Open: R01–R06 prevent acceptance of root synthesis and close packet. |

## Bubble-up and retention

The full-audit scope remains unchanged. Existing useful source analysis, passing
gates, packaging observations and careful historical attribution should survive;
CC may retain unchanged evidence at its original strength/date/pin. This review's
fresh witness/source evidence may be retained only within the limitations above.
Correction02 is audit evidence/report work, not third-party fixes, adoption or
new release requirements. P02/S12, P05 and Arc02 remain paused. Duncan's accepted
native-export/default and optional midly interpretation choice for Verovioxide
belongs to the separate existing P02-A02-S14 plan, not a claim about this
candidate's dependency graph. Sofie's higher-scale composition remains pending.
