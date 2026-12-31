# JOCForge 1.3.0 · Optimized Linux x86-64-v3 · Build 1

This release packages the native encoder for **Linux x86-64-v3**. It is based
on upstream JOCForge 1.3.0. The tested encoder revision is
[`53da5669`](https://github.com/zipkindev/JOCForge/commit/53da5669).
The CLI reports `jocforge 1.3.0`. The fork tag identifies the build separately
from upstream releases.

## Full-track comparison

The optimized build reduced full processing time from **52:30.23 to 22:39.28**,
a saving of **29:50.95 (56.85%)**. Both outputs matched byte for byte.

| Stage | Previous build | Optimized build |
| --- | ---: | ---: |
| Source extraction | 37.77 s | 37.87 s |
| Object decoding | 44.03 s | 40.48 s |
| JOCForge metering and encoding | 3,049.24 s | 1,261.71 s |
| Independent verification | 19.12 s | 19.17 s |
| Total elapsed | 3,150.23 s | 1,359.28 s |

The comparison used one 2:06:50.186 programme, a six-CPU quota on the same
Intel Core i7-13700K host, and Flat7x at 1,024 kbps. The previous build was
upstream 1.3.0 with an earlier ledger optimization. The candidate included
the cumulative changes and an x86-64-v3 build target. Each run started in
a separate directory and performed fresh extraction, object decoding and
metering. No prior measurement or input digest was reused. Filesystem caches
were uncontrolled. The live build ran first. The difference measures the
two builds together with their build settings on this workload.

An independent verifier checked all **237,819 frame pairs** for integrity,
JOC and object metadata. Direct comparison matched all **974,106,624 bytes**.
The output SHA-256 was
`f38ffd5015c77fdbacdd4606cdddcc2948b0c694b67ccc3dbb5cc8a7b68bf62d`.
The hash identifies the comparison output only.

A separate 150-second comparison alternated the builds in live, optimized,
optimized, live order. The previous build took 36.717 and 38.310 seconds.
The optimized build took 24.352 and 25.142 seconds. All four outputs matched.
The long run showed a larger gain as the previous writer slowed over time.

## What changed

- **Output publication.** Share verified ledger pages and reuse verified
  pair digests. Stage native Flat7x pairs in bounded batches. Commit only
  after synchronization and verified readback, preserving ordered receipts.
  Batch final candidate copying and verify the durable file.
- **Bit allocation and packing.** Reuse source-bound I0 allocation masks,
  count grouped D0 costs before materializing the selected map, and pack
  mantissas in order. Reuse coefficient fitting workspace and skip zero
  terms while preserving the existing arithmetic order.
- **Metering and input integrity.** Share contiguous audio windows, overlap
  native input reads with ordered callbacks, and verify the input digest
  across the meter and encoding passes. Fresh-input mode remains explicit.
- **Spatial processing.** Reuse carrier spectra, process post-window audio
  in blocks, and prepare independent spatial state and receiver lanes in
  parallel. Join results in the original order before committing state.

The release keeps the full canonical state digests and verification checks.
Experiments with shared PCM ownership and direct reader serialization were
excluded because their full-track timings did not improve.

## Scope and installation

The attached CLI is the Linux x86-64-v3 executable used in the full comparison.
The archive contains the executable, license and third-party notices. Check
the archive checksum before extracting it. Run `./jocforge --version` and
`./jocforge encode --help` to inspect the installed build.

The merged source includes upstream Python packaging and formatting-only
changes in two Rust test files. Workspace tests passed with 1,561 passing
and 5 ignored. Formatting and boundary checks passed. Clippy completed
with warnings.

The measured improvement applies to the native Flat7x workload described
above. Results can vary with profile, browser build,
processor and input. Playback compatibility and supported layouts follow
the upstream documentation. This release publishes a GitHub archive only.
