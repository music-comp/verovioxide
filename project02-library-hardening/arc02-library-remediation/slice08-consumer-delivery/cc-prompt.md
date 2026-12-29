# CC assignment · Slice08 independent consumer delivery (S8a)

Luna, implement the remaining independent package/feature/MSRV/CI/docs increment.
Sofie dispatches and hands over planning/index/source/build ownership.
Source2264938c56de2781fbbb7fc5a1a56b5f9f471706, native clean stock
7b6b58d8201a1f42245a09f20c024806bd9ae6ec. S5 acceptance planning786e760;
518 tests,4994/5192=96.19% included lines. Read this slice's
[plan](slice-plan.md)/[eight rows](ledger.md), S5 correction/final review and
actual affected code/tests/docs. Preserve all supported APIs, old typed JSON,
legacy forwarding, raw73, Send/!Sync, owned resource/error contracts, exact15
stock resources/notices, Paul ancestry/pagination and current native limits.

Concrete work:

1. Make the advertised feature combinations real. Exercise raw-only sys with
   and without default features/source selection, safe default, no-default,
   bundled-data-only and PNG-with-explicit-resources, including intended
   all-target/example/doc/test builds. Fix concrete feature/import/target
   assumptions; use required-features only for examples that actually require
   them and meaningful feature-specific tests. No ignored/hidden tests or
   pretending no-data rendering works without resources. Demonstrate a no-data
   safe consumer with an explicit valid resource path and raw-only consumer
   with no CXX transport dependency. Preserve existing serial engine tests.

2. Verify fresh1.85 dependency resolution and current locked builds, not only
   the inherited lock. Resolve the yanked pin-project-lite warning and concrete
   dependency/MSRV failures with justified manifest/lock changes. Preserve1.85
   and current functionality. Use clean consumer lock/target or suitable
   isolated staging; record actual tools and resolution. No gratuitous mass
   dependency upgrade. Read-only registry fetching is permitted; no upload.

3. Package the workspace into a new owned output location (protect existing
   target/package artifacts). Inspect actual unpacked files/hashes, bridge and
   build-support sources, MIT/Apache/third-party notices, readme and fixtures.
   Remove drift between canonical and package-owned fixtures through a simple
   maintainable invariant/check. Exercise Rust1.85 raw-only and safe consumers
   outside checkout ancestry, including real output/custom-resource behavior,
   with source fallback/explicit-source modes as applicable. Local sibling
   staging/patches are acceptable and must be stated: unpatched registry
   resolution to our unpublished candidate cannot be invented. Verify generic
   package resolution as far as possible without a version bump/publication;
   record unavoidable exact-version registry limits separately.

4. Fix the proven macOS deployment discrepancy. Parent's full consumer works
   at MACOSX_DEPLOYMENT_TARGET=13.3; local native default currently inherits
   SDK26.2 while Rust defaults11, and stock to_chars fails below13.3 here.
   Provide a working native default using verified13.3, document/export13.3
   for full consumer and CI, and reject incompatible explicit lower targets
   with clear guidance before lengthy compilation. Keep native/Rust profile
   identity and rebuild tracking truthful; do not silently inherit26.2 into
   distributed archives. Inspect actual archive/consumer deployment metadata
   and run the full13.3 consumer. Earlier macOS and foreign runtimes remain
   untested. This is the verified build profile, not a blanket platform promise.
   Preserve non-macOS behavior and actual target-specific compiler selection.

5. Repair ordinary CI and local documented commands for the current workspace,
   MSRV, feature matrix, locked/fresh roles and actual example paths. Locally
   validate applicable workflow syntax and commands; no workflow dispatch or
   claim of remote execution. The legacy prebuilt workflow's5.7/cache paths/
   release upload contract belongs to S8b: identify it explicitly, never run
   it or treat its old output as current. No asset fetch/upload is required.

6. Update shipped docs/migration/crate metadata to actual current capabilities,
   repository identity and limitations, working feature/resource/font examples
   and provisional locale containment. Credit Paul Schuegraf/@pschuegr PR1
   and preserve system_max_per_page. Make coverage claims about the actual
  69+3 documented routes,16 nodoc classifications and verified options, not
   whole-engine/native semantic safety. Add/update a practical upgrade
   freshness check/procedure using the pinned headers/raw+CXX surface/options/
   resource/notice inputs and the living roadmap. Keep it source-grounded and
   small; no new audit framework or duplicate roadmap. Draft release-facing
   migration notes may remain unreleased; package versions stay0.3.0.

Batch any native build/config edits, then reuse Cargo outputs for Rust/docs
iterations. No bespoke native cache, weakened input tracking or foreign ABI
reuse. Build inspection must use the exact Cargo JSON output/identity, never
first-match find/head or stale target/verovio-cache. S8b will separately define
a versioned local prebuilt contract for raw and CXX users with matching stock
headers, source/ABI/shim/target/runtime/deployment identities, digest/size bounds
and positive/negative consumer checks. Final policy-dependent assets remain
held. Do not implement that contract speculatively in this increment.

Run make format+inspect diff, make lint, make test and make coverage>=95%;
record actual populations/numerator/denominator and sys/native exclusions.
Run declared1.85 and affected feature/package checks. Keep P02-D01 default
versus explicit timing, exception poison, thread transfer, real write failures,
PNG/MEI/query and real font/Paul witnesses; do not alter engine defaults.
No new source/native safety guarantee follows from green Rust gates.

Allowed source: affected Cargo manifests/lock/config, build configuration
(not engine source), tests/fixtures/examples/check helpers, ordinary CI and
shipped docs/notices/metadata as necessary. Preserve native gitlink/tree and
exact stock resource bytes. No private native patch, unrelated API removal,
version bump, tag, push, merge, remote mutation, workflow run or publication.
If a genuinely new product choice is necessary, report it through Sofie while
continuing independent work.

Create artifacts/validation.md with actual fixes/evidence/limits and25-root+
P02-D01 ownership reconciliation, propose all eight ledger rows and a scoped
closing-report.md. Update parent plan facts and living roadmap only within
this scope. Commit explicit named source paths separately from scoped planning
paths, both AGENTS trailers. Return exact pins and ownership through Sofie
for independent CDC review. Do not self-accept or mark native/release ready.
