# Capability doc — neemu

- **Server:** neemu 0.1.1 (`io.github.NTRanch/neemu`)
- **Implementation:** rmcp
- **Protocol era:** 2026-07-28
- **Transport:** stdio
- **Surface of record:**
  - The installed server at `/opt/neemu/bin/neemu` (specs generated from source commit `f1ee952`)
  - This repo's source at `origin/main` tip `5675591` — `git diff f1ee952..origin/main -- src/` is empty, so that tree reproduces the installed surface exactly (see §6 for the local-`main` divergence)
- **Probe basis:** LIVE — `server/discover`, `tools/list`, `prompts/list`, `resources/list`, and `resources/templates/list` against the installed server on 2026-12-11, in both the default `core` profile and `--profile full`
  - The card invocation (`/opt/neemu/bin/neemu`, no args) serves the `core` profile only: 2 tools
  - The full catalog (§3) is the `--profile full` surface: 15 tools
- **Evidence rule:** every claim below traces to that live probe or to source in this tree — file named where it matters.
- **Scope:** this doc is descriptive and prescriptive only; it changes no code.

---

## Format spec — the fixed section set for every fleet capability doc

- Every fleet MCP server carries one capability doc in its repo's docs, following this exact section set, in this order:
  - **0. Header**
    - Server name, version, registry name, implementation, protocol era, transport
    - The surface of record (installed binary / card / specs) and the date of the probe the doc rests on
    - Example:
    ```markdown
    # Capability doc — neemu

    - **Server:** neemu 0.1.1 (`io.github.NTRanch/neemu`)
    - **Implementation:** rmcp
    - **Protocol era:** 2026-07-28
    - **Transport:** stdio
    - **Surface of record:** the installed server at `/opt/neemu/bin/neemu` (probe date 2026-12-11)
    ```
  - **1. Instructions**
    - The server's `instructions` string, drafted to the surveyed pattern (see the fleet instructions survey)
    - First line ≤ 250 chars carrying the key rule (some clients show only the first 250 chars of a deferred server's first line)
    - Call rules paired with skip rules
    - Failure behaviour stated
    - Total ≤ 2,048 chars (the known client truncation ceiling)
    - The doc prints the string verbatim and its two counts
    - Example (excerpt — the string as entered, first and last lines shown):
    ```json
    "instructions": "Call neemu only for screened-work extraction: register, validate, and screen a work before any extraction, and read every gate refusal as final — a non-cleared work yields no faces, dialogue, acts, or voice records.\n…\nWork ids and record ids come only from neemu_register_work and neemu_list_records responses, exactly as returned. If an id does not resolve, list again; never invent or approximate an id."
    ```
  - **2. Capability declarations**
    - Field by field, alphabetical (completions, experimental, extensions, logging, prompts, resources, tools)
    - Current declaration (from a live discover/probe or the code)
    - Recommended declaration
    - The behaviour that backs it — or why it stays undeclared
    - No recommended declaration without the behaviour that backs it
    - Example (one field, entered as neemu enters it):
    ```json
    "resources": {}
    ```
    - Example (the field's doc entry):
    ```markdown
    - **Current:** declared `{}`
    - **Recommended:** keep `{}`
    - **Why:** `list_resources` returns exactly one resource and `read_resource` renders it from live registry state; no `subscribe` (no update notifications exist) and no `listChanged` (the list is static per build).
    ```
  - **3. Per-tool annotations**
    - A table over *every* tool from a live `tools/list`
    - The four hints (readOnly, destructive, idempotent, openWorld)
    - Current value (or "unset → spec default") and recommended value
    - Each justified by what the tool does in code
    - The meaning of each hint, with its spec citation
    - Example (one tool's row, and the profile it comes from):
    ```markdown
    | neemu_list_records | T | F | T | F | Bounded paginated record listing by kind, server-computed counts. |
    ```
    ```json
    "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
    ```
  - **4. Completions candidates**
    - Which prompt arguments / resource-template variables should complete, and from which server-held set
    - If no surface exists where completions apply, the doc says so plainly, with the evidence
    - Example (the exchange a candidate would serve):
    ```json
    → { "method": "completion/complete",
        "params": {
          "ref": { "type": "ref/prompt", "name": "recall" },
          "argument": { "name": "note", "value": "dec" } } }

    ← { "result": { "completion": {
          "values": ["decisions.md", "december-walk.md"],
          "total": 2, "hasMore": false } } }
    ```
    - Example (the no-surface verdict, as neemu's doc states it):
    ```markdown
    - **Verdict: none.** Live probes return `-32601` for `prompts/list` and `resources/templates/list`, and the single resource is a fixed URI with no template variables — there is no argument surface a `completion/complete` handler could serve.
    ```
  - **5. Structured-output candidates**
    - Which tools should declare `outputSchema` and return `structuredContent` (schema shape sketched for the top candidates)
    - Which stay text, and why
    - Example (one candidate's declaration — neemu already declares this one; the gap is the missing `structuredContent`, see §5):
    ```json
    "outputSchema": { "type": "object", "properties": { "bundle_id": { "type": "string" }, "path": { "type": "string" }, "record_count": { "type": "integer" }, "tier": { "type": "string" } } }
    ```
  - **6. Gaps summary**
    - The delta between current and recommended, ordered by value
    - The implementation backlog this doc creates
    - Example (one gap entry):
    ```markdown
    - **1. No `instructions`.**
      - The highest-leverage gap: every client session currently meets neemu as a bare tool list — and, on a bare launch, as only the 2 core tools.
      - Fix: set the §1 string in `get_info`. One string, no surface change.
    ```

---

## 1. Instructions

- **Current state: WIRED (feature wave 2026-12-11, branch `pax/neemu-mcp-features-20261211`).** `get_info` (`src/server.rs`) now sets the string below verbatim as `INSTRUCTIONS`; live-probed in both profiles (1,808 chars, first line 215). The original finding was:
  - A live `server/discover` against the installed server returns `supportedVersions`, `capabilities`, and `serverInfo` — no `instructions`, in either profile.
  - In source, `get_info` (`src/server.rs`, `impl ServerHandler for NeemuServer`) builds the result with server info and capabilities only; no instructions are set anywhere in the tree.
- **Counts:** 1,808 chars total; first line 215 chars.
- **Cite:** [MCP schema — `instructions` on the discover/initialize result](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter:**

```json
"instructions": "Call neemu only for screened-work extraction: register, validate, and screen a work before any extraction, and read every gate refusal as final — a non-cleared work yields no faces, dialogue, acts, or voice records.\nNeemu is NTRanch's media-extraction server: screened works in, FaceObservation, DialogueLine, ActRecord, SceneUnderstanding, and voice records out, held in a file-backed registry under tier and screening gates.\nA bare launch serves only the core profile (neemu_list_records, neemu_export). The other tools exist only under their launch packs — intake, image, acts, voice — or --profile full. If a tool is absent from tools/list it is unknown to this process: relaunch with the pack; do not retry the call.\nOrder matters: neemu_register_work first (Tier T requires rights evidence in the call), then neemu_validate_ingest to mint the preflight the extraction tools require, then neemu_screen_work. Screening is fail-closed: a blocklist hit, any risk flag, or no positive adult evidence excludes the work, with the reason recorded.\nExport is tier-checked: training bundles refuse Tier A material (tier_refusal names the blocker); analysis bundles accept either tier. Voice derivation requires a CLONABLE clonability verdict, and a complete ConsentArtifact is a hard gate on the rights axis.\nIf the task is not about a registered work or its records, do not call neemu at all.\nGate refusals arrive as isError results carrying a typed error.kind: read the refusal by name and stop — it is the gate working, not an error to route around. Malformed arguments are protocol errors (-32602), a different category.\nWork ids and record ids come only from neemu_register_work and neemu_list_records responses, exactly as returned. If an id does not resolve, list again; never invent or approximate an id."
```

- **Drafting notes** — corrections against the commissioning brief, each forced by the live surface:
  - The brief's `neemu_context` tool does not exist. No such name appears in the live `tools/list` (core or full) or in source `TOOL_NAMES` (`src/tools.rs`); the surface is the 15-tool extraction catalog in §3.
  - The brief described neemu as "the scene/canon MCP for the neemu title". The installed server's own description (card and `server.json`) is a media-extraction server — screened works to faces, dialogue, acts, and torori voice cues — and the string above describes the installed server.
  - The profile rule is in the string because it is the surface's biggest trap: a bare launch silently serves 2 of the 15 tools, and an out-of-profile call is answered exactly like an unknown tool (`src/server.rs`, `call_tool`).

## 2. Capability declarations

- **Source:** the live `server/discover` result (installed server, 2026-12-11; identical in both profiles).
- **Current declarations, as returned:**

```json
"capabilities": {
  "extensions": { "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] } },
  "resources": {},
  "tools": { "listChanged": false }
}
```

- **Net:**
  - The declared set is already honest.
  - The only capability-class gap is not in this object at all — it is the missing `instructions` (§1), which the era carries on the discover result, not inside `capabilities`.

### completions

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - No surface exists for completions to attach to: live `prompts/list` and `resources/templates/list` both answer `-32601` (see §4).
  - Declaring it would promise a handler with nothing to complete.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (only if a surface existed — neemu enters nothing):

```json
"completions": {}
```

### experimental

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server offers no experimental, non-standard capability.
  - Everything it does is in the era's core surface or the one declared extension.
- **Cite:** [MCP schema — `experimental` capability map](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter** (neemu enters nothing):

```json
"experimental": {}
```

### extensions

- **Current:** `io.modelcontextprotocol/ui` with `mimeTypes: ["text/html;profile=mcp-app"]`
- **Recommended:** keep, unchanged
- **Why:**
  - Backed in code: `src/app.rs` serves the determination board as the `ui://neemu/determination-board` resource.
  - `neemu_list_records`' tool definition carries the `_meta.ui.resourceUri` link.
  - Verified live: the resource is in `resources/list` and the link is on the tool, in both profiles.
- **Cite:** [MCP — Extensions overview](https://modelcontextprotocol.io/extensions/overview)
- **What you enter:**

```json
"extensions": { "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] } }
```

### logging

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server emits no `notifications/message`; its startup failures go to stderr (`src/main.rs`).
  - Logging is also deprecated in the 2026-07-28 era.
  - Nothing to declare.
- **Cite:** [MCP — Logging](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/logging)
- **What you enter** (neemu enters nothing):

```json
"logging": {}
```

### prompts

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server defines no prompts (live `prompts/list` → `-32601 method not found`).
  - Its guidance to callers belongs in `instructions` (§1), not in prompt templates it does not have.
  - The `-32601` answer itself, rather than an empty list, is a minor gap — see §6 item 3.
- **Cite:** [MCP — Prompts](https://modelcontextprotocol.io/specification/2026-07-28/server/prompts)
- **What you enter** (neemu enters nothing):

```json
"prompts": { "listChanged": false }
```

### resources

- **Current:** declared `{}`
- **Recommended:** keep `{}`
- **Why:**
  - Backed: `list_resources` returns exactly one resource (the Apps board) and `read_resource` renders it from a fresh registry snapshot at read time (`src/server.rs`); any other URI is an `invalid_params` refusal.
  - No `subscribe` — no resource-update notifications exist.
  - No `listChanged` — the list is one static entry per build; both flags correctly absent.
- **Cite:** [MCP — Resources](https://modelcontextprotocol.io/specification/2026-07-28/server/resources)
- **What you enter:**

```json
"resources": {}
```

### tools

- **Current:** declared `{ "listChanged": false }`
- **Recommended:** keep, unchanged
- **Why:**
  - Backed: tools are served from compiled-in definitions (`tools::tool_definitions()` in `src/tools.rs`), filtered by the launch profile (`src/profile.rs`, `src/server.rs`).
  - `listChanged: false` is explicit and accurate — the catalog cannot change within a process; a different profile is a different launch.
- **Cite:** [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter:**

```json
"tools": { "listChanged": false }
```

## 3. Per-tool annotations

- **Source:** live `tools/list` against the installed server under `--profile full` — **15 tools**, and every one carries all four hints explicitly.
  - The default `core` launch serves only the last two rows' spine — `neemu_list_records` and `neemu_export` (`src/profile.rs`, `CORE_TOOLS`); the packs are acts (enrich / extract_acts / understand_scene), image (segment_scene / extract_faces / extract_dialogue), intake (register_work / validate_ingest / screen_work), and voice (analyze_voice / assess_voice_clonability / derive_voice / emit_torori_cue).
- **In source:** one blanket helper in `src/tools.rs`:
  - `annotations(read_only)` = readOnly per argument / destructive F / idempotent T / openWorld F — only the readOnly flag varies per tool.
- **Defaults:** "spec default" never applies, because nothing is unset.
- **Cite:** [MCP — Tools (annotations)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter — the read profile:**

```json
"annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
```

- **What you enter — the write profile:**

```json
"annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
```

- **What each hint means** (spec wording, [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)):
  - **`readOnlyHint`** — if true, the tool does not modify its environment.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`destructiveHint`** — if true, the tool may perform destructive updates to its environment; if false, the tool performs only additive updates.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`idempotentHint`** — if true, calling the tool repeatedly with the same arguments will have no additional effect on its environment.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`openWorldHint`** — if true, the tool may interact with an "open world" of external entities; if false, the tool's domain of interaction is closed.
    - The schema's own example: the world of a web search tool is open, whereas that of a memory tool is not.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **Standing caveat (the schema's own note):** all annotation properties are *hints* — they are not guaranteed to faithfully describe tool behaviour, and clients should never make tool-use decisions based on annotations received from untrusted servers.
    - Cite: [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

### Reads

- **Verdict:** the current profile is correct for both; no change recommended.
- **Why:** each is a pure read over server-held registry state with no side effects — so readOnly T, destructive F, idempotent T, openWorld F is exact.

| Tool | readOnly | destructive | idempotent | openWorld | Justification (from the tool definitions) |
|---|---|---|---|---|---|
| neemu_segment_scene | T | F | T | F | Deterministic page segmentation into scenes plus file-metric metadata; description states "Read-only; stable scene ids." Paginated, mints nothing. |
| neemu_list_records | T | F | T | F | Bounded paginated record listing by kind, server-computed counts; gate records stay listable on excluded works (the refusal trail). Also the Apps board's backing tool (the `_meta.ui` link is not an annotation concern). |

### Writes

- **Verdict:** the blanket write profile (F / F / T / F) is correct for all thirteen; no change recommended.
- **Why idempotent T is load-bearing and backed, not decorative:**
  - The registry store is content-addressed: `src/lib.rs` rests a record only if an identical record does not already rest there, so re-minting the same record is a no-op.
  - `neemu_register_work`'s own description states the special case: "idempotent by content hash".
- **Why destructive F is correct:** every write is additive — a new record, a new identity, or a new bundle file. No tool deletes or overwrites an existing record; `neemu_export`'s description states "file emitted; no registry change" beyond the bundle itself.

| Tool | readOnly | destructive | idempotent | openWorld | Justification |
|---|---|---|---|---|---|
| neemu_register_work | F | F | T | F | Registers a page-sequence work, hashing all media; idempotent by content hash per its description. Tier T requires rights evidence in the call. Keep current. |
| neemu_validate_ingest | F | F | T | F | Validate-first pre-flight (access / hash / format / bounds re-check plus blocklist floor); mints the PreflightRecord extraction requires. Additive record mint. Keep current. |
| neemu_screen_work | F | F | T | F | Records the screen determination, fail-closed (blocklist hit, any risk flag, or no positive adult evidence excludes, reason recorded). Same evidence re-screens to the same content-addressed record. Keep current. |
| neemu_enrich | F | F | T | F | Records caller-supplied candidate source data as an advisory EnrichmentBundle; never a determination, never clears or overrides a screen. Keep current. |
| neemu_extract_faces | F | F | T | F | Mints FaceObservation records for a page range from caller / model measurements, with channel, basis, and lineage validation. Keep current. |
| neemu_extract_dialogue | F | F | T | F | Mints DialogueLine records for a page range from caller-transcribed lines (`[unclear]` = illegible, never guessed). Keep current. |
| neemu_extract_acts | F | F | T | F | Mints ActRecord(s) for one deterministic scene; unknown ACT codes enter as candidates, unmapped codes labelled, none dropped. Keep current. |
| neemu_analyze_voice | F | F | T | F | Mints voice-performance records from a cleared work's audio/video: server-measured WAV envelope features plus caller transcript / features. Keep current. |
| neemu_assess_voice_clonability | F | F | T | F | Mints the two-axis clonability verdict record over one speaker's VoicePerformanceRecords; a complete ConsentArtifact is a hard gate on the rights axis. Keep current. |
| neemu_derive_voice | F | F | T | F | Derives a NEW estate VoiceIdentity from a CLONABLE assessment; an adaptation plan is mandatory (an identity plan refuses). Additive — the source identity is never modified. Keep current. |
| neemu_emit_torori_cue | F | F | T | F | Emits a torori cue bundle (bundle.ron, frozen format) from dialogue lines and mints its record; ranges refused, never clamped. Keep current. |
| neemu_understand_scene | F | F | T | F | Mints a SceneUnderstanding over one deterministic scene — beats, machinery, dynamics — with every claim's evidence refs required to resolve to this work's records. Keep current. |
| neemu_export | F | F | T | F | Tier-checked bundle export of a cleared work's records (file emitted; no registry change). Its readOnly F is the D-147 honesty fix, pinned by a source test (`export_is_served_as_a_write`, `src/server.rs`): S1/S2 falsely served it as read-only. Keep current. |

- **openWorld F is correct for all 15:** neemu interacts only with its own registry, the media files of registered works, and its bundle output — never with an external or open set of entities.
- **Structural note:** because annotations come from the one blanket helper, a future tool that *does* delete or overwrite cannot be expressed without a second profile or a per-tool override — the same structural limit the `neemu_export` readOnly fix had to work around by passing the other boolean. Worth a per-tool override mechanism when the first such tool arrives; not a defect today.

## 4. Completions candidates

- **Verdict: none — plainly, with the evidence.**
- **Why:**
  - Completions attach to prompt arguments and resource-template variables.
  - Live probes of the installed server return `-32601 method not found` for both `prompts/list` and `resources/templates/list`.
  - The single resource is a fixed URI (`ui://neemu/determination-board`) with no template variables.
  - There is no argument surface a `completion/complete` handler could serve, so the `completions` capability stays undeclared (§2).
- **The near-miss worth recording:**
  - `neemu_list_records`' `work_id` and `kind` arguments are chosen from server-held sets (registered works; the 14 record kinds), which *looks* like a completions candidate.
  - But completions do not apply to tool arguments — only to prompt arguments and resource-template variables — and `kind` is already a closed `enum` in the tool's input schema, so clients need no completion round-trip for it.
  - If neemu ever grows prompts, a prompt argument naming a work becomes the first real candidate, completing from the registry.
  - Until then: nothing to build.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (the exchange shape, for when a surface exists — neemu serves none today):

```json
→ { "method": "completion/complete",
    "params": {
      "ref": { "type": "ref/prompt", "name": "recall" },
      "argument": { "name": "note", "value": "dec" } } }

← { "result": { "completion": {
      "values": ["decisions.md", "december-walk.md"],
      "total": 2, "hasMore": false } } }
```

## 5. Structured-output candidates

- **The finding inverts the usual gap:**
  - Every one of the 15 tools already declares an `outputSchema` in the live `tools/list`.
  - None returns `structuredContent`.
- **In source:** `call_tool` (`src/server.rs`) converts every handler result through `text_result` — a single text content block holding the pretty JSON — and a search of `src/` and `tests/` finds no `structured_content` / `structuredContent` anywhere.
  - The schemas themselves are the baseline's own definitions, carried byte-for-byte from `src/tools.rs` onto the wire (pinned by the `catalog_schemas_and_annotations_are_the_baselines_own` test in `src/server.rs`).
  - Failures stay `isError` results carrying the typed gate refusal (`error.kind` JSON, SPEC §5) as text, with no structured content — by design, and correctly so.
- **Recommendation:** return `structuredContent` alongside the text — the declaration already exists on all 15 tools; the emission is what lets clients validate and consume the payload as data instead of re-parsing the text block.
- **Status: WIRED (feature wave 2026-12-11).** `call_tool`'s success path in `src/server.rs` now goes through `structured_result`, which sets `structured_content` to the same value whose serialization is the text block; error (gate-refusal) results stay text-only, as designed below. Live-probed: `structuredContent` present and equal to the parsed text block on register / validate / screen / list_records successes, in both profiles.
- **Schema verification (same act):** every declared `outputSchema` was checked against its handler's actual return. All 15 schemas are type-only (no `required`, no `additionalProperties`), and every property a handler returns matches its declared type — no schema/handler mismatch required a cure. One looseness named, not cured: `neemu_enrich`'s schema is a union in disguise — the single form returns the full enrichment record (carrying `record_id`) and the batch form returns `{results, partial, resume_cursor, …}` without one; both validate only because the schema requires nothing. Tightening it (e.g. `anyOf`) is a schema-design call for a later act.
- **Cite:** [MCP — Tools (`outputSchema` / `structuredContent`)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

- **Candidate 1 — neemu_list_records** (the spine every caller and the board use first)
  - The declared schema, verbatim from the live `tools/list`:
  - **What you enter** (already entered — the fix is emission, not this declaration):

```json
"outputSchema": { "type": "object", "properties": { "partial": { "type": "boolean" }, "records": { "type": "array" }, "total": { "type": "integer" } } }
```

- **Candidate 2 — neemu_screen_work** (the determination is the gate's receipt)
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "determination": { "type": "string", "enum": ["cleared", "excluded"] }, "reasons": { "type": "array" }, "record_id": { "type": "string" } } }
```

- **Candidate 3 — neemu_export** (the bundle path and tier are the caller's handle)
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "bundle_id": { "type": "string" }, "path": { "type": "string" }, "record_count": { "type": "integer" }, "tier": { "type": "string" } } }
```

- **Candidate 4 — neemu_register_work** (the work_id keys every later call)
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "content_hash": { "type": "string" }, "file_count": { "type": "integer" }, "tier": { "type": "string" }, "work_id": { "type": "string" } } }
```

- **Candidate 5 — neemu_emit_torori_cue** (the bundle is consumed downstream by torori)
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "bundle_dir": { "type": "string" }, "bundle_id": { "type": "string" }, "content_hash": { "type": "string" }, "record_id": { "type": "string" } } }
```

- **The remaining ten tools:**
  - Follow the same pattern at lower urgency — each already declares its schema; emit `structuredContent` from the same single wrapper once, and all 15 are served.
  - That is the shape of the fix: one site in `src/server.rs` (`text_result` / the `call_tool` success path), not fifteen.
- **What stays text: error results, deliberately.**
  - A gate refusal is a typed JSON object with a named `error.kind` (`tier_refusal` and its kin), already machine-shaped inside the text block.
  - Forcing refusals under the success `outputSchema` would be wrong — the schema describes success payloads.
  - The `isError` flag already carries the machine-readable part.

## 6. Gaps summary — the backlog this doc creates, ordered by value

- **1. No `instructions`. — CLOSED (feature wave 2026-12-11): wired in `get_info`, live-probed in both profiles.**
  - The highest-leverage gap: every client session currently meets neemu as a bare tool list — and, on a bare launch, as only the 2 core tools, with nothing telling the caller that 13 more tools exist behind launch packs or that screening gates every extraction.
  - The non-obvious rules (profile scoping, the register → validate → screen order, fail-closed screening, tier-checked export, refusal semantics, id handling) are exactly what the field exists to carry.
  - Fix: set the §1 string in `get_info`. One string, no surface change.
- **2. `outputSchema` declared on 15 of 15 tools while `structuredContent` is returned by none. — CLOSED (feature wave 2026-12-11): `structuredContent` emitted at the single wrapper site; schemas verified against handler returns (see §5).**
  - The mirror image of the common fleet gap: the declaration discipline exists; the emission doesn't.
  - Fix: set `structured_content` on the success path in `src/server.rs`. One site serves all 15 (§5).
- **3. `prompts/list` and `resources/templates/list` answer `-32601` instead of empty lists. — CLOSED (feature wave 2026-12-11): the era guard (`src/guard.rs`) now forwards both methods and the handler (`src/server.rs`) answers empty lists; the capabilities stay honestly undeclared. Live-probed in both profiles: `prompts: []`, `resourceTemplates: []`.**
  - The capabilities are honestly undeclared, so this is not a declaration lie — but a client that lists before it reads meets a method error where the era's other no-surface servers answer `[]`.
  - Fix: implement the two list handlers returning empty lists in the rmcp handler.
- **4. Divergence: the installed surface is not reproducible from the local `main` checkout.**
  - The installed binary's specs stamp source commit `f1ee952` (the Apps lineage). `git diff f1ee952..origin/main -- src/` is empty — `origin/main` tip `5675591` (whose lineage includes `179214b`, the tip an /opt refresh was still owed against at last record) reproduces the installed surface exactly, and this doc's branch is based on it.
  - Local `main` (`8b3ce7b`) has no `src/app.rs` at all, and reduced `server.rs` / `guard.rs` / `lib.rs`: a rebuild from local `main` silently drops the extensions declaration, the determination-board resource, and `neemu_list_records`' `_meta.ui` link, while the card and specs would keep advertising them.
  - Fix (an Owner act, not this doc): fast-forward local `main` to `origin/main`; the /opt member itself needs no refresh for the surface described here.
- **Everything else probed needs no work:**
  - The capability declarations, including the explicit `tools.listChanged: false`
  - The extensions declaration, backed live in both profiles
  - All 15 tools' annotations, including the content-addressed backing for the blanket idempotent T
  - All 15 tools' `outputSchema` declarations
  - The absence of completions and prompts
