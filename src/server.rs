//! The rmcp server: tool surface and handler dispatch.
//!
//! Domain logic does not move in the WS2 migration — the eleven
//! tool handlers are the hand-rolled server's, reached through the
//! same `tools::call_tool` dispatch the baseline's front end ran,
//! with the baseline's own error split preserved across the seam:
//! gate refusals are in-band tool results (`isError` + the typed
//! `error.kind` JSON, SPEC §5), while malformed-argument failures
//! stay protocol errors (`-32602` with the baseline's message —
//! including the "unknown tool" cases, which the baseline also
//! answered as protocol errors). Only the framing changes sides of
//! the seam: rmcp owns the envelope, the era guard (see `guard.rs`)
//! owns the stdio front door, and this type owns the surface.
//!
//! Two era translations live here, both forced by the modern
//! protocol's statelessness and both invisible on the wire:
//!
//! - **No handshake state.** The baseline's `initialize` echo and
//!   its lifecycle-free dispatch both reduce to per-request
//!   handling; nothing in the domain ever read handshake state, so
//!   nothing is re-keyed.
//! - **Dispatch serialization.** The baseline's front end was a
//!   sequential loop — one call at a time, the file-backed registry
//!   store behind it. rmcp dispatches concurrently, so dispatch
//!   here takes a mutex for the whole call, preserving the
//!   baseline's ordering over the shared store.
//!
//! Modern-only posture lives in two places: the era guard refuses
//! `initialize` before the SDK sees it, and
//! [`ServerHandler::supported_protocol_versions`] pins this handler
//! to 2026-07-28, so `server/discover` advertises exactly one
//! version and the SDK validates every request's `_meta` against it.

use std::borrow::Cow;
use std::sync::Arc;

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ExtensionCapabilities,
    Implementation, InitializeResult, ListPromptsResult, ListResourceTemplatesResult,
    ListResourcesResult, ListToolsResult, PaginatedRequestParams, ProtocolVersion,
    ReadResourceRequestParams, ReadResourceResult, ResourceContents, ServerCapabilities, Tool,
    ToolAnnotations,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler};
use serde_json::Value;
use tokio::sync::Mutex;

use crate::app;
use crate::profile::ToolProfile;
use crate::tools;
use crate::{CallError, Neemu};

/// The tool catalog: names, descriptions, input/output schemas, and
/// annotations are the baseline's own definitions, byte-for-byte —
/// rmcp accepts raw schemas, so no schemars translation stands
/// between the baseline and the wire. (This is also what keeps the
/// served `tools/list` payload inside the D-147 EFLO waiver: the
/// payload is the baseline's, plus the one annotation delta the
/// waiver job was commissioned to land — `neemu_export`'s
/// readOnlyHint, see `tools.rs`.)
/// The unfiltered catalog, kept for the wire-shape tests below
/// that pin the served surface to the baseline's definitions.
#[cfg(test)]
fn tool_definitions() -> Vec<Tool> {
    tool_definitions_for(&ToolProfile::Full)
}

/// The catalog a launch with `profile` serves: the baseline's
/// definitions, filtered by the profile (D-934). The full profile
/// applies no filter, so its catalog is the baseline's by
/// construction; any other profile drops every tool the profile
/// does not serve, in catalog order.
fn tool_definitions_for(profile: &ToolProfile) -> Vec<Tool> {
    let definitions = tools::tool_definitions();
    let entries = definitions.as_array().expect("definitions are an array");
    entries
        .iter()
        .filter(|entry| profile.serves_tool(entry["name"].as_str().expect("tool name")))
        .map(|entry| {
            let name = entry["name"].as_str().expect("tool name").to_string();
            let description = entry["description"]
                .as_str()
                .expect("tool description")
                .to_string();
            let schema = entry["inputSchema"]
                .as_object()
                .expect("input schema is an object")
                .clone();
            let mut tool = Tool::new(name.clone(), description, schema);
            // The Apps link (SEP-1865): the determination board
            // renders this tool's data, so its definition carries
            // the board's URI. No other tool links anywhere, and
            // no tool's results change — the link rides the
            // definition only.
            if name == "neemu_list_records" {
                tool.meta = Some(app::tool_ui_meta());
            }
            tool.output_schema = Some(Arc::new(
                entry["outputSchema"]
                    .as_object()
                    .expect("output schema is an object")
                    .clone(),
            ));
            let annotations = &entry["annotations"];
            let hint = |key: &str| annotations[key].as_bool();
            tool.annotations = Some(ToolAnnotations::from_raw(
                None,
                hint("readOnlyHint"),
                hint("destructiveHint"),
                hint("idempotentHint"),
                hint("openWorldHint"),
            ));
            tool
        })
        .collect()
}

/// The server instructions (capability doc §1, verbatim):
/// 1,808 chars total, first line 215 chars.
const INSTRUCTIONS: &str = concat!(
    "Call neemu only for screened-work extraction: register, validate, and screen a work before any extraction, and read every gate refusal as final — a non-cleared work yields no faces, dialogue, acts, or voice records.\n",
    "Neemu is NTRanch's media-extraction server: screened works in, FaceObservation, DialogueLine, ActRecord, SceneUnderstanding, and voice records out, held in a file-backed registry under tier and screening gates.\n",
    "A bare launch serves only the core profile (neemu_list_records, neemu_export). The other tools exist only under their launch packs — intake, image, acts, voice — or --profile full. If a tool is absent from tools/list it is unknown to this process: relaunch with the pack; do not retry the call.\n",
    "Order matters: neemu_register_work first (Tier T requires rights evidence in the call), then neemu_validate_ingest to mint the preflight the extraction tools require, then neemu_screen_work. Screening is fail-closed: a blocklist hit, any risk flag, or no positive adult evidence excludes the work, with the reason recorded.\n",
    "Export is tier-checked: training bundles refuse Tier A material (tier_refusal names the blocker); analysis bundles accept either tier. Voice derivation requires a CLONABLE clonability verdict, and a complete ConsentArtifact is a hard gate on the rights axis.\n",
    "If the task is not about a registered work or its records, do not call neemu at all.\n",
    "Gate refusals arrive as isError results carrying a typed error.kind: read the refusal by name and stop — it is the gate working, not an error to route around. Malformed arguments are protocol errors (-32602), a different category.\n",
    "Work ids and record ids come only from neemu_register_work and neemu_list_records responses, exactly as returned. If an id does not resolve, list again; never invent or approximate an id.",
);

fn text_result(text: String, is_error: bool) -> CallToolResult {
    let content = vec![ContentBlock::text(text)];
    if is_error {
        CallToolResult::error(content)
    } else {
        CallToolResult::success(content)
    }
}

/// Success path: the same payload as the text block, also returned
/// as `structuredContent` so the `outputSchema` every tool declares
/// (capability doc §5) is true on the wire. Error results stay
/// text-only by design — the success schema does not describe a
/// gate refusal.
fn structured_result(value: Value) -> CallToolResult {
    let text = serde_json::to_string(&value).unwrap_or_default();
    let mut result = CallToolResult::success(vec![ContentBlock::text(text)]);
    result.structured_content = Some(value);
    result
}

/// The server handler. Owns the registry handle the baseline's
/// front end owned (opened in `main` before the serve starts, with
/// the baseline's fail-fast exit on an unopenable registry). A
/// clonable handle over shared state, so the serve can own one
/// clone while `main` keeps another.
#[derive(Clone)]
pub struct NeemuServer {
    neemu: Arc<Neemu>,
    profile: ToolProfile,
    dispatch: Arc<Mutex<()>>,
}

impl NeemuServer {
    pub fn new(neemu: Neemu, profile: ToolProfile) -> Self {
        NeemuServer {
            neemu: Arc::new(neemu),
            profile,
            dispatch: Arc::new(Mutex::new(())),
        }
    }
}

impl ServerHandler for NeemuServer {
    fn get_info(&self) -> InitializeResult {
        // Both model types are non-exhaustive: start from the
        // default and set exactly the fields this server reports.
        let mut server_info = Implementation::default();
        server_info.name = "neemu".to_string();
        server_info.version = env!("CARGO_PKG_VERSION").to_string();
        // The baseline declared `tools.listChanged: false` (the
        // catalog is fixed for the process's life); keep the
        // declaration truthful on the modern envelope.
        let mut capabilities = ServerCapabilities::builder()
            .enable_tools()
            .enable_resources()
            .build();
        if let Some(tools) = capabilities.tools.as_mut() {
            tools.list_changed = Some(false);
        }
        // Advertise the Apps extension (SEP-1865): this server
        // serves exactly one ui:// surface, the determination
        // board (see `app`).
        let mut extensions = ExtensionCapabilities::new();
        extensions.insert(app::UI_EXTENSION_ID.to_string(), app::extension_settings());
        capabilities.extensions = Some(extensions);
        let mut info = InitializeResult::default();
        info.protocol_version = ProtocolVersion::V_2026_07_28;
        info.capabilities = capabilities;
        info.server_info = server_info;
        info.instructions = Some(INSTRUCTIONS.to_string());
        info
    }

    fn supported_protocol_versions(&self) -> Cow<'static, [ProtocolVersion]> {
        Cow::Borrowed(&[ProtocolVersion::V_2026_07_28])
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult {
            tools: tool_definitions_for(&self.profile),
            ..Default::default()
        })
    }

    async fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListPromptsResult, ErrorData> {
        // No prompts are defined (capability doc §2): answer an
        // empty list, not a method error.
        Ok(ListPromptsResult::default())
    }

    async fn list_resource_templates(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourceTemplatesResult, ErrorData> {
        // The one resource is a fixed URI with no template
        // variables (capability doc §4): empty list.
        Ok(ListResourceTemplatesResult::default())
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        Ok(ListResourcesResult {
            resources: vec![app::board_resource()],
            ..Default::default()
        })
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<rmcp::model::ReadResourceResponse, ErrorData> {
        if request.uri != app::BOARD_URI {
            return Err(ErrorData::invalid_params(
                format!("unknown resource: {}", request.uri),
                None,
            ));
        }
        // Render at read time from a fresh registry snapshot.
        // The render is file IO over the registry; the dispatch
        // mutex keeps it ordered against tool calls, exactly as
        // the baseline's sequential front end ordered reads.
        let _serialized = self.dispatch.lock().await;
        Ok(
            ReadResourceResult::new(vec![ResourceContents::TextResourceContents {
                uri: app::BOARD_URI.to_string(),
                mime_type: Some(app::APP_MIME_TYPE.to_string()),
                text: app::render_board(&self.neemu),
                meta: Some(app::resource_ui_meta()),
            }])
            .into(),
        )
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let name = request.name.to_string();
        // Profile scoping is process-wide, not list-only: a tool
        // outside the launched profile is unknown to this process,
        // answered exactly like any other unknown tool.
        if !self.profile.serves_tool(&name) {
            return Err(ErrorData::invalid_params(
                format!("unknown tool: {name}"),
                None,
            ));
        }
        let arguments = Value::Object(request.arguments.unwrap_or_default());
        // The baseline served sequentially; hold the dispatch mutex
        // for the whole call so the file-backed registry store sees
        // the same ordering.
        let _serialized = self.dispatch.lock().await;
        let result = match tools::call_tool(&self.neemu, &name, &arguments) {
            Ok(value) => structured_result(value),
            Err(CallError::Gate(error)) => text_result(
                serde_json::to_string(&error.to_json()).unwrap_or_default(),
                true,
            ),
            // The baseline's malformed-argument category: a protocol
            // error carrying the dispatch's own message ("unknown
            // tool: …", "missing required field …", …).
            Err(CallError::Args(message)) => return Err(ErrorData::invalid_params(message, None)),
        };
        Ok(result.into())
    }
}

/// The wire-shape smoke: the catalog the handler serves is the
/// baseline's definitions, in order. (Kept beside the conversion it
/// guards; the integration suite checks the same over the wire.)
#[cfg(test)]
mod tests {
    use super::*;

    /// Budget test (token diet 2026-12-23): the DEFAULT (core)
    /// profile's served payload stays on the diet. Instrument of
    /// record: cl100k_base over `json.dumps(tools)` of the served
    /// array — budget 2,500 tokens; full surface before 7,857,
    /// bare default before 7,857 (the XDG config pinned
    /// `tool_profile = "full"`), core after the diet measured by
    /// the live probe in the lane record. This test pins the
    /// achieved dieted size (compact serialized bytes and total
    /// description chars of the core tools, reconstructed exactly
    /// as `tool_definitions_for` serves them) so the diet cannot
    /// silently regrow; it does not pin 2,500 directly because the
    /// unit instrument is bytes/chars, not the tokenizer.
    #[test]
    fn core_profile_payload_stays_on_the_diet() {
        let tools = tool_definitions_for(&ToolProfile::core());
        assert_eq!(tools.len(), 2);
        let served = serde_json::to_string(&serde_json::json!(tools))
            .expect("served tools serialize");
        let mut desc_chars = 0usize;
        fn count_descriptions(value: &Value, total: &mut usize) {
            match value {
                Value::Object(map) => {
                    for (key, inner) in map {
                        if key == "description" {
                            if let Some(text) = inner.as_str() {
                                *total += text.len();
                            }
                        } else {
                            count_descriptions(inner, total);
                        }
                    }
                }
                Value::Array(items) => {
                    for item in items {
                        count_descriptions(item, total);
                    }
                }
                _ => {}
            }
        }
        for tool in &tools {
            count_descriptions(&serde_json::json!(tool), &mut desc_chars);
        }
        assert!(
            served.len() <= 2_100,
            "core payload regrew: {} bytes",
            served.len()
        );
        assert!(
            desc_chars <= 450,
            "core description prose regrew: {desc_chars} chars"
        );
    }

    #[test]
    fn catalog_matches_the_baseline_definitions() {
        let served: Vec<String> = tool_definitions()
            .iter()
            .map(|tool| tool.name.to_string())
            .collect();
        assert_eq!(served, tools::TOOL_NAMES);
        // 15 since the S3 build (four voice tools; was 11 in S1+S2).
        assert_eq!(served.len(), 15);
        assert_eq!(served[0], "neemu_register_work");
        assert_eq!(served[14], "neemu_export");
    }

    #[test]
    fn catalog_schemas_and_annotations_are_the_baselines_own() {
        let served = serde_json::json!(tool_definitions());
        let baseline = tools::tool_definitions();
        let served_entries = served.as_array().expect("array");
        let baseline_entries = baseline.as_array().expect("array");
        for (served, baseline) in served_entries.iter().zip(baseline_entries) {
            assert_eq!(served["inputSchema"], baseline["inputSchema"]);
            assert_eq!(served["outputSchema"], baseline["outputSchema"]);
            assert_eq!(served["description"], baseline["description"]);
            assert_eq!(served["annotations"], baseline["annotations"]);
        }
    }

    #[test]
    fn instructions_are_wired_with_the_docs_counts() {
        assert_eq!(INSTRUCTIONS.chars().count(), 1808);
        assert_eq!(
            INSTRUCTIONS.lines().next().map(|l| l.chars().count()),
            Some(215)
        );
    }

    #[test]
    fn structured_result_carries_structured_content() {
        let value = serde_json::json!({"total": 0, "records": [], "partial": false});
        let result = structured_result(value.clone());
        assert_eq!(result.structured_content, Some(value));
        assert_eq!(result.is_error, Some(false));
        // Error results stay text-only (capability doc \u00a75).
        let err = text_result("refusal".to_string(), true);
        assert_eq!(err.structured_content, None);
    }

    #[test]
    fn export_is_served_as_a_write() {
        // The D-147 honesty fix, pinned at the served surface:
        // neemu_export writes its bundle into the registry store,
        // so its readOnlyHint must be false (it was true in S1/S2).
        let export = tool_definitions()
            .into_iter()
            .find(|tool| tool.name == "neemu_export")
            .expect("export tool");
        let annotations = export.annotations.expect("annotations");
        assert_eq!(annotations.read_only_hint, Some(false));
    }

    #[test]
    fn core_profile_serves_only_the_spine_in_catalog_order() {
        let served: Vec<String> = tool_definitions_for(&ToolProfile::core())
            .iter()
            .map(|tool| tool.name.to_string())
            .collect();
        assert_eq!(served, ["neemu_list_records", "neemu_export"]);
    }

    #[test]
    fn pack_profile_serves_core_plus_the_pack_in_catalog_order() {
        let profile = ToolProfile::parse("voice").expect("voice parses");
        let served: Vec<String> = tool_definitions_for(&profile)
            .iter()
            .map(|tool| tool.name.to_string())
            .collect();
        assert_eq!(
            served,
            [
                "neemu_analyze_voice",
                "neemu_assess_voice_clonability",
                "neemu_derive_voice",
                "neemu_emit_torori_cue",
                "neemu_list_records",
                "neemu_export",
            ]
        );
    }

    #[test]
    fn full_profile_definitions_equal_the_unfiltered_catalog() {
        let filtered = serde_json::json!(tool_definitions_for(&ToolProfile::Full));
        let unfiltered = serde_json::json!(tool_definitions());
        assert_eq!(filtered, unfiltered);
    }
}
