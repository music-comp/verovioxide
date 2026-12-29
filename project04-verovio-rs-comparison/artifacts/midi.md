# Where MIDI belongs in Verovioxide

Sofie · 2026-12-29 · engineering evidence for Project 04

**Decision · approved, implementation pending.** Duncan accepted midly as a
Cargo-gated dependency. [Project 02 Slice 14](../../project02-library-hardening/arc02-library-remediation/slice14-optional-midly/slice-plan.md)
owns the 0.4.0 work. This supersedes the tests-only proposal. Duncan confirmed native export stays
available and all Rust-side interpretation uses midly APIs and types directly. Use strict parsing in separate checks.

**Firm scope boundary · 2026-12-29.** Duncan excludes synthesis output from
Verovioxide and vvoxide. This is not deferred work for a later release. Native
MIDI export stays available; optional midly remains mandatory for all Rust-side
MIDI interpretation. Live MIDI ports are separately unapproved. External players
can consume exported files without creating a synthesis API in either product.
The historical controls below remain evidence of MIDI transport/interpretation,
not an invitation to add audio output.

Duncan named **midir** and asked whether **midly** better serves this use.
The two libraries solve different parts of the problem.

| Responsibility | Owner and status |
| --- | --- |
| Convert a score to MIDI, including repeats, transposition and tempo | Verovio 6.5.0 already owns score semantics. Its [Toolkit](https://github.com/rism-digital/verovio/blob/7b6b58d8201a1f42245a09f20c024806bd9ae6ec/src/toolkit.cpp) returns base64 from RenderToMIDI. Its MIDI JSON, element values and timemap are separate native products. |
| Decode, return bytes and write files | Our local ae19c51 `crates/verovioxide/src/toolkit.rs:1935,2113` already returns base64 and decodes it on the file route. `render.rs:295` exposes Midi as a String result. Preserve these contracts. Share one base64 decode route returning Vec<u8>. Remove the bespoke signature check. Pass the native file through unchanged. Keep path and write errors at the destination. |
| Read events in an exported file | [midly](https://docs.rs/midly/0.5.3/midly/) supports SMF files. Use it for optional event inspection over caller-owned bytes. Keep lifetime and dependency version visible. |
| Send messages to a device or DAW | [midir](https://docs.rs/midir/0.11.2/midir/struct.MidiOutputConnection.html#method.send) sends individual MIDI messages. A player also needs event decoding, tempo-aware scheduling, cancellation and note cleanup. Consider a default-off CLI feature only when live output is requested. Keep [platform backends](https://github.com/Boddlnagg/midir#features) out of ordinary export builds. |
| Produce sound | Synthesis output is explicitly excluded from Verovioxide and vvoxide, not deferred. A separate external player/instrument can consume exported MIDI; no library/CLI synthesis API is planned. |

## What the comparator teaches

At eaa3c25 the [byte API](https://github.com/ro-ag/verovio-rs/blob/eaa3c2512c44b323441edf86882cb99073eec3f1/crates/verovio/src/toolkit.rs#L448-L481)
makes its output reusable. The file codec is a [regular dependency](https://github.com/ro-ag/verovio-rs/blob/eaa3c2512c44b323441edf86882cb99073eec3f1/crates/verovio/Cargo.toml#L38-L49).
The byte conversion itself only needs base64. Public track policy does more.
It [leaks allocated text](https://github.com/ro-ag/verovio-rs/blob/eaa3c2512c44b323441edf86882cb99073eec3f1/crates/verovio/src/midi.rs#L561-L597)
for markers, lyrics and cues, and [does the same for names](https://github.com/ro-ag/verovio-rs/blob/eaa3c2512c44b323441edf86882cb99073eec3f1/crates/verovio/src/midi.rs#L777-L796).
Repeated labelled transformations retain memory. Simple byte export bypasses
the policy. This is a design choice in the consumer of midly.

A standalone check borrowed a dynamically allocated track name while serialising,
then dropped the name and input. Re-parsing the owned output recovered that
name, the input lyric and the original 480-tick end. This disproves a need
for permanent allocations in that operation. It does not test a full editor.

## A check with real music

I read an existing 6.5.0 control export from the earlier native write checks
(`upstream650/nine.cpp`, `control9/out.mid`, SHA-256
`1e497203476c18e2ecd91a5d47eb1cba23715a9bf5fa718c714b23eca998323a`).
The paired MEI agrees with `test-fixtures/mei/simple.mei`. Quarter notes
ascend from C4 to C5, repeat C5 and descend to C4. The two C5 attacks
must stay separate. I checked all sixteen starts and ends, treating a
velocity-zero NoteOn as a release. The file has 120 ticks per quarter.
Onsets are 120 ticks apart. Each release falls 119 ticks after its onset.
Those exact release lengths describe this fixture and version only.

All these prefixes pass the four-byte MThd check at ae19c51. Retire that check. Results below
are for midly 0.5.3 with default features disabled, using std, then std + strict.

| Prefix of the same 189-byte file | Ordinary parse | Strict parse |
| --- | --- | --- |
| 4 bytes | rejected | rejected |
| 14 bytes, header only | accepted, zero tracks | rejected |
| 33 bytes, first track only | accepted, one track | rejected |
| 185 bytes, shortened final track | accepted, two tracks | rejected |
| Complete file | accepted, two tracks | accepted, two tracks |

Strict parsing catches these structural errors. Test the notes as well.
A syntactically valid file can contain the wrong music. For a new byte API,
check equivalent file and memory output, failure before writing on decode
error, and propagation of destination failures. Verify no feature is needed
for `vvoxide convert … -o score.mid` or bundle generation.

### Recheck

Scratch directory `/private/tmp/verovioxide-p04-smf.ze0P5l`. Input directory
`/private/tmp/verovioxide-p02-cross.PIRjQV/upstream650/control9`. Temporary
files are disposable. To reconstruct the control, create an isolated Rust
2024 package with `midi = ["dep:midly"]` and optional midly =0.5.3,
default features disabled, std enabled. Read successive prefixes with
`Smf::parse(&bytes[..n])` and compare to the table. For the complete file
sum delta ticks separately per track and compare attacks to
`[60,62,64,65,67,69,71,72,72,71,69,67,65,64,62,60]` at quarter boundaries.

```sh
cd /private/tmp/verovioxide-p04-smf.ze0P5l
score=/private/tmp/verovioxide-p02-cross.PIRjQV/upstream650/control9/out.mid
cargo +1.85.0 tree --offline --no-default-features
cargo +1.85.0 tree --offline --features midi
cargo +1.85.0 test --offline --locked --features midi --lib
cargo +stable test --offline --locked --features midi --lib
cargo +1.85.0 run --locked --offline --example notes --features midi -- "$score"
cargo +1.85.0 run --locked --offline --example notes --features midi,midly/strict -- "$score"
cargo +stable run --locked --offline --example notes --features midi,midly/strict -- "$score"
```

Rust 1.85.0 and local stable 1.95.0 passed the ownership and strict checks.
The optional dependency control added only midly with std enabled. This
isolated package does not establish the resolved graph of the workspace.
No Verovioxide source, production dependency or feature changed.
