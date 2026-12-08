# W9-A1 qualification — CLI pixel parity + linux ARM64 leg (executed; evidence-led)

Authorization: the W9-A1 execution order (2026-12-07) — W9-A1a within the
pre-registered CLI pixel-format parity scope, W9-A1b within the linux
ARM64 qualification scope, W9-A2/metadata/packaging deferred, no engine
promotion, no wire v2, no C ABI change. This document is the executed
evidence; publication (v0.2.1) is NOT performed here.

## Executed deltas

### W9-A1a — CLI pixel-format parity (commit `76a140d`)

- `mnfx decode` now writes ALL six v1 pixel formats to PNG through the
  bounded borrowed path: `parse_borrowed` +
  `decode_image_borrowed_limited` (W8-E2 ceilings enforced before the
  matching allocations; raw planes zero-copy; MNF8 embed ceilings pass
  through to the engine; MNF9 embeds keep the payload budget + the
  recorded limitation). `DecodeLimits::default()` — the open frame
  geometry, engine ceilings ACTIVE.
- The decoded plane IS the PNG wire layout for every v1 format
  (byte-interleaved 8-bit; the planar16 formats decode to big-endian
  interleaved samples — PNG's native byte order): samples pass 1:1,
  NO channel swaps, NO color-profile fabrication (the documented
  limitation stays; metadata chunks remain a serializer-path feature).
- New dependency: `png = "0.18"` — OPTIONAL, gated by and used only
  under the `cli` feature; the library/registry dependency graph is
  unchanged. Engine `1.16.0` vendored authority UNTOUCHED (the
  in-session lock accretion was re-pinned per the recorded trap before
  commit).
- Gates: `tests/w9a1_cli_parity.rs` — EIGHT spawned-binary cases (all
  six formats as raw arms + RGBA8/RGB16 zstd arms, split hi/lo planar
  containers): PNG wire metadata (color type, bit depth, dims) AND
  byte-exact sample equality asserted by reading the PNG back through
  the png crate; `tests/cli_audit.rs` 3/3 retained;
  `cargo fmt --all` + `clippy --workspace --all-targets --all-features`
  clean; full release-profile suite **91/91 over 20 targets, 0 failed**
  (previous 90 + the parity matrix; `corpus_embed` 604 s release).
- Docs: CLI usage text notes the decode contract; the
  integrations/README known-limitations section updated (encode stays
  RGB8-only; decode = all six; no color-profile attachment).

### W9-A1b — linux ARM64 native distribution leg (commits `89b8a5c`, `96baf31`, `416f921`, `8a9b060`)

- Stage matrix: `ubuntu-24.04-arm` native `aarch64-unknown-linux-gnu`
  leg, `experimental: false`, conformance fixtures on. First run
  proved the native vendored-engine build GREEN immediately.
- Two machinery fixes surfaced and fixed during qualification, both
  records-only (no packaged inputs):
  1. `scripts/validate_release.py` accepted only `arm64|x86_64` —
     `aarch64` added with a documented identity arch-string mapping
     (`file` prints "ARM aarch64" on ELF arm64).
  2. `scripts/b4_consumer_gate.sh`: the B4.4 imagemagick gate on the
     arm runner is an EXTERNALLY CONSTRAINED leg, now a receipt-bearing
     `UNAVAIL` outcome (the Intel-leg "pass/fail/unavailable" pattern;
     printed loudly, in the receipt, never a silent pass, never a run
     failure unless a `FAIL:` row appears). Upstream reason, verbatim:
     the `ubuntu-24.04-arm` image resolves `MagickCore.pc` to
     **ImageMagick 6** (noble arm64 ports = IM6 only; lowercase
     `magick/` header layout, no `MagickCore/MagickCore.h`), while the
     bridge is the W6-C IM7 API (x86 ubuntu-latest resolves IM7
     7.1.2.18 and compiles the bridge green). Diagnostic facts in runs
     47921816659 + 47922756333.

## Qualification evidence (dry run 47925184320 at `8a9b060`; CI green at the same sha)

| Job class | Outcome |
| --- | --- |
| build × 3 (x86_64-linux, aarch64-linux, aarch64-macOS) | success (native vendored engine 1.16.0 tarball builds) |
| validate (ten legs per archive, per target) | success × 3 |
| consumer-b4 linux-x64 | B4.2/4.3/4.4/4.5/4.6 all pass |
| consumer-b4 aarch64-macOS | B4.2/4.3/4.4/4.5/4.6 all pass |
| consumer-b4 linux-arm64 | B4.2/4.3/4.5/4.6 pass; **B4.4 receipt-bearing UNAVAIL**; `producer_environment_used: false` |
| publish | skipped (dry run; no release side effects) |

Archive verification (downloaded, recomputed):

- `manifold-frame-v0.2.0-aarch64-apple-darwin.tar.gz`
  sha256 `242023ff…65ba3c6b` — internal SHA256SUMS 9/9 OK; provenance
  commit `8a9b06041e92`, engine 1.16.0, pkg 0.2.0, target
  aarch64-apple-darwin, runner arm64.
- `manifold-frame-v0.2.0-aarch64-unknown-linux-gnu.tar.gz`
  sha256 `0f2aebb3…e58819` — internal SHA256SUMS 9/9 OK; provenance
  commit `8a9b06041e92`, engine 1.16.0, pkg 0.2.0, target
  aarch64-unknown-linux-gnu, **runner_arch aarch64 recorded**.
- `manifold-frame-v0.2.0-x86_64-unknown-linux-gnu.tar.gz`
  sha256 `ec767ae1…245c577d` — internal SHA256SUMS 9/9 OK; provenance
  commit `8a9b06041e92`, engine 1.16.0, pkg 0.2.0, target
  x86_64-unknown-linux-gnu, runner x86_64.

The validator's own CLI leg ("encodes/decodes/verifies exact from
outside the tree") passed on all three packaged binaries — the CLI
parity path runs on the PACKAGED artifacts too.

## Bounded v0.2.1 release recommendation (NOT executed here)

Content (already on main, all additive or removal-of-never-documented):

1. The post-rc1 dead-API cleanup (`1b099b6`): remove
   `decode_pixels_limited`, `decode_image_limited`, `parse_limited`
   and the never-read `capi` feature flag from the shipped crate (the
   published 0.2.0 = the rc1 vintage carries them; the cleaned main
   has zero call sites, zero documented users).
2. W9-A1a CLI parity (six-format decode-to-PNG, bounded path).
3. W9-A1b linux ARM64 archive leg.

Recommended version: **0.2.1**. Semver note for the record: 0.2.1
removes pub functions that shipped in 0.2.0 three weeks ago — under
pre-1.0 0.x conventions and with the functions never documented in the
README/usage, this is the house-tolerable patch line; the strictness
alternative (0.3.0) would renumber the additive-era line for no
consumer benefit. 0.2.1 is the recommendation; the choice stays with
the release owner at the rc stamp.

Release sequence (each step's evidence recorded in the ledger):

1. Bump manifests `manifold-frame` + capi in lockstep to 0.2.1; stamp
   the rc (the F4 rule — version/content change = fresh F4): release-
   profile suite + CI + dry-run with the THREE-leg matrix; record the
   packaged `.crate` sha from a `37c940dd`-lineage-style freeze.
2. Registry publish → read-back + checksum verify →
   `consume_release.sh 0.2.1`.
3. Tag `v0.2.1` at the qualified revision; production run (the
   machinery now carries: the publish-gate (version,target) fix, the
   Tahoe B4 pkg-config fix, the `--repo` release-download fix, the
   aarch64 validator choice, the B4.4 UNAVAIL disposition).
4. Release notes carry the two standing qualifications VERBATIM + the
   linux-arm64 note: the B4.4 imagemagick leg is UNAVAIL on the nobl-
   arm64 image (upstream IM6-only), ABI coverage by B4.2/4.3/4.5/4.6
   and the validator's ten legs; revisit B4.4-arm64 when upstream
   ships an IM7 dev stack.
5. Registry read-back → draft verification → public release.

Explicitly NOT in 0.2.1: W9-A2 (write-side adapters; demand-gated),
metadata conversion, packaging channels, Windows, Intel-mac (retired
runner fleet), any engine-dependency promotion (vendored 1.16.0 stays
the authority), any wire/C-ABI change.

**DECISION 2026-12-07 (release owner): v0.3.0, not v0.2.1.** The
published-function removals (three pub fns present in the registered
0.2.0, never documented, zero known users) warrant the incompatible
pre-1.0 increment under Cargo compatibility conventions; the 0.2.1
recommendation above is overridden and the decision recorded in the
CHANGELOG 0.3.0 rc section. This document's 0.2.1 references stand as
the recommendation-of-record.

## Disposition

W9-A1 executed and qualified. Version remains 0.2.0 in the manifests;
no release, no tag, no registry action has been performed for 0.2.1.
