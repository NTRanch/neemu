# Neemu — Claude Code notes

`AGENTS.md` in this repository root is the primary instruction file. Read it first; it covers neemu's extraction-only scope, the modern-era protocol shape, the screen gate, and the build/test routes. This file adds only Claude-Code-specific notes.

## Claude-specific notes

- This is a single crate at the repo root (`src/main.rs`, `Cargo.toml` at root) — unlike sibling repos such as ardor, cargo commands run at the root here.
- Read `SPEC.md` before changing tool behavior: it is the normative specification, and the README explicitly defers to it. The prereview spec snapshot and the S1/S2 reports are history, not current contract.
- The screen gate is code, not documentation: if you touch ingest or any extraction tool, verify the `refusal_not_screened` path still fires for a missing/failed PreflightRecord, and never add a test-only bypass that ships in the server.
- Respect the audio-silence construction: no audio-output crates, no playback paths. If a task seems to need one, stop and surface it — that is an architecture decision for the Owner, not an implementation detail.
- There is no `skills/` directory in this repo; conventions live in `AGENTS.md`, `SPEC.md`, and `EFLO.md`.
- Check `.ai/roadmap.md` before starting roadmap work and use its bloch flow; the 1.0 path (gate report on file, EFLO closure, version bump, publish) is Owner-sequenced — don't jump ahead to the publish step.
