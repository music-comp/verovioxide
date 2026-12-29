# Slice01 validation · CC working record

## Intake

Planning dispatch 49ef3beaf357ba2dc9fd96dc8602b67dd42e3fea. Source
hardening/0.4.0 a2be888a958c96c88b1f9fec49c24d844058695f and native
7135340c3cbcdf3980e1c11c5311dab59fc17094 clean. arm64 Darwin,
rustc/cargo 1.95.0, rustc 1.85.0 installed; VEROVIO_SOURCE_DIR unset.
Existing target outputs, including verovio-cache, llvm-cov-target and
p02-evidence, remain protected. make help succeeded.

The issued prompt, parent plans, accepted roadmap and CDC qualifications
bind this slice to B01/B02/B04/B05/B06/R09 and early R10. Source builds must
use target facts, track inputs, avoid writing upstream and leave identity in
OUT_DIR. Native runtime safety and new prebuilt contracts remain later work.
Rust 1.85 and existing public forms remain binding. The complete build.rs
and manifests, C-char helper, query and PNG tests and fixture were inspected.
The same-context skill and planning intake from the preceding roadmap was
reused for the specified collaboration, project, verification, Rust, testing
and design contracts. AP-09/15–17/25/33/68–69, ID-13/18/39,
US-03/09/19/21/31, CG-BS-08–11 and CG-PUB-11 guide checked ownership,
portable types and real evidence. Existing conditional timemap tests can
skip their assertions. The new fixture must supply independent stable IDs.

## Source result and checks

Initial source commit `8128c558a857e3a0806a542ee2f4dac12e942e61` on
`hardening/0.4.0`; native remains
`7135340c3cbcdf3980e1c11c5311dab59fc17094`. Source and native clean
after the scoped source commit. Build script, shared bounded-I/O helper,
manifest/lock, build guidance, C-char helper, stable-ID MEI and serial
integration/build tests changed. No upstream files or existing shared cache, evidence or bin outputs were
modified. Cargo and llvm-cov wrote their normal build and coverage outputs.

Before the tracking correction, on arm64 Darwin, `make format` succeeded and the diff was inspected.
Final `make lint` and `make test` passed on Rust 1.95.0. Locked
`cargo +1.85.0 check --workspace --locked` and
`cargo +1.85.0 test --workspace --locked` passed on that source revision.
Each full test run passed 414 runtime tests and 85 doctests, with zero
failures or ignored tests. Runtime counts were 303 + 78 + 23 + 8 + 2.
The initial 1.85 test run failed at the shared 500 ms note boundary.
Native onset/offset comparisons include both notes at that instant.
The final test asserts both at 500 ms and only the second at 750 ms.

`make coverage` passed with **3,850 / 4,046 lines = 95.16%**, up from
94.64% at baseline. The report has 196 missed lines. Included module
coverage was data 93.81%, error/lib/options/query 100%, render 92.83%
and toolkit 93.49%. The Make target excludes paths matching
`verovioxide-sys`; native C++ is outside Rust instrumentation. This
percentage does not certify native safety, every platform or every
feature. The target reports coverage without enforcing the floor.

Logs: `/private/tmp/verovioxide-s1-final-{lint,test,msrv-check,msrv-test}.log`,
`/private/tmp/verovioxide-s1-coverage.log` and gate timestamps in
`/private/tmp/verovioxide-s1-final-gates.log`. These are local scratch
logs, with the durable results recorded here.

## Build inputs and consumer

A 14 MiB read-only temporary copy of the consumed native tree built using
`VEROVIO_SOURCE_DIR` and locked Rust 1.85. The build did not create
`include/vrv/git_commit.h` in the copy. Repeating the identical Cargo
check reported `Fresh verovioxide-sys` in 0.03 s. Appending a comment to
one copied header caused a real recompilation. The 601-file source
fingerprint changed from
`99ab8fd7e1fb1ea7f0102ec52933dcd3fe43c2305b70809cca0d810420aeda9e`
(original and initial copy) to
`594321c93aedfdc9716bf77781a1765ccbe813b01662e083733811e430695815`
(modified copy). The existing shared cache remained present; an invalid
explicit override failed with the expected `must contain src/` error.
Cargo JSON selected exactly one sys build-script output, and its
`verovio-build-identity.json` supplied the source, build and archive
hashes and `unguarded` ABI. Probe logs are in
`/private/tmp/verovioxide-s1-probe-*`.

A self-contained consumer under `/private/tmp`, outside workspace
ancestry, resolved a fresh Rust-1.85-compatible lock and ran
`cargo +1.85.0 run --locked` with its own copied fixture and target.
It rendered 25,482 SVG bytes. This checks a fresh path consumer, not a
published package or registry availability. The source lock was updated
selectively to resvg/usvg 0.45.1 and PNG-only image 0.25.9. The initial
full lock regeneration moved unrelated dependencies; it was replaced by
a targeted update before the final checks.

The feature-specific `force-rebuild` selects bundled compilation even
with `prebuilt`, while Cargo still reuses unchanged outputs. A fresh
target directory requests a fresh native build. No new persistent cache
or always-dirty rerun trigger was introduced.

The fresh consumer lock also listed inactive optional packages
`adler32furious` and `sirocco` requiring Rust 1.89. Neither appeared in
the consumer's selected `cargo tree --locked --target all -i` graph;
the actual 1.85 build and execution passed. This result does not certify
those optional packages.

`cargo +1.85.0 check --locked -p verovioxide-sys --no-default-features
--features prebuilt,force-rebuild --message-format=json` passed.
The selected sys identity reported mode bundled, ABI unguarded and target
aarch64-apple-darwin. No prebuilt release request was made. Final
`make format` left the committed source unchanged.

## Limits and ownership

Sofie reports an independent Linux AArch64 cross-check at corrected source
`b5d658f` using Zig, including the library check, example link and five test
links. This is attributed evidence. No Linux execution or native sanitizer
result is claimed.
The C++ engine remains unguarded. S2 owns native global state, exceptions
and instance ownership. S3–S6 retain the other repairs, remaining R10,
resource, feature, package and documentation obligations. No release,
tag, push, merge or publication occurred.

## Corrective source commit · downloaded-source reuse

Sofie independently found that watching freshly extracted OUT_DIR source
caused a second unchanged Cargo invocation to rerun the build script.
Follow-up source commit `b5d658ffbbcd41fd54fe9bbeaabadbba15a242e2`
tracks source directories only for external override/submodule inputs.
Downloaded source is pinned by the script and generated under OUT_DIR.
An existing uninitialized submodule directory is watched when present,
without watching a nonexistent path.

A clean `git archive` checkout without the native submodule ran
`cargo +1.95.0 check --locked -p verovioxide-sys -v` three times with a
fresh target directory. The first downloaded, verified, extracted and
compiled; the second and third reported Fresh in 0.07 and 0.03 seconds.
The downloaded source fingerprint matched the 601-file submodule
fingerprint `99ab8fd7e1fb1ea7f0102ec52933dcd3fe43c2305b70809cca0d810420aeda9e`.
Scratch logs are `/private/tmp/verovioxide-s1-fallback-{1,2,3}.log`.
The earlier checks above ran before this tracking-only correction.
The corrected final gate results are recorded below.

After the tracking correction, `make format`, `make lint`, `make test`
and `make coverage` passed again on the corrected source. The final
coverage report again measured 3,850/4,046 lines (95.16%). Corrected
Rust 1.85 locked workspace check and test also passed on `b5d658f`.
The final test run again passed 414 runtime tests and 85 doctests, with
zero failures or ignored tests.
Logs are `/private/tmp/verovioxide-s1-corrected-*.log`.
