# Neemu — agent instructions

Neemu is NTRanch's media-extraction MCP server for animation and voice. It turns screened source works — doujin page sequences, video, and images with sound — into structured production records the estate's builders consume: face observations, transcribed dialogue, act records, scene understanding, and voice performances packaged as conditioning cues for **torori**, which does the actual synthetic generation.

**Scope boundary, stated in the README and binding:** Neemu extracts, characterizes, understands, and translates. It does NOT animate, model, or synthesize, and it never fetches from the web: it receives local media plus a registry entry, nothing else. Do not grow it past that boundary — generation belongs to torori, and the torori↔neemu transport is file bundles, not server coupling.

## Protocol

- MCP, modern era only (2026-07-28), on the official Rust MCP SDK — `rmcp =3.8.0`, the fleet pin (D-113): one rmcp version across every estate server; bumps are single fleet events.
- Sessions open with `server/discover`; there is no `initialize` handshake. Legacy contact is refused at the stdio front door with the typed `-32022` unsupported-version error.
- Transport: newline-delimited JSON-RPC over stdio.
- Surface: 15 tools (budget: ≤ 25, enforced by test — roadmap R-202). Every tool is contracted with a complete schema and annotations from birth.
- MCP name: `io.github.NTRanch/neemu` (see `server.json`); crate version 0.2.0 at the evidence snapshot. Guide of record: Zuzana.
- **Audio silence by construction:** no audio-output crate is in the dependency set and no player/device path exists in the sources; voice work is measured from file bytes only. Keep it that way — adding an audio-output dependency is an architecture change, not a feature.

## The screen gate — non-negotiable, enforced in server code

Every work exists in the registry with a determination **before** any extraction tool will touch it:

1. Ingest runs as a separate validate-first step (`neemu_validate_ingest`) minting a PreflightRecord.
2. Every extraction tool takes that record's ID as a required input; a missing or failed pre-flight returns the typed refusal `refusal_not_screened`.
3. The determination itself is per-work, evidence-based, **fail-closed**: school-coded, age-stated or age-readable as under 18, loli/shota-coded, or ambiguous on any of these → EXCLUDED, reason recorded, nothing extracted.

Do not weaken, bypass, or "temporarily" disable this gate for any work, test fixture, or convenience. Fixtures that need extraction use works with recorded determinations.

## Layout and documents of record

- `src/` — the server (single crate; `Cargo.toml` at root, `[[bin]] neemu` from `src/main.rs`). `tests/` — the test suite.
- `SPEC.md` — **the normative specification.** `SPEC-v1-prereview-20261027.md` is the prereview snapshot; `REVIEW-20261027.md`, `REPORT-S1.md`, `REPORT-S2.md`, `GATE-REPORT.md`, and `OPST-ADAPTATION.md` are the review/gate record.
- `EFLO.md` — the tool-surface EFLO record (roadmap item G-N4 closure is on the 1.0 path).
- `server.json` and `.well-known/agent-card.json` — registry/discovery metadata; the agent card describes the launch profiles that scope the served catalog per process (core by default; the acts, image, intake, and voice packs composable; full for everything).
- `.ai/roadmap.md` — the v0.2 → v1.0 roadmap (bloch). Baseline Phase 1 and the tool-surface contract checks (R-101–R-202) are verified green as of 2026-10-29.
- Toolchain pinned in `rust-toolchain.toml`; edition 2021.

## Build and test

```sh
cargo build
cargo test
```

Nix route: `nix build` (sandboxed crane build, pinned inputs), `nix flake check` (package build; check phase runs the test suite where `doCheck` is set), `nix develop` (pinned dev shell). Estate pins match the estate-wide nixpkgs/crane revisions; Cargo on the host is the fast dev loop.

Roadmap work runs through bloch: `bloch task start R-xxx --agent <you>`, `bloch task done R-xxx` (runs every `verify:` command; no override), `bloch task fail R-xxx --error "..."`. Lessons land in `.ai/memory/lessons.md` via the inbox/promote flow.

## Working rules

- When README, card, and code disagree, `SPEC.md` is normative for behavior and the code is normative for what is actually enforced — flag the disagreement rather than silently picking one.
- Registry state is the gate's memory: determinations and PreflightRecords are records of record. Never hand-edit them to force an extraction through.
- Outputs are production records for downstream builders (faces, dialogue, acts, scene understanding, torori voice cues) — keep them structured and complete; a half-characterized work is worse than an honestly refused one.
