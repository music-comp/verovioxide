# CDC verification · Slice03

## Attempt 01 · 2026-12-28 · correction required

Sol independently reviewed CC source
`ff76903f60121ce3a0b3b7e1e278fc80a2f66390`, proposed planning
`b7ba7956843f0406a73d6974eba255dcbe3bc4cb`, against initial assignment
`695b5c8`. Native remains clean `7135340c3cbcdf3980e1c11c5311dab59fc17094`.
**Not accepted yet.** One preservation regression requires the preserved
[iteration01](cc-prompt-iteration01.md). CDC made no source edits.

Read all ten changed paths, complete affected production/test bodies and binary
ZIP fixtures, the eight rows and CC close. Independent `make lint` passed and
`make test` passed 428 runtime tests plus85 doctests (513 total), no ignored or
failed tests. Production length/JSON/budget tests and real limited-write child,
MEI, range and pagination cases executed. Independent llvm-cov report rederived
4012/4153 lines =96.60%,141 missed, sys excluded/native uninstrumented. Current
render95.18%,toolkit95.58%,query100%; data remains93.81%. Profiles were generated
by CC's candidate make coverage, not a fresh CDC instrumented execution.
The actual standalone+1.85 consumer compiled/executed this candidate for the
path probe. CC's full1.85 tests/feature checks remain attributed until correction
review; no fresh CDC full1.85 test is claimed in this attempt.

### Finding S03-F01 · preserve generic MEI path bytes

`RenderSpec for Mei` and `MeiOptionsBuilder` previously called native generation
then Rust `fs::write(path,...)`. They now delegate to `Toolkit::save_file`,
which invokes the legacy named method's UTF8 path validator. This adds a new
library precondition to those generic APIs and inferred `.mei` output. It is
unrelated to rejecting empty generation and can reject filenames the platform
filesystem supports. Preserve public behavior under the original assignment;
use a private checked writer/generation route without applying the named
method's path restriction. Named methods keep their documented prior rules.

The isolated candidate witness is at
`/private/tmp/verovioxide-p02-cdc-s3-path-fuutkfuf`, log
`/private/tmp/verovioxide-p02-cdc-s3-path.log`. On this Mac filesystem a raw-byte
filename reaches OS EILSEQ via unchanged generic SVG, but both MEI aliases now
fail earlier with RenderError invalid UTF8. This demonstrates the changed
precondition/error boundary; it is not a claim that this Mac accepted such a
filename or that CDC ran Linux. The source before/after proves the transport
change. Iteration tests must compare real OS behavior, with meaningful assertions
on both filesystem outcomes rather than silently skipping unsupported names.
Sofie explicitly confirmed preserving path bytes on generic routes.

### Eight-row walk and retained evidence

| Row | Attempt01 assessment |
| --- | --- |
| 01 | Reproduced checked0/INT_MAX boundaries and real MXL/benign invalid loads. Native corrupt-ZIP exception limit retained. |
| 02 | Reproduced range/page validation, unchanged destination checks and valid output. |
| 03 | Named and typed real writes/short-write errors reproduced, but new generic MEI UTF8 restriction prevents acceptance. |
| 04 | Reproduced pure numeric/budget boundaries and decoded normal PNG; no huge allocation. |
| 05 | Reproduced scoreBased inversion/precedence and parsed real XML/file effects; rerun affected file paths after correction. |
| 06 | Reproduced literal escaped/ordered/duplicate JSON and actual query. |
| 07 | Current Make test/lint and report floor reproduced; original1.85 full checks attested, final correction gates pending. Paul ancestry retained and real pagination executed. |
| 08 | Scoped ten-path source commit has both trailers; options.rs change is only rustfmt of Paul's test. Preservation finding prevents final close. |

No root or row is dropped. The initial CC close remains preserved. Actual
remaining raw IO/global/locale/Humdrum/exception policy and stock6.5 obligations
are unchanged. Candidate/probe results can be retained only with explicit
applicability after the narrow correction; changed file routes require fresh
checks. CDC independent logs use `/private/tmp/verovioxide-p02-cdc-s3-` prefix.
