# CDC verification · Slice08 S8a · 2026-12-29

Sol independently reviewed sourcea58eb784078c7a4c08771202dcea07569d61fbf7,
CC planning86ec11014bfaaece32b1f09a99a212b0f630c305 and preserved assignment.
**Accepted, all eight rows at independent consumer-delivery scope.**
Native stock7b6b58d8201a1f42245a09f20c024806bd9ae6ec remains clean.
No source/native edits by CDC, no release/native-safety acceptance.

## Independent evidence

Read all22 affected paths, including the complete revised shipped docs, CI,
deployment/feature code, inventory scripts and test differences. A large diff
read truncated; missing nonmechanical changes were recovered in bounded reads.
Test resource substitutions retain owned extraction and original serial markers;
the loaded-transfer test separately proves supplied-resource lifetime. Feature-
specific exclusions correspond to unavailable capabilities, not hidden failures.
No unsupported default/no-data rendering is claimed.

Independent make lint and RUST_TEST_THREADS=1 make test pass at this pin:
**433 runtime=327+89+5+8+2+1+1, plus85 doctests=518**.
The exception child repeats one test and is not counted twice. Independent
cargo+1.85.0 check --workspace --all-targets --locked passes. Safe no-default
all-target tests pass260 unit+73 integration=333; PNG-only all-target tests
pass280+89=369. Example targets contain no harness tests. Current CC-generated
coverage profiles independently report **4994/5192=96.19%**,198 missed,
toolkit2927/3050=95.97%. Sys filename-excluded/native uninstrumented.
CDC inspected profiles, not a new instrumented execution. Logs use
/private/tmp/p02-cdc-s8a-{lint,test,msrv,no-default,png,cov}.log.

Fixture parity, Python-O surface inventory and actionlint1.7.12 independently
pass. Inventory yields72 native C exports,73 Rust bindings,58 distinct direct
bridge method names and15 exact stock resources. This is an input/name-tripwire,
not full signature or semantic coverage; docs say so. Existing69+3/16/34 typed
scope and native failure/global/timing limitations remain explicit.

Actual clean committed packages at /private/tmp/p02-s8-package-committed/package
independently hash to CC's three recorded values. File counts safe28/sys36/
data27 match. Non-generated source payloads match the candidate; the safe
README correctly matches the workspace root README. Normalized manifest and
generated metadata are separate; packaged VCS points to a58eb78. Notices,
compatibility/build support, CXX sources and fixtures are present.
The exercised unpacked consumer differs only in the explicitly recorded
docs/test/comment/generated metadata, not production behavior. CC's raw/safe
Rust1.85 outside-ancestry resolution, source fallback, positive output and
Fresh repeat remain attributed at /private/tmp/p02-s8-consumers and related
fresh/package paths. Local sibling patches are necessary; unpatched registry
0.3 cannot establish the unpublished candidate. No registry/publication proof
is fabricated. Fresh lock resolution selected actual1.85 builds; newer-MSRV
optional locked packages do not imply selected compilation failures.

Deployment code defaults native macOS13.3 and rejects explicit lower targets
before acquiring/compiling source. Environment changes and selected profile
enter tracking/identity. Independent inspection selected an identity with the
actual current build-script hash and extracted its sole crc.o: LC_BUILD_VERSION
minos13.3/sdk26.2. Both SDK-derived26.2 then explicit13.3 flags occur in the
default tool arguments; effective output confirms the final override. Full
consumer/CI guidance sets13.3 for Rust too. Lower12 rejection and full consumer
metadata remain CC-attributed. Earlier macOS execution is not established.

Sofie supplied exact-a58eb78 independent evidence:
 /private/tmp/verovioxide-p02-cross.PIRjQV/{s5-mJYKKk,goldrun-tBSsIK}.
Intel execution under Rosetta passes518, minos13.3; Linux ARM64/x86 workspace
tests/example link but are not run. Outside Rust1.85 consumer matches19/19
stock C++ outputs. Six README Rust blocks compile/run with actual fixtures/
harness context and Leland metadata; PNG/MIDI/SVG outputs are real. Her cached
actionlint evidence corroborates CDC's local run. These remain attributed,
not CDC executions or generic foreign-runtime support claims.

## Eight-row final walk

| Row | Disposition |
| --- | --- |
| 01 | Done. Feature/import/test/explicit-resource contracts inspected; default/no-data/PNG all-target behavior independently run. Raw source/no-CXX and other combinations remain CC-attributed with actual manifests/logs. |
| 02 | Done. Only yanked pin-project-lite0.2.16→0.2.19 lock change; fresh resolution and actual selected1.85 evidence read, current locked1.85 all-target check independently run. |
| 03 | Done. Actual package hashes/VCS/source payloads/fixtures/notices inspected; outside consumer/fallback applicability and sibling registry limitation explicit. |
| 04 | Done. Actual current native archive minos13.3 independently observed; default/rejection/tracking code traced, full consumer/CI profile evidence attributed. Earlier macOS/foreign runtime limits retained. |
| 05 | Done. Full ordinary CI commands inspected and actionlint run; local applicable gates pass. No remote execution claim. Legacy prebuilt workflow intentionally transfers to S9. |
| 06 | Done. Shipped docs, metadata, migration/credit and practical input/surface/notice freshness procedure match scope. No100% engine-safety claim. |
| 07 | Done. Current518/333/369 populations,1.85 all-target check and96.19% report independently reproduced; sys/native exclusions and attributed broader checks explicit. |
| 08 | Done. Eight rows and all25 roots+P02-D01 preserved; source has both trailers, stock/source clean. S7 native policy, S9 local prebuilt/Make/workflow and final release obligations remain open. |

B03/B04/B05/B09 prebuilt integrity/identity/target/profile and remaining Make/
workflow follow-through pass to S9 (planned S8b), independently of held S7.
Final policy-dependent native revalidation,0.4.0 bump and release assets remain
held. No tag/upload/push/merge/workflow trigger/publication occurred.
