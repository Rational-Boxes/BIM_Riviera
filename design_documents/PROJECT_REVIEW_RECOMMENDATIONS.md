# BIM Riviera — Project Review: Recommendations

<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- Copyright (C) 2026 Riviera contributors -->

**Status:** Draft for owner review — no code changes proposed by this document itself.
**Date:** 2026-12-07
**Base commit:** `60c1e6e` ("Pre-release 0.1.0-pre.21") on `main`
**Branch:** `review/recommendations-2026-12-07`
**Scope:** Whole-repository review — architecture, maintainability, build/CI,
testing, security, repository hygiene, and project risk. Findings are based on
the code, CI configuration, and documentation as they stood at the base commit.

---

## 1. Summary

BIM Riviera is an open-source (GPL-3.0-or-later), pure-Rust BIM authoring
application in which **IFC is the native file format** — there is no proprietary
project container. Its single strongest design decision is the **one command
registry**: every operation is a typed, schema-validated, permission-checked,
undoable command exposed identically to the ribbon UI, Lua scripts, the command
shell, and MCP (AI agent) tools.

The application will succeed or fail on *maintainability economics* rather than
on ideas: ~370,000 lines of Rust, written by one author in roughly eight weeks
(542 commits, 2026-10-12 to 2026-12-02), plus a source-built C++ stack
(IfcOpenShell/OCCT, wxWidgets). Breadth across many domains (architecture,
structure, MEP, energy, vertical transport, interiors, pools, retail, hotels…)
is far ahead of demonstrated production depth in each domain.

**Bottom line:** the architectural spine — command registry, transactions,
permissions, crash-recovery live store — is genuinely well designed and above
the norm for a 0.1.0 pre-release. The recommendations below are mostly about
keeping that spine maintainable as scope grows, and about reducing bus-factor
and contributor friction.

Priority key: **P0** = do before adding scope, **P1** = do in the next release
cycle, **P2** = worthwhile when convenient. Effort: **S** ≤ 1 day, **M** days to
a week, **L** multi-week.

---

## 2. Evidence base (verified at base commit)

| Fact | Value |
|---|---|
| Rust sources (excl. `target/`, `third_party/`) | 774 files, ~370,428 lines |
| Workspace members | 23 (apps + crates + clients) |
| Git history | 542 commits, 2026-10-12 → 2026-12-02; 541 by one author |
| Tracked files / `.git` size | 1,343 files / 266 MB |
| Test files / test markers | 234 test files, ~1,143 `#[test]`/`#[cfg(test)]` occurrences |
| Verified test run | `cargo test -p riviera-core --lib` → **225 passed, 0 failed** (cold-ish compile ~90 s after dependencies) |
| CI | Linux (Fedora 43 container): fmt, clippy `-D warnings`, full `cargo test --workspace`, 300-min timeout; macOS DMG on `main` only; cargo-deny licence job |
| `TODO`/`FIXME` in Rust sources | 0 |

Crate sizes (lines of Rust):

| Crate | Approx. LOC | Role |
|---|---:|---|
| `riviera-core` | 185,432 | Element DB, transactions/undo, command registry, all domain logic (244 modules) |
| `riviera-ui` | 74,867 | wxWidgets shell via wxDragon |
| `riviera-store` | 44,852 | Local IFC project store (IFC ↔ domain model) |
| `riviera-app` | 41,130 | Glue: document output (PDF, COBie, BCF, gbXML…), clash, compute |
| `riviera-render` + `riviera-render-wgpu` | ~6,450 | Render-agnostic scene/plans + wgpu backend |
| `riviera-compute` | 3,790 | Remote/headless computation |
| `riviera-livestore` | 2,363 | Encrypted SQLCipher crash-recovery store |
| `riviera-mcp` | 2,129 | MCP server for AI agents (rmcp) |
| `riviera-ifc` | 1,178 | `cxx` FFI shim to IfcOpenShell |
| `riviera-lua` | 756 | LuaJIT scripting host |
| `clients/*` | ~6,900 | BIMserver, FileEngine, OpenCDE, compute proto, DSTV, precast CAM |
| `riviera-godot`, `riviera-net`, `riviera-rsp` | 5 each | Doc-comment stubs only (see R4) |

---

## 3. What is working well (context for the recommendations)

These strengths should be protected by any refactoring:

1. **Single command registry as the spine.**
   `crates/riviera-core/src/command.rs` defines each command once with a JSON
   Schema, an `Effect` (Read / Edit / FileWrite / Network / Script / Ui /
   Destructive / Settings…), permission derived from effect, arguments
   validated before execution, attribution via `Origin` (explicitly
   credential-free), and `catch_unwind` around handlers. Ribbon, Lua, shell,
   and MCP all execute through the same path, so undo/permission behaviour
   cannot drift between surfaces.
2. **Transactions and undo are structural**, not bolted on: `Document`
   (`crates/riviera-core/src/document.rs`) provides version-stamped change
   detection, undo groups, and tombstones; the store can only be mutated
   inside a transaction opened by the executor.
3. **Sensible security defaults:** MCP stdio defaults to `read_only`;
   Lua runs with only MATH/STRING/TABLE/BIT standard libraries (no `io`,
   `os`, `ffi`, `debug` — `crates/riviera-lua/src/lib.rs`); the live store is
   SQLCipher-encrypted with the key held in the OS keyring.
4. **Testing discipline:** heavy validation-style tests (e.g. "every shipped
   rule pack is valid and cites sources"), 100 integration-test files in
   `riviera-app` alone, samples shipped as reproducible
   `.ifc` + generating `.lua` + walkthrough `.md` triplets.
5. **Licence hygiene:** `deny.toml` restricts dependencies to GPL-3.0-compatible
   licences with justified exceptions; the wire protocol client is MIT so
   other engines can implement it. `packaging/THIRD-PARTY-NOTICES.txt` exists.
6. **Decision documentation:** `design_documents/TECH_STACK.md` records
   choices *and* known risks; the README is candid about which areas are
   still "in development".

---

## 4. Recommendations

### R1 — Break up the god modules (P0, L)

**Problem.** A handful of files dominate compile times, review difficulty, and
merge-conflict risk:

| File | Lines |
|---|---:|
| `crates/riviera-core/src/builtin_arc.rs` | 8,900 |
| `crates/riviera-ui/src/lib.rs` | 5,682 |
| `crates/riviera-store/src/local.rs` | 4,813 |
| `crates/riviera-core/src/builtin.rs` | 4,260 |
| `crates/riviera-core/src/mep_runs.rs` | 3,786 |
| `crates/riviera-core/src/beams.rs` | 3,175 |

`riviera-core` is one flat crate exposing 244 public modules — everything from
pools to photovoltaic arrays — so any domain change recompiles and retests
most of the product. Layering also leaks: `riviera-core` depends on the
`riviera-dstv` and `riviera-precast-cam` *client* crates, inverting the
intended direction (should be `riviera-app`/clients → core, or the DSTV/CAM
writers extracted as pure libraries the core calls through a trait).

**Recommendation.**

- Split `builtin_arc.rs` / `builtin.rs` / `builtin_mep.rs` by domain
  (walls/openings, roofs, stairs, MEP placement…) behind the existing registry.
- Split `riviera-ui/src/lib.rs` the same way (the per-domain `*_ui.rs` files
  are already the pattern to follow).
- Consider extracting self-contained domains (MEP runs, energy/daylight,
  vertical transport) into satellite crates that register commands into
  `riviera-core`'s registry — the registry is already the decoupling seam
  needed for this.
- Remove core's dependency on client crates; invert via traits or move DSTV /
  precast-CAM writers under `crates/`.

**Acceptance:** no source file over ~2,500 lines outside generated tables;
`riviera-core` Cargo.toml has no `clients/` dependencies; `cargo test
--workspace` green throughout (land in small, separate commits).

### R2 — Make countable claims self-verifying (P1, S)

**Problem.** Hand-maintained numbers drift. Example: the README states
"207 commands in 46 domains" — nothing checks this. The live-store crate
header (`crates/riviera-livestore/src/lib.rs`) still says encryption at rest
is "not yet implemented", while `crypto.rs` and the vendored-SQLCipher
`rusqlite` feature exist. Documentation drift has already begun.

**Recommendation.**

- Add a test asserting the registry's command/domain count matches the README
  statement (or generate that line).
- Fix the live-store module doc to match the implemented encryption.
- Add a CI check (or test) that regenerates a sample model's `.ifc` from its
  shipped `.lua` and compares it — proving the committed samples are current.

**Acceptance:** the README count is test-enforced; module docs match code.

### R3 — Stop committing generated sample binaries (P1, M)

**Problem.** `test-data/samples/` is 118 MB of generated `.ifc` files and
`design_documents/` adds 44 MB; `.git` is 266 MB for 1,343 tracked files.
Every new sample permanently grows clone cost. The generators (`.lua`) are
already committed alongside, so the binaries are redundant.

**Recommendation.** Either (a) gitignore the generated `.ifc` samples and
regenerate them in CI / `tools/validate-samples.sh`, or (b) move them to Git
LFS. Option (a) matches the existing regeneration workflow. While there,
consider keeping screenshots out of git history via the website repo.

**Acceptance:** fresh clone < 100 MB, or LFS adopted deliberately with a note
in the README's Building section.

### R4 — Fence or remove the stub crates (P1, S)

**Problem.** `riviera-godot`, `riviera-net`, and `riviera-rsp` are each a
single doc-comment file (5 lines) yet are full workspace members with
published-looking manifests. They read as implemented features (Godot/XR
bridge, OAuth client, Scene Protocol) when they are roadmap items.

**Recommendation.** Mark them clearly experimental roadmap crates — e.g.
single-paragraph "not implemented; see spec §…" module docs (partly done),
remove from `default-members` commentary, or drop them from the workspace
until implementation starts. The spec keeps the design; the code tree should
not imply what does not exist.

**Acceptance:** a reader of the workspace member list can tell implemented
from aspirational without opening each crate.

### R5 — Harden the input surface: fuzzing and panic audit (P0, M)

**Problem.** Riviera parses many untrusted formats — IFC (via IfcOpenShell),
OBJ/STL/PLY/glTF/GLB meshes, BCF archives, COBie spreadsheets, DSTV, DWG/DXF
via libraries. There is no fuzzing in the repo. There are roughly 2,000
`unwrap()`/`expect()` occurrences across core/store/ui (including tests);
command handlers are protected by `catch_unwind`, but geometry code reached
from the UI thread can still panic the application — the worst failure mode
for a modelling tool mid-edit.

**Recommendation.**

- Add `cargo-fuzz` targets for the self-written parsers (mesh importers,
  BCF archive, RXD/JSON ingestion) and run them briefly in CI.
- Audit `unwrap()`/`expect()` on all paths reachable from imported files and
  from UI event handlers: convert to `Error`/`Warning` returns. The existing
  `Warning` mechanism in transactions is the right vehicle.
- Add one headless end-to-end UI smoke test (open sample, run a scripted
  command via the registry, save) — the wx/wgpu surface is currently the
  least automatically testable part of the product.

**Acceptance:** fuzz targets exist and run in CI on a schedule; zero
`unwrap()` in import/UI paths outside tests (enforced by a clippy lint if
practical).

### R6 — Lower the build barrier (P1, M–L)

**Problem.** Reproducing the build requires Rust 1.99 (pinned in
`rust-toolchain.toml`), Fedora system packages, *building IfcOpenShell from
source* (`tools/build-ifcopenshell.sh`), and building wxWidgets via
`wxdragon-sys`. CI allows 300 minutes; macOS builds run only on `main`, not
on PRs; the Windows job is deferred by owner decision (2026-10-12) even
though pre-release Windows packages are published. There is no
`CONTRIBUTING.md`, `SECURITY.md`, or `CODE_OF_CONDUCT` at the root. This is
the single largest obstacle to external contributors — i.e. to reducing the
bus-factor risk in R8.

**Recommendation.**

- Provide a devcontainer (or `tools/dev-env.sh` installer) that provisions
  the toolchain + system deps + cached IfcOpenShell on Fedora/Debian/macOS.
- Document the two-tier build honestly in the README: "core tests need only
  Rust; the full GUI needs the C++ stack" — and make sure the tier-1 claim is
  true in CI (a `cargo test -p riviera-core` job on a bare runner).
- Add Windows to release-branch CI (not necessarily PR CI) so published
  packages come from CI rather than a workstation.
- Add minimal `CONTRIBUTING.md` and `SECURITY.md` (reporting via GitHub
  private advisories).

**Acceptance:** a new contributor can run the core test suite within an hour
of cloning, following only committed documentation.

### R7 — State the plugin/script trust model explicitly (P1, S)

**Problem.** Lua is sandboxed at the language level (no `io`/`os`/`ffi`),
but plugins discovered from `~/.config/riviera/plugins` and `$RIVIERA_PLUGINS`
execute with the interactive user's full-scripting permission. That is a
reasonable design for a desktop CAD tool, but it is currently implicit:
nothing tells a user "installing a plugin grants it full read/write access
to the open model" or tells a security reviewer where the boundary is. The
MCP bridge's session-secret file (path and permissions) deserves the same
explicit treatment.

**Recommendation.** Add a short "Trust model" section to the README or help:
what scripts/plugins/MCP clients can and cannot do at each permission level,
where secrets live (keyring, session file), and that plugin installation is
equivalent to trusting the author.

**Acceptance:** trust boundaries documented in one place; no behaviour change.

### R8 — Manage breadth vs. depth and the bus factor (P0, policy)

**Problem.** 541 of 542 commits are by one author. The README lists structure
(framing, steel connections, reinforcement, precast, analysis), MEP (ducts,
pipes, sprinklers, electrical), and sustainability (energy, daylight,
carbon) as "in development", while interiors/transport/pools/retail/hotels
already have ribbon tabs and help pages. Every additional domain multiplies
the surface that one maintainer must keep correct — including against a
35,000-line specification (`design_documents/Revit_Application_Specification.md`)
that is itself a maintenance liability and a drift risk against the code.

**Recommendation.**

- Declare a small number of "supported" domains (where architecture currently
  is) vs "experimental" ones, in the README and the in-app help; gate
  experimental tabs accordingly.
- Freeze new domains until structure and MEP reach architectural maturity.
- Treat the specification as the *record* of implemented behaviour where
  possible: mark sections implemented / partial / planned in-line, so the
  spec can be audited against `registry.list` output.
- Recruit co-maintainers deliberately (R6 is the enabler): a second reviewer
  for `riviera-core` changes would materially de-risk the project.

**Acceptance:** supported-vs-experimental is visible to users; no new domain
starts without an owner-decision note in `design_documents/`.

### R9 — Repository and release hygiene (P2, S)

**Problem.** Minor accumulated friction: the working tree at review time had
an uncommitted `.gitignore` modification; `target/` (5.7 GB locally) and
`.aider*` droppings suggest local-only tooling conventions are not yet
codified; Windows/macOS release provenance (CI vs workstation) is unclear
from the tree.

**Recommendation.** Keep the tree clean on `main`; codify editor/tool ignores
in `.gitignore` once (as begun); record release provenance (which CI run
built each published package) in the release notes template.

**Acceptance:** `git status` clean on a fresh clone after core tests.

### R10 — Watch the bleeding-edge dependency pins (P2, S)

**Problem.** The workspace pins very new major versions across the board
(`wgpu 30`, `rmcp 3.5`, `reqwest 0.13`, `tokio 1.53`, `wxdragon 0.9.22`,
Rust 1.99/edition 2024). This compounds R6: contributors cannot use a stable
distribution toolchain, and upstream `wxDragon` gaps require a fork-patch
workflow that sits awkwardly with `deny.toml`'s `unknown-git = "deny"` policy
(patches are described in `TECH_STACK.md` §3.4 as URL-added git sources while
pending upstream — reconcile the two documents).

**Recommendation.** Record, per bleeding-edge dependency, *why* the new major
is required and what would let it relax; reconcile the `deny.toml` git-source
policy with the wxDragon patch policy in one paragraph in `TECH_STACK.md`.

**Acceptance:** two documents tell one consistent story; pins have written
justifications.

---

## 5. Suggested sequencing

| Order | Item | Priority | Effort |
|---|---|---|---|
| 1 | R8 — declare supported vs experimental domains (policy, unblocks everything else) | P0 | S |
| 2 | R5 — fuzz importers + panic audit on import/UI paths | P0 | M |
| 3 | R1 — split god modules incrementally, starting with `builtin_arc.rs` | P0 | L |
| 4 | R2 — self-verifying counts and doc fixes | P1 | S |
| 5 | R4 — fence stub crates | P1 | S |
| 6 | R7 — document the trust model | P1 | S |
| 7 | R6 — devcontainer + contributor/security docs, Windows release CI | P1 | M–L |
| 8 | R3 — generated samples out of git (or LFS) | P1 | M |
| 9 | R9 — repo hygiene | P2 | S |
| 10 | R10 — dependency-pin justifications | P2 | S |

R1 is deliberately incremental: the command registry already isolates domain
behaviour, so files can be split one domain at a time with the test suite as
the safety net, without a flag-day refactor.

## 6. Risks if unaddressed

- **Maintainability wall:** at current velocity the god modules and flat
  244-module core become review-proof within a few more releases; every new
  domain is written into the same files.
- **Bus factor:** a single author plus a source-built C++ stack plus a
  35k-line spec is a project that cannot currently be handed over, reviewed,
  or easily contributed to — R6/R8 are the mitigations.
- **Robustness incidents:** an unfuzzed importer fed a corrupt customer IFC
  is the most likely *user-visible* failure; a panic in the UI thread is the
  most likely *data-loss-adjacent* one (mitigated, but not eliminated, by the
  live store).
- **Clone/build friction** compounds all of the above by deterring the second
  contributor who would dilute the bus-factor risk.

## 7. Out of scope for this review

- Functional/BIM-correctness audit of individual modelling features.
- Performance benchmarking of large models (a profiler exists in-tree;
  benchmarks were not found and are worth adding once R5's smoke test exists).
- Legal review of the clean-room process (the `.gitignore` treatment of
  `design_documents/screenshots/` and `research/` was noted as sound practice;
  formal legal advice is outside this document's remit).
- UX evaluation of the ribbon/viewport interaction model.

---

*Prepared 2026-12-07 from repository state at `60c1e6e`. This document makes
no code changes; each recommendation is intended to be accepted, amended, or
rejected by the project owner and then tracked as ordinary work.*

## 8. Refactor progress (2026-12-07, branch `refactor/split-god-modules-2026-12-07`)

R1 (god-module breakup, discipline split) was accepted and begun. Done so far,
each slice verified by `cargo test -p riviera-core --lib` (225 passed) and by
mechanical before/after comparison of the registered command-name sets:

| Commit | Change |
|---|---|
| `b7bc264` | `builtin_arc.rs` (8,900 lines, 640 commands) → 12 per-discipline submodules under `builtin_arc/` (structure ×4, architecture ×3, interiors, transport, site, organisation, documentation); macro definitions kept in the parent |
| `491a392` | `builtin_mep.rs` (2,849 lines, 236 commands) → 6 sub-discipline submodules under `builtin_mep/` |
| `aa826b5` | `builtin.rs` Modify/standards section (133 commands) extracted verbatim to `builtin/modify_commands.rs`; shared helpers stay in the parent |
| `662fa57` | Unused imports trimmed in all new submodules; `riviera-core` builds warning-free and `cargo clippy -p riviera-core` reports no warnings in touched files (18 pre-existing warnings in untouched files remain) |
| `c7b5a5f` | `riviera-dstv` / `riviera-precast-cam` moved `clients/` → `crates/` (pure codec libraries core legitimately depends on) |

Not yet done under R1: splitting `riviera-ui/src/lib.rs` (5,682 lines) and
`riviera-store/src/local.rs` (4,813 lines) — real code rather than shims, needs
bespoke decomposition; splitting large domain-logic files (`mep_runs.rs`,
`beams.rs`, `pools.rs`, …); extracting disciplines into satellite crates.
Note: local `cargo fmt` would reformat 556 files at the base commit (the tree
is not rustfmt-default-clean), so moved code was kept verbatim rather than
mass-reformatted.
