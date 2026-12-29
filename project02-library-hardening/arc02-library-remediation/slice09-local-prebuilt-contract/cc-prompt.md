# CC assignment · Slice09 local prebuilt contract (S8b follow-through)

Luna, implement the independent verified local prebuilt contract, workflow and
Make follow-through after Sofie dispatches. Source a58eb784078c7a4c08771202dcea07569d61fbf7,
stock 7b6b58d8201a1f42245a09f20c024806bd9ae6ec. S8a independently accepted
at planning 3f6f543,518 tests/96.19%. Read
[plan](slice-plan.md)/[eight rows](ledger.md), S8a close/CDC review and actual
sys build_support/build.rs/CXX consumers/workflows/Makefile. Receive sole
source/planning/index/build ownership through Sofie. Preserve all supported
S3–S8a contracts and meaningful tests, raw73,1.85,69+3/16, exact stock data/
notices, Paul ancestry and P02-D01 default defect.

Implement one coherent local contract:

1. Export the exact core native archive chosen by Cargo JSON and its verified
   build identity into a new owned artifact directory. Never use first-match
   find/head, stale target/verovio-cache or another target's archive. Make the
   portable manifest schema explicit: engine 6.5/pin/consumed-input identity,
   exact raw ABI+editInfo compatibility shim/producer recipe, matching header
   identity, target, archive filename/size/hash and C++ ABI/runtime/configuration.
   Include effective mac deployment profile, compiler family/version and
   relevant defines/exception/RTTI/CRT/iterator/ABI flags; preserve diagnostic
   producer details but do not make absolute build paths a portable identity.
   Normalize compatibility fields deliberately. Current ABI remains stock/
   unguarded: no native-hardening claim. A manifest's archive digest is not a
   digest of a file containing itself.

2. Add explicit caller-selected local trusted manifest/bundle consumption.
   The caller's selected local trust source is the anchor; a checksum bundled
   with arbitrary remote bytes is not authenticity. No remote prebuilt/manifest download,
   release asset lookup or baked-in assertion of availability is needed.
   Validate bounded manifest/archive reads/copies, fixed safe file naming,
   schema/engine/source/header/shim/target/profile compatibility and actual
   size/digest before linking. Reject stale/malformed/truncated/corrupt/wrong-
   target/wrong-version/wrong-ABI/runtime/deployment/header cases. Test real
   production validators and boundary/error cleanup without giant allocation.
   Invalid explicit selection must have a clear documented failure/fallback
   policy; bundled fallback and force-rebuild source selection must be honest.
   Never touch the caller's artifact or unrelated files.

3. Raw-only use links this verified core, including all 73 symbols, with correct
   target runtime/link metadata and no CXX or engine source/header requirement.
   Safe use compiles its private CXX transport locally against the exact
   matching reviewed headers and compatible configuration, then links that
   core. Supply/verify the needed relative header payload or require an explicit
   matching local header/source input; prove a usable local route without an
   availability assumption. Existing separately hash-pinned source fallback
   remains permitted, but raw prebuilt must not acquire source/headers. Reuse
   existing configuration where suitable; do not
   silently use arbitrary local headers or a pre-generated bridge with a
   different CXX/native ABI. Refactor common configuration only as necessary.
   A local header/source override must match the artifact identity. Preserve
   safe serialization/owned lifetimes/Send/!Sync/poison/exception boundaries.
   Fail closed on unverified C++ runtime/CRT/iterator/build-profile combinations
   instead of claiming universal cross-toolchain/profile portability.

4. Prove the path with local stock test artifacts, not final release assets.
   Use existing compatible native outputs when valid. Run outside-ancestry
   Rust 1.85 raw-only and safe/CXX consumers in clean consuming targets, with
   native engine compilation demonstrably absent on prebuilt success (local
   bridge compilation is expected). Verify raw73, real SVG/MIDI/MusicXML/MIDI
   JSON/category help/typed aliases and useful error/font/resource behavior
   against the source route. Retain exact 19-output parent comparison where
   unchanged and applicable, label provenance. Exercise source fallback,
   prebuilt-only failure, explicit selection, mixed features and force source;
   check current Fresh reuse and relevant changed-input invalidation without
   introducing a second bespoke native cache. Record target/runtime/profile
   limitations; cross links never imply foreign execution.

5. Replace the legacy 5.7 prebuilt workflow/cache/output search with preparation
   using the same tested producer/validator and actual target/profile inputs.
   Remove implicit release creation/upload and write permissions/triggers.
   Local/static validation only: do not trigger any workflow or upload anything.
   Preserve a documented future verified 0.4.0 release asset path under
   music-comp/verovioxide's unprefixed 0.4.0 tag convention, with explicit naming/
   manifests for native and binding ABI identity. Do not contact assets, assume
   they exist or add legacy URLs/hashes as fallback. Final policy-dependent
   assets and platform support claims remain held; existing releases untouched.

6. Repair actual Make failures and inherited binary/publishing boilerplate.
   This is a library workspace: build/check commands must not remove unrelated
   bin/target outputs or report nonexistent placeholder binaries as success.
   Use truthful locked/workspace/feature quality commands as applicable, enforce
   the required 95% included line floor with exclusions shown, and preserve exit
   status on failures. Package and publish-dry-run must run real validation,
   not equate cargo package --list with readiness. Current Cargo supports
   package --workspace and publish --workspace --dry-run; use actual commands
   with stated tool/MSRV differences. Execute only nonpublishing dry runs;
   record genuine already-published0.3/unpublished-sibling registry blockers,
   never hide them behind a success message. No version bump or actual publish/
   push/cleanup action. Update command docs to tested behavior.

Update only affected manifests/lock/build support/producer scripts, tests/
examples, workflows/Make/docs and necessary package sources. Batch native
configuration/bridge edits, then Cargo-reuse Rust/docs iterations. No native
source/gitlink/resource changes, private overlay, unrelated API removal or
native policy choice. No actual release/version/ref/remote mutation. Any new
concrete product decision goes through Sofie while independent work continues.

Run make format+inspect diff, lint, test and coverage>=95%, exact numerator/
denominator/populations/exclusions; declared 1.85 and affected features/packages/
fixture/surface/workflow checks. Inspect actual packages after producer/build
changes and repeat affected outside consumers. Keep native assertions/OOM/
locale/logging/Humdrum/raw false-write/P02-D01 limits visible. S7 and final
policy-dependent revalidation,0.4.0 bump/release asset production remain held.

Write artifacts/validation.md with concrete artifact schema/trust/design,
negative/positive production evidence, exact pins/identities and all 25-root+
P02-D01 disposition; propose all eight rows and closing-report.md. Keep one
living roadmap and actual parent facts. Commit named source paths separately
from scoped planning paths with both AGENTS trailers. Return pins and ownership
through Sofie for independent CDC review. No self-acceptance or release claim.
