# W8-F5 — publication log (F5 GO received)

## Sequence state (live)

| Step | Status |
| --- | --- |
| 1. Freeze clean checkout of `02a4c9a` | DONE — `../manifold-frame-release` worktree at `02a4c9accd6f…`; packaged `.crate` sha `852e26841972192d8132329dd19455bc27602e54b6f56288886fe515613c6a2d` |
| 2. Publish `manifold-frame 0.2.0` | **DONE 2026-11-19T01:20Z** — the credential holder published from the authorized `02a4c9a` freeze; registry read-back (2026-12-07): index cksum `4b72c0a1eae45c6c5f1263fee58c5a015d0ffc2b45f80fe2e76a72d6299e82ed` == the downloaded registry `.crate` sha256 (this doc's `852e…` sha was an earlier packaging record, superseded by the registry's own bytes); content verified = the rc1 vintage (rc1 CHANGELOG header, the three owned+limits entry points and the `capi` flag present, in-crate engine lock 1.17.1 registry-resolved — informational only; the manifest ships the `1.14` floor). 16 downloads, not yanked. The "BLOCKED ON CREDENTIAL" state below the line is preserved as the historical record of the plan that this read-back closes. |
| 3. Registry availability + checksum | DONE 2026-12-07 (row 2's read-back: index/API consistent, checksum verified against downloaded bytes) |
| 4. `manifold-frame-capi` publish | DISPOSED-BY-DESIGN: `publish = false` verified in F3 (the archives are its distribution; not modified — that would change the approved candidate) |
| 5. Independent registry consumers | **DONE 2026-12-07** — `scripts/consume_release.sh 0.2.0` green (`CONSUMER RUN OK`): registry-only `cargo add manifold-frame@0.2.0`, lib raw-plane roundtrip exact, installed-CLI PNG→MNFX→PNG 16x16 exact RGB8 reconstruction (+34 B framing). Steps 2–5 complete → the hold condition for the production run is satisfied. |
| 6. Tag `v0.2.0` | **DONE 2026-11-19** — the original cut at `02a4c9a` was replaced by the annotated re-cut at `62535b4` immediately after the publish-gate fix (tag object `74aba629…`; local == remote; packaged inputs = the qualified rc1 vintage) |
| 7. Production binary workflow | **DONE-with-finding** — run 44436917212: builds, validates, B4 consumer stacks BOTH platforms ALL GREEN; NO guard refusal (the (version,target) fix held). ONLY defect: the publish job died AFTER draft-create + asset-upload at `gh release download` inside the non-git `/tmp/asset-verify` (`fatal: not a git repository` — gh repo inference). Machinery fix on main: `--repo bageera/manifold-frame` on the download line. The interrupted verification was completed externally (row 8) |
| 8. Draft verification | **DONE 2026-12-07** (external completion of the interrupted verify): release-layer SHA256SUMS OK on both archives; internal SHA256SUMS 9/9 OK both; provenance `62535b46` + `engine_version 1.16.0` (the authority vintage) + `package_version 0.2.0` + correct targets both platforms; registry `.crate` cksum `4b72c0a1…` matches index AND downloaded bytes; `consume_release.sh 0.2.0` green |
| 9. Public release + downloads | **DONE 2026-12-07T19:00:41Z** — draft flipped public: https://github.com/bageera/manifold-frame/releases/tag/v0.2.0 (two platform archives + SHA256SUMS). **W8-F5 CLOSED.** |

## Incident (caught by the designed guard, zero publication side effects)

The production tag run (44421511637) passed every build/validate/consumer
job; the publish job then REFUSED: `duplicate package version across
archives: 0.2.0`. Root cause: the tag→version consistency script's
duplicate check keyed on the version alone, while the contract ships ONE
version across TWO platform archives (false positive). Dry runs skip the
publish job entirely, so this was the FIRST-ever execution of that check —
the refusal was correct (nothing published, no draft created; verified:
only the 0.1.x releases exist).

Fix at `62535b4` (build machinery ONLY):

- duplicate check keys on (version, target), one archive per platform;
- the drafted release notes now carry the two standing qualifications
  verbatim (MNF9 resource exposure; fuzz-parity coverage scope).

**Packaged-inputs requalification check:** `git diff 02a4c9a 62535b4`
over the packaged set (Cargo.toml/lock, src/, capi sources+headers,
grammar, README, LICENSE) = **0 changed lines** — the candidate's
shipped content is byte-for-byte unchanged; only the publish gate
script + release notes changed. Requalification = the fresh tag run
(build + ten-leg validation + both consumer stacks + the corrected
publish), executed AFTER the registry publication per the approved
order.

## rc2 (2026-12-07) — publication base superseded

**CORRECTED BY THE 2026-12-07 REGISTRY READ-BACK:** crates.io 0.2.0
already existed (published 2026-11-19 from the `02a4c9a` authorized
freeze — see the sequence table); the rc2 plan below therefore governs
the POST-publication candidate lineage only. The registered 0.2.0 is
the rc1 vintage; the tag lineage follows the `02a4c9a` line (sequence
table row 6), and the post-publication rc2 content ships later under
0.2.1 (W9-A1 line).

Post-rc1 the candidate's PACKAGED inputs changed (`1b099b6`: three dead
API entry points + the unused `capi` feature flag removed; `f509ffc`:
README disposition state). The frozen checkout at `02a4c9a` and its
`.crate` sha `852e…2d` are SUPERSEDED — do not publish from them. The
publication base is the rc2 revision, gated on a fresh F4 (full
release-profile suite at HEAD + CI at the pushed sha + a release.yml
dry-run), after which the sequence table below resumes at step 2 with a
freshly cut freeze + packaged sha.

## Fresh-F4 execution log (rc2)

**Vintage decision (2026-12-07, post-qualify catch):** the first
complete rc2 pass ran engine **1.17.2** because commit `1b099b6` rode
an in-session path-dep `Cargo.lock` auto-update (1.16.0 → 1.17.2 —
the engine-tree drift trap, made real: any local cargo run rewrites
the lock and the vendoring follows the committed lock version). The
1.17.2 vintage was fully green but contradicted the standing
disposition (vendored 1.16.0 = release authority; local conformance
non-promoting), so the lock was RE-PINNED to 1.16.0 at `37c940dd`
and the release qualification re-runs on that vintage. The 1.17.2
evidence below is preserved verbatim as the drift-era record and
DOUBLES AS THE P1 DRIFT REPORT — a separately-run P1 is discharged.

### Vintage A — engine 1.17.2 (drift-era record, evidence complete)

- Full release-profile suite at `1a30825` (`--release --workspace
  --all-features`): **90/90 over 19 targets, 0 failed** — lib 46,
  cli_audit 3, corpus_embed 1 (662 s release vs 14,900 s debug),
  meta-differential 1, rate_control 1, w5 2, w6e 8, w7a 4, w7b1 3,
  w8d1 4, w8d2 parity 3 + probe 1, w8e limits 5 + producer 4, capi
  4 — identical totals to the rc1-qualified vintage.
- CI 4/4 at `1a30825` (run 47874521534: i686, macos, msrv, linux —
  all success in ~2 min).
- release.yml dry-run 47875191214 at `1a30825`: matrix_setup, both
  builds, both validates, Linux consumer stack, macOS magick/
  relocatability/hostile legs ALL GREEN; macOS consumer-b4 RED on
  B4.3 only — the Tahoe runner image's default pkg-config path
  resolved `vips.pc` but not `libarchive.pc` (a vips `Requires`)
  even though brew poured the whole dependency chain (libarchive
  3.8.11 confirmed in the install log). Environment resolution
  break, NOT a candidate defect. Machinery-only fix in
  release.yml: the B4 gate step exports PKG_CONFIG_PATH across
  every brew keg's `.pc` dirs on macOS; candidate inputs untouched.
- macOS re-run 47878324142 at `bae839a`: **completed/success** — all
  seven jobs green incl. B4 5/5 on both platforms (evidence
  receipts: `b4-evidence.json`, `producer_environment_used: false`).
- Archives independently re-verified (downloaded artifacts,
  scratch): internal `SHA256SUMS` 9/9 OK on BOTH archives; file
  hashes `dist-aarch64` `a83ddff5…6dc2351`, `dist-x86_64`
  `6f3d7c55…00bec4b`; provenance `git_commit = bae839a4…`,
  `engine_version 1.17.2` (VINTAGE A — see the decision above).

### Vintage B — engine 1.16.0 (release-authority vintage)

Re-pin at `37c940dd` (`Cargo.lock` single line, manifold-codec
1.16.0 restored). RESULT (2026-12-07):

- CI 4/4 at `37c940dd` (run 47881827100: i686, macos, msrv, linux —
  `--locked` against the re-pinned lock); CI also green at the docs
  follow-up `ad46b8a` (47882008544).
- release.yml dry-run 47881851857: **all seven jobs success** —
  matrix_setup, both builds, both validates, both consumer stacks
  (B4 2.2/3/4/5/6 pass on BOTH platforms), publish skipped.
- Archives independently re-verified: internal `SHA256SUMS` 9/9 OK
  on BOTH archives; file hashes `dist-aarch64` `8634ccb4…69fb4a2`,
  `dist-x86_64` `93cfceed…4021e83`; provenance `git_commit =
  37c940dd…` AND `engine_version = 1.16.0` on both platforms —
  the release-authority vintage holds.

**F4 (fresh) = COMPLETE at `37c940dd`/`bae839a4` line with the 1.16.0
authority pin.** Coverage honesty: the 90-test release-profile suite
exercised the LOCAL engine tree (necessarily 1.17.2 — the corpus leg
re-encodes through the path dep; evidence = Vintage A); the release
vintage 1.16.0 is covered by CI `--locked` (lib + capi + 32-bit
hostile) and the dry-run's vendored builds + ten validate legs +
consumer gates. Post-qualification commits (`ad46b8a…`) are ledger
docs only and touch no packaged input of the pinned vintage.
**Publication base (F5 step 1 freeze) = `37c940dd`**: re-cut the
release worktree there, `cargo package`, and publish that `.crate`
so the registry artifact matches the qualified archives; do NOT
publish from `02a4c9a` or from a drifting main checkout.

## Hold

The public GitHub release stays unpublished until steps 2–5 complete
(registry publish, availability + checksum read-back, consumer smoke at
0.2.0) — the draft staging exists precisely so the publication cannot
go out before the registry line is verified.

## W9 release — v0.3.0 (2026-12-08): CLOSED

The three-level sequence (post-publication candidate → qualification →
publication) completed under the standing gate contract. Engine
`1.16.0` authority preserved; MNFX v1 frozen; C ABI unchanged.

1. **Candidate + version decision** — rc stamp `4e2824f` (manifests
   0.2.0 → 0.3.0 in lockstep; capi package + dependency in step). The
   owner's DECISION: **v0.3.0, not v0.2.1** — the removal of three
   previously published public functions
   (`decode_pixels_limited`,
   `decode_image_limited`, `parse_limited`) warrants the
   incompatible pre-1.0 increment under Cargo compatibility
   conventions; recorded in the CHANGELOG 0.3.0 section and
   `docs/w9a1-qualification.md` (its 0.2.1 recommendation stands as
   the recommendation-of-record). Engine lock re-pinned 1.16.0 before
   the stamp (the in-session accretion hit again and was restored
   twice — the recorded trap is now procedural).
2. **Fresh F4 at the exact candidate** — release-profile suite
   **91/91 over 20 targets, 0 failed** (corpus leg 513 s release);
   CI green; three-leg dry run `47990244491` green (3 builds, 3
   ten-leg validators, 3 consumer-b4 legs).
3. **Registry publication** — `cargo publish` from the authority-lock
   tree 2026-12-08: sparse-index read-back `vers 0.3.0`, cksum
   `1875412f39fe9521c2c9da15839b992ff73b4314755424d22088ea545c049220`
   == the packaged `.crate` sha (byte-identical pre-publish package),
   not yanked, `max_version 0.3.0`. Contents verified: the three
   removed fns ABSENT, version 0.3.0, manifest floor
   `manifold-codec ^1.14`; the shipped in-crate lock is
   registry-resolved (informational — the identical precedent as the
   registered 0.2.0's 1.17.1 in-crate lock).
4. **Consumer** — `consume_release.sh 0.3.0`: CONSUMER RUN OK (registry
   only; lib raw-plane roundtrip exact; installed-CLI
   PNG→MNFX→PNG exact).
5. **Tag + production** — tag `v0.3.0` at `4e2824f`; production run
   `47991477807`: all nine qualification legs green (3 builds, 3
   validators, 3 consumer-b4). The publish job FAILED at its in-job
   asset check — "missing uploaded assets" for all three archives
   seconds after `gh release upload`: the known draft-asset
   propagation lag raced the single-pass check while the draft itself
   was already fully staged. Zero side effects beyond the draft
   (the flip step never ran).
6. **Independent draft verification** — all four draft assets
   downloaded and re-verified: external SHA256SUMS 3/3 OK; internal
   SHA256SUMS 9/9 OK per archive; provenance commit `4e2824f50f50` +
   engine 1.16.0 + pkg 0.3.0 per target with runner architectures
   recorded (arm64 / aarch64 / x86_64).
7. **Public flip** — release notes applied (the linux-aarch64 B4.4
   imagemagick UNAVAIL platform note verbatim + the two standing
   qualifications + the API compatibility boundary; the
   "not a silent pass" retention required by the authorization) and
   the draft flipped by edit: PUBLIC
   https://github.com/bageera/manifold-frame/releases/tag/v0.3.0,
   published 2026-12-08T05:11:56Z, 4 assets.

Machinery corrections carried by this release line (all
machinery-only): the release notes template now carries the B4.4
UNAVAIL platform note (`63f61b0`); the publish job's asset
verification now retries download+verify four times over ~90 s for the
propagation lag (root cause of the run-`47991477807` publish failure;
applied AFTER the release — the next tagged run carries it).

Standing restrictions unchanged: W9-A2, metadata conversion,
packaging channels, Windows, Intel-mac, engine promotion, audio, video
and new compression mathematics remain out; Manifold production HOLD
intact; W7-B1 engine-side.

**W9-A1 release (v0.3.0): CLOSED.**
