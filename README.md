# manifold-frame

**MNFX** — a versioned lossless image container that wraps the
[Manifold](https://github.com/bageera/manifold) compression streams
(the `manifold-codec` crate = the MNF5–MNF9 encoder/decoder engines).
The wrapper adds image semantics at the format boundary — alpha,
16-bit samples, color profiles, metadata, orientation — without
modifying the engines: an MNF8/MNF9 payload embedded under MNFX decodes
byte-identically to its standalone decode. Design per ADR-009 and its
review in the manifold repo (`docs/adr-009-mnfx-review.md`).

## Status: v0.3.0 PUBLISHED AND RELEASED — crates.io 0.3.0 (cksum `1875412f…5c049220` verified, 2026-12-08) + GitHub release public (https://github.com/bageera/manifold-frame/releases/tag/v0.3.0, 2026-12-08T05:11:56Z, archives + SHA256SUMS + provenance verified; consumer receipts OK) — content: dead-API cleanup, six-format CLI decode-to-PNG, linux ARM64 leg (B4.4 imagemagick receipt = UNAVAIL on the ubuntu-24.04-arm image, recorded not silent), API boundary recorded; MNFX v1 + C ABI unchanged; engine 1.16.0 authority (docs/w8f5-publication.md, docs/w9a1-qualification.md)

Release qualification evidence: W8-F1 audit resolution + F2 conformance
(90 tests / 0 failed over the full release suite; fuzz distributions
identical to the frozen vintages) in `docs/w8f2-conformance.md`; version
+ ABI reconciliation in `docs/w8f3-version-reconciliation.md`; the
binary-distribution qualification (build/validate/consumers green on
both platforms; archives independently re-verified, 9/9 internal
checksums; provenance pins the qualified revision + engine 1.16.0) in
`docs/w8f4-qualification.md`. Wire format: **MNFX v1, unchanged**. C
ABI: **unchanged** (two functions, status values, caller-owned memory).

## Post-rc1 execution order

Measured gains before new research. In order:

- P0 — stamp `rc2` over the post-`1b099b6` tree, run the full
  release-profile suite, execute a fresh F4 qualification, then F5
  publish (blocked on the crates.io login).
- P1 — one-time conformance run at the current local engine tree
  (1.17.2), recorded as a NON-promoting drift report (reconstruction
  exactness, payload accounting, versions/commit identities vs the
  vendored floor). Passing local conformance does not authorize a
  dependency bump — release authority stays the vendored lock-pinned
  1.16.0.
- P2 — W7-B1 pledged-source-size memory lever (−56.6% RSS at +3 B
  frame cost, measured) is an ENGINE-repo promotion decision in
  `manifold-codec`; its production HOLD stays in effect.
- New research tracks (alpha structural coding, 16-bit joint
  modeling, region addressing, multiresolution, temporal): NOT
  authorized. Wire stays MNFX v1, frozen.

Execution order: 1. release correctness → 2. dependency conformance →
3. measured resource-efficiency → 4. demonstrated consumer need → 5.
new mathematical hypotheses only with evidence, in the owning repo.

Verification board:

| Gate | Evidence |
| --- | --- |
| Reproducibility (W8-B1) | `Cargo.lock` committed (engine pinned 1.16.0); CI vendors exactly the lock-pinned engine via `scripts/vendor_engine.py` (sha256-verified) and runs `--locked`; build provenance in `docs/w8b1-provenance.json` + per-CI-run artifact |
| Native CI + MSRV (W8-B2) | macOS runner job (vendored lock-pinned engine, `--locked` gates, cc smoke against the shipped `.dylib` via `integrations/c-abi/run.sh`) + a rustc 1.91 MSRV job over the committed lockfile; runner architecture recorded in the provenance artifact |
| Parser arithmetic (W8-A3) | Chunk-walk offset+length sums computed in u64 before any usize slice (`src/parser.rs`); hostile stored_len regression (`hostile_stored_len_cannot_wrap_the_bounds_check`) executed on a real 32-bit process in CI, debug + release |
| Binary distribution (W8-B3) | Verified on the runners (dry run 44077695255, commit b71e476): Linux x86-64 + macOS ARM64 build and pass all ten validator legs; `consumer-b4` green; artifacts downloadable; publish skipped. Intel leg opt-in (`include_intel_x86=true`) — UNAVAILABLE on the first dry run (macos-13 queued 9 h, no runner) |
| Independent consumer (W8-B4) | Executed green on both required platforms (same run): standalone C consumer (6 formats), libvips/ImageMagick W6 gates against the packaged ABI (linkage audit clean), relocatability, hostile leg, `b4-evidence-<target>` receipts with `producer_environment_used: false`; `consumer-b4` stage runs from the downloadable artifacts — no Rust build, no engine tree |
| CRC32C (W8-D1) | slicing-by-16 promoted (16 KiB const tables, no deps/unsafe): CRC 0.45 → 2.9–3.5 GiB/s; complete parse 58 → 4.8 ms at 16 MiB (CRC was ~90% of parse); bitwise oracle retained under test configuration; candidate matrix + attribution rows in `docs/w8d1-results.json` |
| Producer + audit (W8-E) | checked zstd plane producer (`encode::zstd_plane_chunks`/`zstd_plane_container`: bound-checked sample length, checksum enabled, raw_len zero, rule-13-proven, serialized through `serialize_checked`) — exact reconstruction on all six supported shapes; dependency audit recorded NEGATIVE (zstd already transitive via the engine; no feature flags) in `docs/w8e-dependency-audit.md` |
| Release qualification (W8-F1–F4) | retained CLI audit resolved (the `--mnf8` pin, the help split, u64 pixel-count reporting, the pixels-only contract, the C-ABI size-query pin — `docs/w8-remaining-audit.md`); historical conformance 90/90 (`docs/w8f2-conformance.md`); v0.2.0 reconciliation (`docs/w8f3-version-reconciliation.md`); distribution qualified at `02a4c9a` with archive hashes + provenance (`docs/w8f4-qualification.md`); publication state + the publish-gate incident in `docs/w8f5-publication.md` |
| Safety + limits (W8-E) | core crate `#![forbid(unsafe_code)]` + C-ABI crate `#![deny(unsafe_op_in_unsafe_fn)]` with every raw-pointer op explicitly scoped+SAFETY-documented; additive `DecodeLimits` enforced BEFORE the matching allocations (header fields, pixel count, chunk count, metadata aggregate, plane bound, per-embed payload budget) with MNF8 engine ceilings passed through and the MNF9 limitation recorded; C-ABI size query doubles as the resource guard (BUF_TOO_SMALL before any plane materialization) |
| Borrowed parsing (W8-D2) | `parse_borrowed`/`BorrowedChunk` (the ONE validation walk; `parse()` = the materializing wrapper) + generic decode core: 64 MiB raw parse 44 allocs/~470 MB → 9 allocs/~2 KB; raw planes decode zero-copy; metadata-heavy 64 MiB full-path RSS −25% (264.5 → 198.9 MB); parity suite proves acceptance/error/pointer identity incl. pure-append mutations; fuzz distributions byte-identical to pre-D2 vintages; rows in `docs/w8d2-results.json` |
| Container conformance (v1) | `tests/w6e_conformance.rs`: all six pixel formats (RGB8, RGBA8, Gray8, GrayA8, RGB16, Gray16) sample-exact through `serialize → parse → decode_pixels`, incl. raw/zstd/embed RGB8 arms; CI-runnable, no testdata |
| CLI + acceptance | `mnfx encode` (engine pick: MNF8/MNF9 race, smallest file ships), `decode`, `verify`; `tests/w5_acceptance.rs` + corruption/fuzz (`scripts/fuzz.py`: 340 trials/0 panics) |
| Corpus | `tests/corpus_embed.rs`: 30/30 files, embedded == standalone == source, +34 B framing exact |
| C ABI | `capi/` (`mnfx_decode`, `mnfx_rewrite_chunk`), status-code contract, ABI fuzz 180/0, `integrations/c-abi/run.sh` |
| libvips adapter | `integrations/vips/run.sh`: in-pipeline pixel equality, thumbnail, hostile leg controlled |
| ImageMagick adapter | `integrations/magick/run.sh`: rgba8/gray16/rgb16 import→export→memcmp == wire plane, thumbnail + PIL cross-check, hostile leg controlled |
| Release verification | `scripts/consume_release.sh`: fresh third-project build/run of the **published** crate (registry-only deps); result in `docs/w6e-verification.md` |
| Performance baseline | W6-D measurement-only: `scripts/w6d_bench.py` → `docs/w6d-results.json` + `docs/w6d-performance.md` (bytes, encode/decode medians, peak RSS, per class + profile) |
| GA readiness (W9-A0) | discovery-only audit `docs/w9a0-ga-audit.md`: the eight GA categories classified with evidence (installation, distribution, CLI, metadata, platforms, integrations, docs, independent consumers), deficiencies ranked (D1 publication blocker → D7 externally blocked Intel leg), and a gated W9-A1 proposal (CLI RGBA/16-bit decode → PNG; linux-arm64 archive leg) — pre-registered, nothing implemented; wire v1, C ABI and the engine HOLD all preserved |

W6-D highlights: balanced beats PNG-9 on every structured class
(0.15–0.34) and ties noise; decode 4–8 ms CLI / 1.0–3.4 ms in-memory;
encode RSS ≈ one zstd-19 arm's working set (~86 MB; mix6 arm 37 MB) —
W7-A `REJECTED: concurrency as RSS cause`, details in
`docs/w7a-candidate-concurrency.md`; W7-B1 attributed that working set
to the level-19 match-table workspace (chainLog 24; pledged-src-size
the measured lever, bounded-window a negative —
`docs/w7b1-rss-attribution.md`).

## Use

Rust (container-only crate; the engines come from `manifold-codec`):

```rust
let (chunk, stats, backend) = manifold_codec::mnf8::encode_mnf8(
    &pixels, dims, false,
    manifold_codec::mnf8::Profile::Balanced,
);
let buf = manifold_frame::serialize(
    &header,
    &[(ChunkType::Pixel, Codec::MnF8, &chunk)],
)?;
// ... parse/decode with manifold_frame::parse + decode_pixels
```

CLI (feature `cli`): `mnfx <encode|decode|verify>` — encode a PNG into
an MNF8/MNF9-based MNFX file, decode back (RGB8 via the engines),
verify exact reconstruction. `--mnf8=balanced|maximum` picks the
search profile.

C: `capi/` ships the ABI crate (`manifold-frame-capi`, in-repo; the
shipped dylib + `capi/include/mnfx.h` are the integration contract —
see `integrations/README.md` for the adapter set and their known
limitations).

Metadata: EXIF/XMP/ICC/CICP/OpenEXR orientation preserved
byte-exact with chunk order; duplicates of known metadata chunks
reject; metadata chunks are raw-coded in v1 (grammar rule 13); color
precedence ICC > CICP; orientation = EXIF 0x0112 > ORNT chunk >
header field > 1, independent of chunk order; samples never rotated
at decode.

## Versioning

The wire grammar is frozen for v1; the container publishes under
semver, now on the `0.3.0` release-candidate line (0.1.x and 0.2.0 remain
published and consumable; the 0.1.x calling contracts stay intact). The
C ABI keeps the two-function surface, status values and caller-owned
memory contract unchanged; the C consumer doc (capi-README.md, shipped
in the archives) holds the size-query-vs-reconstruction pin.
`CHANGELOG.md` carries the per-gate history. Engine work (including any memory-tuned
profile) stays in `manifold-codec`; the frame depends on it by
semver-compatible version pin, currently `1.14`. Release authority is
the vendored lock-pinned engine (1.16.0 in the F4-qualified archives);
the local working tree may run ahead — conformance there is drift
diagnostics, never bump authority.
