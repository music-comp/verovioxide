# CC implementation · S5 · direct Toolkit safe bindings

Luna (approved Luna 6 High), implement direct stock vrv::Toolkit CXX+narrow
adapters for the safe Rust API; Sol (Sol 6.1 High) independently reviews, Sofie
dispatches/composes. Same Project 02 Autonomous authority/publication pause.
No agents, private Verovio patches, engine/global policy repair, blanket native
safety claim, new unchecked Send/Sync guarantee, tag/push/merge/publication.

Prompt relative to project02:
arc02-library-remediation/slice05-direct-toolkit-safe-bindings/cc-prompt.md
Receive source/planning indexes and build ownership via Sofie. Source
.worktrees/hardening, hardening/0.4.0 **8de13a6455ca9a04b1f8ca2a329fc4455e7e1941**,
native **7b6b58d8201a1f42245a09f20c024806bd9ae6ec** clean stock 6.5. S4 accepted,
raw 72+editInfo 73 and exact 15 resources/notices stay independent and unchanged.
Preserve Paul ancestor/control and all S1/S3/S4 useful behavior/paths/fixtures.

## Intake and binding design

Reuse loaded reliable instructions; recover missing sections. Skills root
/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills.
Read all applicable AGENTS, plans/ledgers, accepted S4 review/retro, living
Toolkit roadmap and S5 eight-row contract. Read full toolkit public/nodoc/
toolkitdef signatures and significant callers/implementations, current safe/raw
facade/error/render/query/options/resource/tests/build source and local CXX
1.0.198 UniquePtr/opaque/result/generated error sources. Use current collaboration,
project/work-verification; Rust anti-patterns/core/unsafe FFI US-02/03/05,
ownership/interior mutability/error/Send/Cargo native guides; actual C++ guides
11-anti-patterns then API/RAII/error/concurrency; testing 01–03 and software-design
boundary/units/names lessons. Apply exact invariants/proofs below, not a style essay.
Record concise source-cited intake/readback and actual evidence in
artifacts/validation.md, no separate receipt or duplicate inventory.

**Preferred:** CXX in sys beside current cc, optional internal bridge feature
enabled by safe crate; pin cxx/cxx-build together to **=1.0.198**, proven on 1.85.
Keep raw-only consumers free of unnecessary bridge compilation. Low-level
bridge operations must be private or explicitly unsafe hidden transport, not
public safe unguarded entry points. Raw 73 remains independent and unsafe.
The real implementation calls vrv::Toolkit, not upstream C wrappers.
Factory/stream/string/byte-slice adapters are expected: CXX does not automatically
bind std::string returns or ostream. No reinterpretation/copy of C++ layout.

Batch CXX declarations/adapters before the first expensive native build.
Use current Cargo reuse; Rust-only facade edits should leave native inputs
unchanged. A changed native bridge legitimately rebuilds. Do not add a bespoke
cache, new cache acceptance gate, weakened input watches or existence-only reuse.
Compile generated/adapter code with the exact stock target C++20/includes/
defines/stdlib and matching headers; include bridge/adapter/version in identity.
Private equivalent layout is acceptable if it preserves these contracts and is
explained; no unrelated crate architecture expansion.

## Concrete contracts and proof

1. **Ownership and old API.** Retain public names/signatures/receiver forms,
   including &self methods whose C++ methods mutate. Preferred private
   RefCell<owning NativeToolkit/UniquePtr> provides a scoped Pin<&mut> accessor.
   Never cast shared Rust references to mutable native references; no native
   borrow/pointer/string escapes the accessor. Factory is fallible/non-null;
   check before pin_mut. Keep bundled TempDir/resources alive until native
   destruction completes; Drop acquires the native guard and destroys owner
   exactly once before resource cleanup. Test partial initialization/failure,
   returned-copy independence and drop/resource removal. Preserve NUL/path/UTF8,
   checked lengths and generic file Path-byte contracts. New safe file routes
   generate owned output before checked Rust writes, avoiding raw false-success.
2. **Failures, fallbacks and state.** Every throwing boundary uses Result and a
   checked custom catch-all, including standard/nonstandard exceptions. Map
   native failure distinctly from ordinary false/empty/unknown-ID/encoding/IO.
   Add try_* alternatives for legacy infallible getters/void controls. **No new
   getter panic**: retain documented legacy fallback with accessible sticky
   native-error state. Keep first unconsumed error until explicitly retrieved;
   ordinary successful calls must not silently clear it. Per-handle pending
   error moves with its owner; static legacy logging/control errors need an
   accessible module error channel. All Result paths return the real error,
   never Ok(empty/zero) after an exception. Result-returning production paths
   must use fallible internal accessors (e.g. try_page_count), not legacy
   fallback getters that would hide a NativeError as an ordinary range failure.
   Post-exception handles reject more
   native use rather than assuming invariants survived; error retrieval must
   not require another native call. Do not silently clear poison/recover native
   state with reset. Define this behavior in public docs with a runnable example.
   Preserve legitimate old absence/invalid-UTF8 fallbacks separately, not blanket
   unwrap_or_default over every failure. Adapt strings as owned bytes where
   necessary to distinguish decoding from C++ exceptions.
   Inspect generated catch code and test standard/nonstandard/injected bad_alloc
   in isolated processes with first-party adapter controls, no engine patch.
   Actual OOM may terminate during error-report allocation; native noexcept/
   assertions/destructor failures are not recoverable promises. No panic/unwind
   crosses FFI; do not claim catch-all repairs engine invariants or std::cerr.
3. **Serialization, Send and TLS.** One binding-wide guard covers native parts
   of every safe call, constructor, destructor, legacy/fallible getter and
   static logging/namespace control. Scope it inside private native accessors,
   not around user RenderOutput/LoadSource callbacks that call public methods.
   Avoid nested guards/borrows; fail predictably on reentrant access rather
   than deadlock or unchecked aliasing. Keep !Sync and **preserve existing Send
   only with explicit proof**, never mark the low-level opaque type generally
   thread-safe just to satisfy compilation. Inspect Resources::s_defaultPath
   and Object::s_objectCounter/s_xmlIDCounter thread_local state: verify path/
   counter values are owned/copied, no source-thread references survive, IDs/
   queries/layout remain valid after move and later native object creation.
   Move a loaded toolkit to another thread, render/query/reload/drop or return
   it; compare owned content/IDs/resource lifetime. Add negative Sync proof and
   actual competing safe calls including construction/destruction/logging.
   Raw/foreign callers are unsafe and cannot be assumed to acquire this lock.
   State the exact binding-only guarantee; C01/C02/C04/C05/raw C03 stay open.
   If source/witness contradicts Send, raise that concrete compatibility decision
   before asserting it, while progressing independent work.
4. **Full ordinary capability routes.** Account for every documented 69 member
   declaration including lifecycle and three namespace functions. Preserve
   existing typed/direct operations and add:
   - category option help as owned text and fallible Rust writer, distinct
     MIDI/layout/all categories; native ostream is adapted, not exposed;
   - separate owned edit_response/edit_status, retaining edit_info compatibility,
     valid/invalid edit/selection with actual changed MEI/status;
   - owned MusicXML and MIDI JSON outputs plus checked file/typed request routes,
     real XML/JSON/MIDI/score content, unloaded/selection/IO failure cases;
   - all six safe text/music bytes/Base64/file registration forms, explicit alias
     and matching metadata, canonical returns, actual font selection/geometry.
     Check int narrowing and native 32 MiB font limit before oversized native
     allocations/casts; files may be read in Rust to preserve Path bytes, with
     the equivalent direct Toolkit byte route recorded. Base64/file paths must
     not bypass length/lifetime checks. No external font fixture needed.
   - direct JSON option access, native version/log/default/available/reset,
     validation/layout/seed/format/selection helpers and namespace environment
     controls. Keep bool logging semantics; full native log levels need a typed
     route. Resource default is thread-local, logging global; don't conflate.
   Prefer Result/owned strings/bytes for new methods, &mut self for new resource/
   configuration mutation. Match current public types for old routes, including
   native int Time converted to legacy f64. Preserve S4 loaded-score guards.
   Keep 16 nodoc capabilities explicitly classified; borrowed Options/buffers,
   locale/clock/device callbacks and wider engine APIs are not automatically
   safe or assigned here. Map capability-equivalent Rust IO routes honestly.
5. **Options repair.** Implement chosen removal of four unsupported fields and
   builders (svg_xml_declaration,svg_font_face_include,midi_tempo,midi_velocity),
   with migration and no silent different meaning. Retain supported controls,
   correctly serialize min_measure_width=>measureMinWidth and expansion=>expand.
   Preserve Paul and visible 1/4/2 pagination/all 16 measures. Verify supported
   typed keys against real native state and behavior, including bounded values,
   invalid types/ranges/unknown controls where a checked result is promised.
   Keep JSON forwarding coverage distinct from typed/checked/native effective
   coverage;227 schema entries (nine cmdOnly) do not prove 227 settable controls.
   Do not turn this into a generic schema-generator project.
6. **P02-D01 and existing regressions.** Default Times has the stock 0/0 versus
   scalar 500 discrepancy; explicit expandNever before load gives 500/1000.
   Keep the default witness and explicit positive control distinct in validation
   and migration documentation. **No implicit expansion/default change**, no
   synthesized successful timing, no ignored/xfail test hiding, no private patch.
   CXX migration does not fix or close D01; release readiness remains blocked.
   Native owner/Operator must resolve actual repair/compatibility separately.
   Preserve all S3 ZIP/range/sentinel/byte-path/short-write/PNG/MEI/JSON tests,
   root obligations and useful examples through the new transport.

## Validation, scope and return

Use existing direct/static/isolated probes at
/private/tmp/verovioxide-p02-cross.PIRjQV/upstream650 as attributed feasibility,
not executed proofs. New implementation needs its own actual gates. Compare
safe/glue object symbols for direct C++ Toolkit references and no safe C-wrapper
forwarding; raw C symbols remain independently linkable. Use required Make
format/diff,lint,test,coverage >=95% current included lines, locked 1.85 full
check/tests and a fresh outside-ancestry local package consumer. Test raw-only
and bridge/default/PNG/no-default library feature routes. Actual available
cross links include generated glue and examples/test binaries; record execution
separately and unavailable targets honestly. Native/CXX/filename exclusions
remain explicit; no coverage hiding or arbitrary version/MSRV bump.

Allowed: sys manifest/build/support/private bridge/adapters/tests/examples,
safe Cargo/lock/src exports/errors/toolkit/options/render/query/tests/examples,
affected root migration/docs/Make factual guidance and package sources/notices
needed by these additions. Existing stock gitlink/data/native text remains
unchanged. Do not remove supported API, rename raw compatibility or alter
source acquisition/prebuilt policy unrelated to glue. Keep native inputs/
generated outputs tracked correctly. Existing Cargo reuse, no custom cache.
All required source fixes, docs and tests belong on hardening, planning only
owns artifacts/validation, real close/ledger and factual parent/roadmap updates.

Return exact source/native/planning pins, eight proposed rows,69+3/16 route/
witness map, 25 roots+P02-D01 with owners, direct/error/TLS/lifetime/feature/package
evidence and limits. Commit exact source paths separately from planning, both
AGENTS trailers; release ownership via Sofie. CDC independently reviews and
writes retrospective. Five corrections maximum. No next engine/policy or
publication work is assigned.
