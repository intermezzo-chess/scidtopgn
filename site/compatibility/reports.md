---
title: "Historical compatibility reports"
description: "Dated reports of compatibility checks, benchmarks, and the format audit, with the commit and platform each describes."
permalink: compatibility/reports/index.html
eleventyNavigation:
    key: "Historical compatibility reports"
    parent: "Compatibility"
    order: 7
---
These reports record checks made at one time, on one commit and one machine. They are kept as they were written, and aren't updated. **The problems they found are not current behavior**: each was fixed or decided afterwards, as the issues they link record. For what holds now, see the [compatibility matrix](/compatibility/matrix/) and the pages it links. The current check is the [compatibility check](/compatibility/testing/#the-compatibility-check), which runs on every pull request.

## Compatibility

| Date | Report | Commit | Platform | What it found |
|------|--------|--------|----------|---------------|
| 2026-10-26 | [SCID compatibility of databases written by scidtopgn](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/SCID_COMPAT_RESULTS_2026-10-26.md) | [`73e532e`](https://github.com/intermezzo-chess/scidtopgn/commit/73e532e) on `main` | macOS 26, arm64; SCID vs. PC 4.26 | A manual check, before the compatibility check existed. It found #55, #75, and #76, since fixed. The scripts and paths it names were never committed |

## Format audit

| Date | Record | Subject | Reference | What it records |
|------|--------|---------|-----------|-----------------|
| November 2026 | [Audit of the SCID database format reference](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/SCID_FORMAT_AUDIT.md) | `SCID_DATABASE_FORMAT.md` at [`8c49478`](https://github.com/intermezzo-chess/scidtopgn/commit/8c49478) | SCID vs. PC 4.26, SourceForge r3570, with probes on macOS | The outcome of each of the old document's 184 items, and the evidence, for [#145](https://github.com/intermezzo-chess/scidtopgn/issues/145). The [SCID database format](/format/) pages replaced that document. [Sources and verification](/format/sources/) describes how the format was checked |

## Benchmarks

Each benchmark ran `bench/run` on Caissabase 2022-12-24, 4.9 million games, as [BENCHMARK.md](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/BENCHMARK.md) describes. Their times and memory hold for that machine and commit, not as guarantees.

| Date | Report | Commit | Platform | What it measured |
|------|--------|--------|----------|------------------|
| 2026-11-11 | [Benchmark results, 2026-11-11](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/BENCHMARK_RESULTS_2026-11-11.md) | [`475db30`](https://github.com/intermezzo-chess/scidtopgn/commit/475db30b27824b8be5dd508481fde5c931a83d23) | Apple M1 Max, macOS 26.6.2, Rust 1.99.1 | Every operation on the full database, for #109. Importing it as one file ran out of memory, which #124 fixed |
| 2026-11-17 | [Benchmark results, 2026-11-17](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/BENCHMARK_RESULTS_2026-11-17.md) | [`3574fe2`](https://github.com/intermezzo-chess/scidtopgn/commit/3574fe2f22fe601f779b10df9296e2e9e8b79284) | Apple M1 Max, macOS 26.6.2, Rust 1.99.1 | Importing the database as one file, for #124. Three checks on appends failed, which #138 fixed |
| 2026-11-17 | [Benchmark results, 2026-11-17, after #138](https://github.com/intermezzo-chess/scidtopgn/blob/main/docs/BENCHMARK_RESULTS_2026-11-17-append-memory.md) | [`4621d1c`](https://github.com/intermezzo-chess/scidtopgn/commit/4621d1cc312d202df2efb1e44d47294c0d5c2d45) | Apple M1 Max, macOS 26.6.2, Rust 1.99.1 | The memory of appends, for #138. Every check passed |

The figures in [Large databases](/cli/#large-databases) come from the 2026-11-17 runs.
