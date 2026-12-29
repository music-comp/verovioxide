# Slice01 proposed close · 2026-12-28

CC Luna submits the build and ABI foundations for independent CDC review.
The six ledger rows are proposed done. CDC owns acceptance.

## Identity and scope

Planning dispatch `49ef3beaf357ba2dc9fd96dc8602b67dd42e3fea`;
source baseline `a2be888a958c96c88b1f9fec49c24d844058695f` on
`hardening/0.4.0`. Initial source commit
`8128c558a857e3a0806a542ee2f4dac12e942e61`, followed by the generated-source
tracking correction `b5d658ffbbcd41fd54fe9bbeaabadbba15a242e2`. Native
`7135340c3cbcdf3980e1c11c5311dab59fc17094` remains clean. The first source
commit contains 11 named paths; the follow-up changes only build.rs. Both
commits contain the required trailers. No upstream
changes, remote mutations or release actions occurred.

## Row walk

| Row | Proposed evidence |
| --- | --- |
| 01 | Cargo owns output and rebuild tracking. Read-only override, unchanged reuse, changed-header rebuild and invalid override rejection passed before the tracking correction. Downloaded-source reuse passed after it. |
| 02 | Target-aware cc, parallel builds, bounded stream/hash helpers and actual output identity are in place. Forced bundled selection passed with prebuilt enabled. |
| 03 | Locked Rust 1.85 check/test and fresh standalone 1.85 consumer passed. C-char matches the sys ABI. Sofie reports the final AArch64 Linux check and links passed; execution remains unverified. |
| 04 | Stable-ID fixture exercises typed queries, missing IDs and NUL errors. Native nondefault options and decoded PNG dimension/pixel assertions passed. |
| 05 | Make format/lint/test/coverage passed. Included Rust line coverage is 95.16% with 196 missed lines. Sys and C++ are excluded. |
| 06 | Source and native clean after scoped commit; evidence and close are confined to this slice. No native guard or release readiness is claimed. |

See [validation](artifacts/validation.md) for commands, counts, source
fingerprints, corrections and limitations. The source changes cover
B01/B02/B04/B05/B06/R09 and the early R10 subset. The prior failing timing
oracle was corrected using native inclusive onset/offset semantics.

## Bubble-up and next owner

Arc02 can use Cargo-owned outputs and the unguarded identity as the S2
substrate. Matching guarded prebuilt contracts remain S6 work. The
remaining R10 obligations stay with their affected repairs and S6.
Native policy remains pending with its recorded owner. Sofie reports
Duncan chose MIT OR Apache-2.0 for first-party code and removal of unsupported
fields/builders with a 0.4.0 migration guide. Later slices own those changes. Existing valid public forms and the
upstream submodule were preserved.

CDC independently verifies the source, ledger and evidence and writes
the retrospective. Sofie owns independent cross-target/arc composition
checks. Planning and source mutation/index ownership return through
Sofie on this scoped commit. No next slice or publication is claimed.

## Independent review follow-through

CDC accepted all six rows at `b5d658f`: [verification](cdc-verification.md)
and [retrospective](cdc-retrospective.md). The original CC record above is
preserved. Future engine/surface/licensing/font decisions are recorded in the
governing project and arc plans; no 6.5.0 or release acceptance is implied.
