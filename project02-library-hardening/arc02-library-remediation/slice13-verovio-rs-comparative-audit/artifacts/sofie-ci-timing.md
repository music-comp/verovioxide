# Why a three-minute test can still mean a seventeen-minute wait

The first experiment I recommend is a C/C++ compiler cache for bundled source builds. Keep the Rust dependency cache. Treat macOS runner availability as a separate problem and measure it separately. No CI change has been applied or timed in Verovioxide.

## Verovioxide on GitHub

I read all three visible CI runs through the GitHub Actions API. Wall time runs from workflow start to completion. The macOS annotation reports hosted arm64 capacity constraints. Five jobs were cancelled with no runner assigned and no steps executed. A compiler cache cannot help those jobs.

| Run | Elapsed | macOS outcome | Other failure |
| --- | ---: | --- | --- |
| [4ed1710](https://github.com/music-comp/verovioxide/actions/runs/52355477960) | 15m 02s | Both jobs cancelled before execution | None |
| [a2be888](https://github.com/music-comp/verovioxide/actions/runs/52363231015) | 15m 03s | Both jobs cancelled before execution | None |
| [edadb30](https://github.com/music-comp/verovioxide/actions/runs/52421155239) | 20m 58s | Stable cancelled, beta waited about 10m and ran for 10m 53s | rustfmt in options.rs |

On the last run all four Linux jobs reported a Rust cache hit. Each still tried the old oxur/verovioxide v0.1.0 hash manifest, got HTTP 404, then printed the force-rebuild warning. The [workflow](https://github.com/music-comp/verovioxide/blob/edadb30f006e8c9b964368ea483151f689f70d87/.github/workflows/ci.yml) activates both features with --all-features. The [build script](https://github.com/music-comp/verovioxide/blob/edadb30f006e8c9b964368ea483151f689f70d87/crates/verovioxide-sys/build.rs#L295-L319) explicitly bypasses its library cache in that mode.

| Latest job | Whole job | Slow step | Seconds from compiling sys to first reported library cache write |
| --- | ---: | ---: | ---: |
| [Linux stable](https://github.com/music-comp/verovioxide/actions/runs/52421155239/job/162157174153) | 414 s | Build 343 s | 343 |
| [Linux beta](https://github.com/music-comp/verovioxide/actions/runs/52421155239/job/162157174193) | 475 s | Build 415 s | 413 |
| [Clippy](https://github.com/music-comp/verovioxide/actions/runs/52421155239/job/162157173480) | 518 s | Clippy 486 s | 485 |
| [Documentation](https://github.com/music-comp/verovioxide/actions/runs/52421155239/job/162157174107) | 482 s | Docs 425 s | 424 |
| [macOS beta](https://github.com/music-comp/verovioxide/actions/runs/52421155239/job/162157173900) | 653 s | Build 507 s | 485 |

Cargo may buffer build-script output and compile unrelated dependencies concurrently. Treat the last column as the observed log interval. It is neither a profiler measurement nor a prediction of savings. The four parallel Linux intervals sum to 27m 45s of runner time.

The paused hardening branch at ae19c51 already removes the stale download, combines lint and docs, and exercises stable and Rust 1.85 plus fresh dependency resolution. Its feature matrix can still invoke the expensive native compiler repeatedly. Existing hosted runs establish timings only for main. Keep the accepted ABI and prebuilt integrity checks.

## What the comparison project actually runs

[ro-ag/verovio-rs at eaa3c25](https://github.com/ro-ag/verovio-rs/blob/eaa3c2512c44b323441edf86882cb99073eec3f1/.github/workflows/ci.yml) uses a Rust dependency cache plus ccache on Unix and sccache for MSVC. It includes both Linux architectures, macOS, Windows, Rust 1.85, nightly docs and Nix sanitizers. The ordinary workspace test uses default features. Optional-feature documentation does not execute the optional paths. Its [cache commit](https://github.com/ro-ag/verovio-rs/commit/896bf17bed0616ec24317fe46c46c1243eceb89c) reports 299 hits from 299 requests and a build falling from 554 to 29 seconds. This is the maintainer's observation. Expired historical logs prevented independently verifying the hit counts.

I selected all 23 successful CI workflow runs starting on or after 2026-06-22 UTC in the 58-run API response, through 2026-09-05. All 23 have seven matrix jobs and the aggregate gate. I used run_started_at to the last completed_at across jobs, avoiding updated_at, which can be months later. Individual job times are completed_at minus started_at. The [timing table](ci-runs.csv) includes run links and all durations in seconds. Success-only sampling does not measure reliability.

| Measurement | Median | At most three minutes |
| --- | ---: | ---: |
| Full workflow | 16m 57s | 0 of 23 |
| Linux x86-64 | 2m 22s | 20 of 23 |
| Linux arm64 | 2m 47s | 15 of 23 |
| macOS | 4m 20s | 10 of 23 |
| Windows | 14m 53s | 0 of 23 |
| Sanitizers | 13m 22s | 10 of 23 |
| Rust 1.85 | 2m 16s | 19 of 23 |
| Docs | 2m 18s | 17 of 23 |

The [fastest complete run](https://github.com/ro-ag/verovio-rs/actions/runs/27925879687) took 5m. On the [audited main commit](https://github.com/ro-ag/verovio-rs/actions/runs/32806687535) it took 18m 22s. A [quick Linux example](https://github.com/ro-ag/verovio-rs/actions/runs/33247692556) took 2m 29s for x86-64 and 2m 20s for arm64 with 16m 50s overall. Scheduled CodeQL and dependency audit workflows answer different questions.

## Attribution

Their [acknowledgements](https://github.com/ro-ag/verovio-rs/blob/eaa3c2512c44b323441edf86882cb99073eec3f1/README.md#acknowledgements) explicitly credit Verovioxide for a tarball-pinning pattern. Our [January build change](https://github.com/music-comp/verovioxide/commit/50a2f69feacf83907b260f84132e12ad8b68695a) predates that May acknowledgement. The [current sys script](https://github.com/ro-ag/verovio-rs/blob/eaa3c2512c44b323441edf86882cb99073eec3f1/crates/verovio-sys/build.rs#L3-L13) requires an initialized submodule. Searching reachable build-script history for tarball, .tar.gz and sha256 returned no matching commits. The evidence supports the attributed influence. It does not establish reuse of our wrapper implementation, or an active archive-download path in theirs.

## Experiment for Verovioxide

1. Start with the Linux stable bundled build in an isolated, otherwise identical workflow experiment. Keep [rust-cache](https://github.com/Swatinem/rust-cache) for dependencies. Wrap cc and c++ with [ccache](https://ccache.dev/manual/latest.html) using [cc-rs compiler wrapper support](https://docs.rs/cc/1.2.55/cc/). Save a bounded local compiler cache per compatible runner family, architecture, compiler, SDK or deployment profile, native flags and recipe version. Use a source revision suffix and a compatible restore prefix to seed changed builds. Let ccache validate each input and its headers. Keep Rust-only changes out of the native cache key. Check actual hit rates for generated headers and different Cargo output paths before broadening reuse.
2. Start with one cache writer per compatible family. Measure cache transfer and eviction. Avoid one remote upload per object on a fleet of simultaneous cold builds. GitHub documents [cache scopes, immutable keys and limits](https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching). Restrict trusted saves to trusted events. Never populate a release bundle from a PR cache or share an unchecked libverovio.a. The local prebuilt contract rejects custom CC and CXX. Keep those overrides out of the prebuilt producer, consumer and release validation.
3. Compare cold, identical rerun, Rust-only change, native source change, shared-header change and altered compiler or deployment target. Record queue delay, checkout, cache restore/save, C and C++ compiler calls, hits, misses, noncacheable reasons, Cargo timings, tests, full wall time and runner minutes. Verify unchanged test counts, real fixtures, output and identity checks. Demonstrate misses for changed inputs and correct builds with the cache unavailable. A useful target is a warm Linux stable job within three minutes, subject to measurement.
4. If successful, extend to other source jobs and combine compatible Ubuntu work only if measured savings outweigh extra serial time. Keep the genuine all-features and fresh-resolution checks. Keep a clean uncached source validation before release. Do not opt into the prebuilt path just to get a faster CI result.
5. Report macOS acquisition separately. Try one arm64 runner running both Rust versions with separate Cargo targets and a shared native cache. Compare against two parallel requests, since serial runs can hurt cold latency. Keep a real macOS check. Moving exceptional coverage to a different schedule would be a separate decision. Cancel superseded PR runs using [GitHub concurrency groups](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency). Preserve main validation and avoid duplicate branch-push and PR runs.
