# Source CI and release validation

Pull requests targeting main, release/0.4.x or hardening/** and pushes to those branches run Linux stable and beta. Stable adds formatting, all-target
Clippy and warning-denied docs, supported feature tests and a real explicit
resource CLI smoke test and explicitly enabled binding fault hooks. Both run locked workspace tests and a MusicXML CLI render. The stable quality leg also checks the workspace
Goldberg score.
Only pull-request runs cancel their predecessors. Rust 1.85 is checked with
the committed lock and with a fresh MSRV-compatible resolution.

The reusable source workflow uses ccache for native compiler objects and
rust-cache for Cargo outputs. Cache identities include the native gitlink,
producer recipe, compiler and Rust identity. ccache validates actual compiler
inputs. A cache miss remains a valid build.

Manual and release platform validation runs the real all-features selection on
Linux and macOS, stable and beta, including the 13.3 macOS deployment profile.
Run it on the intended commit for native or platform changes. The manual local
prebuilt contract workflow requires platform validation first, then produces
and consumes a local trusted bundle. It has read-only repository permissions
and does not upload or publish artifacts. The separate local-prebuilt test
is necessary because all-features selects bundled force-rebuild.

Hosted runs must establish their own results on the exact candidate. Local
checks and workflow definitions do not establish hosted execution.
