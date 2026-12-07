# W9-A0 — General-Availability discovery audit (pre-registered; discovery-only)

**STATUS: ACCEPTED AND CLOSED (2026-12-07, commit `1550c23`).** All
eight classifications, seven ranked deficiencies and the pre-registered
W9-A1a/A1b gates retained verbatim. P1 is formally discharged through
the preserved Vintage A conformance evidence — no repeat run, no engine
promotion. W9-A1a/A1b may not begin before W8-F5 closure; W9-A2 stays
gated behind demonstrated consumer demand; metadata conversion and
additional packaging channels remain deferred; the Intel macOS runner
limitation stays explicitly retained.

Initiative: transition Manifold-Frame from a qualified image container
into a broadly consumable lossless image format. This document is the
W9-A0 audit deliverable. NOTHING was implemented by this audit.

## Pre-registration (frozen before execution)

Preserved constraints (absolute, carried from the initiative order):

- MNFX v1 wire grammar: FROZEN. No wire v2 work.
- C ABI: two-function surface, status values, caller-owned memory —
  UNCHANGED.
- Manifold production HOLD: IN EFFECT (engine-side governance).
- Research closures intact: R0–R3 closed, R4 declined, MNF-FC1 closed,
  GSE-02 `publish = false`.
- W7-B1 (pledged-src-size RSS lever) stays an INDEPENDENTLY GOVERNED
  Manifold-engine optimization candidate; the frame does not open it.
- No audio, video, multiresolution, or new compression-model work in
  the frame.
- No engine-dependency promotion: vendored lock-pinned **1.16.0 is the
  release authority**; 1.17.2 comparisons are non-promoting (the
  `37c940dd` Vintage B re-pin fixed exactly this class of drift).
- Do NOT recreate W6–W8 work: this audit cites existing evidence; the
  only newly executed artifacts are the rc2 qualification runs already
  recorded in `docs/w8f5-publication.md` (fresh-F4 vintages).

Method: every classification below cites repository evidence (docs,
tests, workflow definitions, run IDs, receipts) or the rc2 artifacts
generated on 2026-12-07. Deficiencies must be measured/demonstrated or
explicitly documented by the repository itself — no speculative gaps.

Audit acceptance: all eight categories classified WITH citations; every
deficiency grounded; the proposal carries explicit acceptance gates and
touches frozen surfaces only additively.

## Baseline at audit time (2026-12-07, HEAD `f6b31c1`)

- rc2 fresh-F4 qualification COMPLETE at `37c940dd`, engine **1.16.0
  authority vintage** (suite 90/90, CI 4/4, dry-run 7/7 jobs, B4 5/5
  both platforms, archives 9/9 SHA256SUMS, provenance pinned) —
  `docs/w8f5-publication.md`, Vintage B.
- The non-promoting 1.17.2 conformance comparison required by the
  initiative (item 2) is the PRESERVED Vintage A record (suite 90/90
  over the local tree, CI, dry-run, archive verification at `bae839a`)
  — it doubles as the P1 drift report and discharges a separate P1 run.
- F5 publication: candidate BLOCKED on the user-side interactive
  crates.io login (token never in chat, per design). Sequence, hold
  state and the publication base (`37c940dd` freeze ONLY — `02a4c9a`
  is superseded) live in `docs/w8f5-publication.md`.

## Capability inventory and classification

| Category | Class | Evidence |
| --- | --- | --- |
| 1. Installation | SHIPPED (0.1.1) / BLOCKED (0.2.0) | crates.io published `manifold-frame 0.1.1` (fresh-consumer smoke rc=0, `docs/w6e-verification.md`); 0.2.0 awaits step-2 credential — `docs/w8f5-publication.md`. No brew/nix/deb channels exist; none claimed. |
| 2. Binary distribution | PARTIAL | Required platforms `aarch64-apple-darwin` + `x86_64-unknown-linux-gnu`: builds + ten validate legs + consumer stacks green at `37c940dd` (dry-run 47881851857; SHA256SUMS 9/9 both; B4 receipts `producer_environment_used: false`), but the GitHub release stays HELD until the registry line is verified (Hold, w8f5). i686: CI-only validated (`.github/workflows/ci.yml`), distribution deferred. linux-arm64: deferred (package_release.py accepts any native triple — one matrix row when wanted). Windows: deferred. Intel macOS: opt-in leg, fleet UNAVAILABLE (retired macos-13 runners; recorded in release.yml + `docs/w8f4-qualification.md`). |
| 3. CLI usability | SHIPPED core / PARTIAL edges | `mnfx encode/decode/verify`; `--mnf8` pin (W8-F1; `tests/cli_audit.rs` 3/3 spawned-binary e2e); help on stdout exit 0, arg errors stderr exit 2; version banner from `CARGO_PKG_VERSION` (`src/main.rs:26`). Edges — DOCUMENTED, not silent (`integrations/README.md` Known limitations): RGB8-only encode (single-chunk embed) and RGB8-PNG decode; RGBA/16-bit containers ride raw/zstd + the C ABI; source-image metadata is not carried into MNFX by the CLI; no metadata conversion ("future feature", W8-F1 usage pin). |
| 4. Metadata conversion | DEFERRED | v1 preserves metadata chunks byte-exact with chunk order (README `Metadata` section; grammar rule 13); no converter surface; demand never demonstrated. W8-F1 deferred this deliberately. |
| 5. Platform support | PARTIAL | See row 2. Cheapest true extension: linux-arm64 (script support exists). Intel macOS externally blocked (no runners). |
| 6. External integrations | SHIPPED load-side / MISSING write-side | libvips loader + ImageMagick importer + raw C-ABI decoder: all SIX container formats decode byte-exact (`integrations/c-abi/abidec.c`; magick bridge covers rgba8/gray16/rgb16 with explicit BE↔LE) and ALL were REQUALIFIED at rc2 against the packaged ABI via the B4 gate (`b4-evidence.json`, linkage-audited, hostile rc==1). Write-side (vips/magick PRODUCING mnfx) does not exist; the W6-B note names the upgrade path ("a real loader wraps it in a VipsOperation or copies"). Adapters do not consume MNFX metadata chunks (documented). |
| 7. Documentation | SHIPPED | README current (status header reflects the rc2 requalification); grammar normative `docs/mnfx-grammar.md` (W0-frozen); `share/mnfx/capi-README.md` shipped in archives with the size-query-vs-reconstruction pin; per-gate ledgers `docs/w8[bf]*.md`; `integrations/README.md` known-limitations section is explicit. |
| 8. Independent consumer workflows | SHIPPED (0.1.1) / PARTIAL (0.2.0) | B4 consumer gate runs from downloadable archives ONLY (no cargo, no engine tree; linkage audit fails on build-path leaks) — green both platforms at `37c940dd`. The third-project REGISTRY consumer (`scripts/consume_release.sh`) verified at 0.1.1; its 0.2.0 re-run is F5 step 5, pending publication. |

## Demonstrated deficiencies (ranked by impact / cost / compatibility risk)

| # | Deficiency | Evidence | Impact | Cost | Compat risk | Disposition |
| --- | --- | --- | --- | --- | --- | --- |
| D1 | 0.2.0 unpublished — every downstream item (registry consumer, public release, tag) queues behind it | w8f5 step 2 (credential) | high | none (external, user-side interactive publish) | none | BLOCKED — user action; A0 does not move it |
| D2 | CLI decodes RGBA/16-bit containers only via the C ABI — no PNG output path for RGBA/Gray16/Rgb16 in `mnfx decode` | `integrations/README.md`; `src/main.rs` RGB8-only decode | medium | moderate (CLI-level image-io for the non-embedded formats; 16-bit PNG output) | low (additive CLI; wire + C ABI untouched) | W9-A1 candidate (a) |
| D3 | No MNFX write-side adapters (libvips/ImageMagick cannot produce .mnfx) | `integrations/README.md` (load-only bridges); W6-B VipsOperation note | medium | moderate (a real VipsOperation coder class; the packaged ABI needs no change) | low–medium (new adapter surface, hostile/linkage gates exist) | W9-A2, gated on demand evidence after A1 |
| D4 | No linux-arm64 archive leg | release.yml stage matrix (deferred by design; script supports it) | low–medium | low (one matrix row + runner) | low | W9-A1 candidate (b) |
| D5 | No metadata conversion (MNFX ↔ formats) | W8-F1 usage pin; README Metadata section | low | moderate | low | DEFER (no demonstrated demand) |
| D6 | No distribution packaging channels (brew/nix/deb) | absent from repo; never claimed | low | low per channel | low | DEFER (no demonstrated demand) |
| D7 | Intel macOS distribution leg | release.yml opt-in + macos-13 fleet finding (`docs/w8f4-qualification.md`) | — | — | — | BLOCKED externally (no runners); not actionable in-repo |

## Bounded implementation proposal (pre-registered; NOT implemented here)

Gate discipline for every item: the release-profile suite baseline
grows only additively (new tests appended, 90/90 rows stay 0-failed);
no wire/C-ABI change; dry-run + B4 receipts re-recorded per change;
CHANGELOG row + usage/docs updates accompany each; packaged-input diffs
checked against the qualified vintage (`37c940dd`) per the W8-F rule —
any change re-stamps the rc. Ordering constraint: NOTHING starts until
F5 completes (D1) — publication first, features after.

- **W9-A1a — CLI decode for RGBA/Gray16/Rgb16 → PNG.** Design space
  pre-declared: non-embedded formats decode from planes already
  exposed by the C ABI (`abidec.c` covers all six); the CLI adds the
  image-io encode of those planes (16-bit PNG). Acceptance gates:
  (1) spawned-binary CLI roundtrip tests for all six formats
  (cli_audit pattern, `required-features = [cli]`); (2) exact
  pixel-plane equality vs the w6e fixtures; (3) suite 0-failed with
  the new rows; (4) `integrations/README.md` limitation section +
  usage text updated; (5) no change to wire bytes, grammar, or the
  C header.
- **W9-A1b — linux-arm64 distribution leg.** Acceptance gates:
  (1) one stage_matrix row with `experimental: false` + native runner;
  (2) dry-run green incl. its ten validator legs; (3) B4 evidence
  receipts for `aarch64-unknown-linux-gnu` with `producer_environment_used: false`;
  (4) SHA256SUMS + provenance re-verified locally like Vintage B;
  (5) release notes list the third archive per the (version, target)
  contract.
- **W9-A2 — write-side vips operation (deferred behind A1 + demand).**
  VipsOperation wrapping the packaged ABI's decode+serialize path;
  same gate class as B4 (linkage audit, hostile rc==1, relocatability).
  Requires a demonstrated consumer before pre-registration as a real
  work order.
- **Explicitly NOT authorized by this audit:** metadata conversion,
  packaging channels, Windows, Intel-mac distribution (externally
  blocked), wire v2, engine promotion, W7-B1 work in this repo.

## Disposition

W9-A0 audit complete: discovery-only, no implementation, no gate
re-execution beyond the already-recorded rc2 vintage artifacts, frozen
surfaces untouched. Ranked deficiencies D2/D4 advance to W9-A1 with
gates; D3 to W9-A2 behind demand evidence; D5/D6 deferred; D1/D7 are
external. F5 publication remains the single blocking item for
general availability.
