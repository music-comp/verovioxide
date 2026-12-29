# Source CI and release validation

Pull requests targeting `main` or `release/0.4.x`, and pushes to those
branches, run Linux stable and beta. Stable also checks formatting, Clippy and
documentation with warnings denied. Both lanes run workspace tests, doctests
and the MusicXML-to-SVG example, checking the resulting SVG and note content.
New runs supersede older runs for the same pull request. Push and manual runs
each retain their own concurrency group.
The routine lanes use default features plus `verovioxide-sys/force-rebuild`.
They compile bundled native source without enabling the legacy prebuilt
downloader. Beta is a forward-compatibility check, not an MSRV test.

The reusable source workflow wraps the C and C++ compilers with ccache and
retains the Cargo cache. Cargo cache keys include the native gitlink, producer
recipe, compiler and Rust identity. The compiler cache checks its actual inputs,
including headers and flags, when restoring objects across commits. The old
producer's unkeyed `target/verovio-cache` archive is bypassed by force-rebuild
on bundled builds. Cache misses remain valid builds.

macOS is available through **Manual and release platform validation** in
Actions. It is no longer an automatic PR check. Run it on the intended commit
when changing native or platform-sensitive code. The prebuilt release workflow
also requires the reusable platform validation before its existing platform
builds. This runs stable and beta on Linux and macOS with the real
`--all-features` selection, including the legacy prebuilt feature. A deliberately
empty local hash manifest makes that legacy downloader take its bundled
fallback without trusting a remote archive. This exercises fallback and the
rest of the feature population, and does not certify a prebuilt download.
The release matrix retains its existing platform checks. Manual prebuilt
dispatch must run on the supplied tag ref so validation and uploaded artifacts
refer to the same commit.

Before creating a release, confirm CI and manual platform validation passed for
the exact release commit. Hosted macOS and Windows release runners require
their own successful runs. Existing prebuilt production and native/MSRV
limitations remain for the library-hardening integration to resolve. No
workflow here establishes Rust 1.85 compatibility.
