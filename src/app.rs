//! The MCP Apps surface (SEP-1865, `io.modelcontextprotocol/ui`).
//!
//! One read-only App: the determination board. The server
//! advertises the Apps extension in its capabilities, declares
//! the board as an ordinary `ui://` resource carrying the Apps
//! MIME type, and links it from `neemu_list_records` via the
//! tool's `_meta.ui.resourceUri`. The HTML is a single
//! self-contained file (no external origins — the resource's
//! `_meta.ui.csp` allows none) rendered from a live registry
//! snapshot taken at read time; when a host's bridge answers,
//! the page can refresh itself by calling `neemu_list_records`
//! through the host.
//!
//! The board renders determination STATE only — work ids,
//! titles, tiers, determinations, and the screen records'
//! blocking reasons. Corpus content (media, dialogue, acts,
//! voice material) never enters the payload: the board is a
//! verdict roll over the registry, not a window into any work.
//!
//! Graceful degradation is structural, not a fallback path:
//! `neemu_list_records` keeps returning the complete record
//! listing as its ordinary text result whether or not the
//! client declared the extension. The App is an enhancement
//! for hosts that render it, never the only path to the data.
//!
//! Render bound: a board read enumerates the registry's work
//! records and, per work, that work's screen records only
//! (through the same `neemu_list_records` dispatch the tool
//! serves, kind `screen`). It never opens media, never runs an
//! extraction, and never spawns another process.

use rmcp::model::{MetaObject, Resource};
use serde_json::{json, Map, Value};

use crate::tools;
use crate::Neemu;

/// The Apps extension identifier (SEP-1865).
pub const UI_EXTENSION_ID: &str = "io.modelcontextprotocol/ui";

/// The one Apps resource this server serves.
pub const BOARD_URI: &str = "ui://neemu/determination-board";

/// The Apps profile MIME type the board is served as.
pub const APP_MIME_TYPE: &str = "text/html;profile=mcp-app";

/// The settings object advertised for the extension: the MIME
/// types this server can serve as Apps.
pub fn extension_settings() -> Map<String, Value> {
    let mut settings = Map::new();
    settings.insert(
        "mimeTypes".to_string(),
        json!(["text/html;profile=mcp-app"]),
    );
    settings
}

/// The resource-level `_meta` for the board: the Apps `ui`
/// object. The page is fully self-contained, so the CSP allows
/// no external origins of any kind and no host permissions are
/// requested.
pub fn resource_ui_meta() -> MetaObject {
    let mut meta = MetaObject::new();
    meta.insert(
        "ui".to_string(),
        json!({
            "csp": {
                "connectDomains": [],
                "resourceDomains": [],
                "frameDomains": [],
                "baseUriDomains": [],
            },
            "permissions": {},
        }),
    );
    meta
}

/// The tool-level `_meta` linking a tool to its App resource.
pub fn tool_ui_meta() -> MetaObject {
    let mut meta = MetaObject::new();
    meta.insert("ui".to_string(), json!({"resourceUri": BOARD_URI}));
    meta
}

/// The board as a listable resource.
pub fn board_resource() -> Resource {
    let mut resource = Resource::new(BOARD_URI, "determination-board");
    resource.title = Some("Work records + determination board".to_string());
    resource.description = Some(
        "Neemu's registered works rendered as an MCP App: each work with its \
         tier and screening determination, and the blocking reasons recorded \
         by its screen records. Determination state only — no corpus content. \
         The same records are available as ordinary text from the \
         neemu_list_records tool."
            .to_string(),
    );
    resource.mime_type = Some(APP_MIME_TYPE.to_string());
    resource.meta = Some(resource_ui_meta());
    resource
}

/// The board snapshot: every registered work with its
/// determination state and its screen (blocking) records.
///
/// Per work, the screen records come from the
/// `neemu_list_records` dispatch itself (kind `screen` — gate
/// records stay listable on any work, so this read never trips
/// the extraction gate), and each screen record's determination
/// and reasons are read back from the registry. Nothing else
/// about the work — no media manifest, no extraction records —
/// is read or rendered.
pub fn board_snapshot(neemu: &Neemu) -> Value {
    let mut works = Vec::new();
    let mut cleared = 0usize;
    let mut excluded = 0usize;
    let mut unscreened = 0usize;
    for work in neemu.list_works() {
        let work_id = work["work_id"].as_str().unwrap_or_default().to_string();
        let determination = work
            .get("determination")
            .and_then(|d| d.get("determination"))
            .and_then(|d| d.as_str())
            .unwrap_or("unscreened")
            .to_string();
        match determination.as_str() {
            "cleared" => cleared += 1,
            "excluded" => excluded += 1,
            _ => unscreened += 1,
        }
        let screen_record_id = work
            .get("determination")
            .and_then(|d| d.get("screen_record_id"))
            .and_then(|d| d.as_str())
            .map(|s| s.to_string());
        // The blocking records: this work's screen records, via
        // the backing tool's own dispatch.
        let mut screens = Vec::new();
        if let Ok(listing) = tools::call_tool(
            neemu,
            "neemu_list_records",
            &json!({"work_id": work_id, "kind": "screen", "limit": 100}),
        ) {
            if let Some(records) = listing["records"].as_array() {
                for entry in records {
                    let record_id = entry["record_id"].as_str().unwrap_or_default();
                    let detail = neemu
                        .load_record("screens", &work_id, record_id)
                        .unwrap_or(Value::Null);
                    screens.push(json!({
                        "record_id": record_id,
                        "determination": detail["determination"],
                        "reasons": detail["reasons"],
                        "blocklist_hit": detail["blocklist_hit"],
                    }));
                }
            }
        }
        works.push(json!({
            "work_id": work_id,
            "title": work["title"],
            "tier": work["tier"],
            "determination": determination,
            "screen_record_id": screen_record_id,
            "screens": screens,
        }));
    }
    json!({
        "works": works,
        "counts": {
            "total": works.len(),
            "cleared": cleared,
            "excluded": excluded,
            "unscreened": unscreened,
        },
        "generated_by": "neemu determination-board (MCP Apps)",
    })
}

/// Render the board HTML from a live registry snapshot taken
/// at read time.
pub fn render_board(neemu: &Neemu) -> String {
    embed_payload(&board_snapshot(neemu))
}

/// Embed a JSON payload in the page. The payload rides in a
/// `application/json` script block; `<` is escaped so a work
/// title or reason string can never close the block early.
fn embed_payload(payload: &Value) -> String {
    let raw = serde_json::to_string(payload).unwrap_or_else(|_| "{}".to_string());
    let safe = raw.replace('<', "\\u003c");
    PAGE.replace("__BOARD_PAYLOAD__", &safe)
}

const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Neemu — determination board</title>
<style>
  body { font-family: system-ui, sans-serif; margin: 1rem; color: #1a1a1a; }
  h1 { font-size: 1.15rem; margin: 0 0 .25rem; }
  .sub { color: #555; font-size: .85rem; margin-bottom: .75rem; }
  .chips { display: flex; flex-wrap: wrap; gap: .4rem; margin-bottom: .9rem; }
  .chip { border: 1px solid #bbb; border-radius: 999px; padding: .15rem .6rem; font-size: .8rem; }
  table { border-collapse: collapse; width: 100%; font-size: .85rem; }
  th, td { border-bottom: 1px solid #ddd; text-align: left; padding: .3rem .45rem; vertical-align: top; }
  .state-cleared { color: #146c2e; }
  .state-excluded { color: #b3261e; }
  .state-unscreened { color: #9a6a00; }
  .reasons { color: #666; font-size: .78rem; }
  .empty { color: #555; font-size: .85rem; }
</style>
</head>
<body>
<h1>Determination board</h1>
<div class="sub" id="sub">Loading registry…</div>
<div class="chips" id="chips"></div>
<table>
  <thead><tr><th>Work</th><th>Tier</th><th>Determination</th><th>Blocking records</th></tr></thead>
  <tbody id="works"></tbody>
</table>
<script type="application/json" id="board-data">__BOARD_PAYLOAD__</script>
<script>
"use strict";
function esc(s) {
  return String(s == null ? "" : s).replace(/[&<>"']/g, function (c) {
    return {"&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;"}[c];
  });
}
function render(payload) {
  var counts = payload.counts || {};
  document.getElementById("sub").textContent =
    (counts.total || 0) + " registered works · determination state only, no corpus content";
  var chips = document.getElementById("chips");
  chips.innerHTML = "";
  ["cleared", "excluded", "unscreened"].forEach(function (k) {
    var span = document.createElement("span");
    span.className = "chip";
    span.textContent = k + ": " + (counts[k] || 0);
    chips.appendChild(span);
  });
  var tbody = document.getElementById("works");
  tbody.innerHTML = "";
  var works = payload.works || [];
  if (!works.length) {
    var tr = document.createElement("tr");
    tr.innerHTML = '<td colspan="4" class="empty">No works registered.</td>';
    tbody.appendChild(tr);
    return;
  }
  works.forEach(function (w) {
    var blocking = [];
    (w.screens || []).forEach(function (s) {
      (s.reasons || []).forEach(function (r) { blocking.push(r); });
    });
    var tr = document.createElement("tr");
    tr.innerHTML =
      "<td>" + esc(w.title || w.work_id) +
        '<div class="reasons">' + esc(w.work_id) + "</div></td>" +
      "<td>" + esc(w.tier || "") + "</td>" +
      '<td class="state-' + esc(w.determination) + '">' + esc(w.determination) + "</td>" +
      "<td>" + (blocking.length ? esc(blocking.join("; ")) : "") + "</td>";
    tbody.appendChild(tr);
  });
}
var initial = JSON.parse(document.getElementById("board-data").textContent);
render(initial);
// MCP Apps bridge (SEP-1865): when a host renders this page, it
// answers ui/initialize over postMessage; the app may then ask
// the host to call neemu_list_records and push the fresh result
// back as ui/notifications/tool-result. If no host answers, the
// embedded snapshot above stands — degradation is the default.
(function () {
  if (window.parent === window) return;
  var nextId = 1;
  var pending = {};
  window.addEventListener("message", function (ev) {
    var msg = ev.data;
    if (!msg || msg.jsonrpc !== "2.0") return;
    if (msg.id != null && pending[msg.id]) {
      var done = pending[msg.id];
      delete pending[msg.id];
      done(msg.result);
    } else if (msg.method === "ui/notifications/tool-result") {
      var content = (msg.params && msg.params.content) || [];
      for (var i = 0; i < content.length; i++) {
        if (content[i].type === "text") {
          try {
            var fresh = JSON.parse(content[i].text);
            if (fresh && fresh.works) render(fresh);
          } catch (e) { /* keep the embedded snapshot */ }
        }
      }
    }
  });
  function send(method, params) {
    return new Promise(function (resolve) {
      var id = nextId++;
      pending[id] = resolve;
      window.parent.postMessage({jsonrpc: "2.0", id: id, method: method, params: params}, "*");
    });
  }
  send("ui/initialize", {
    protocolVersion: "2026-01-26",
    appInfo: {name: "neemu-determination-board", version: "1"},
    appCapabilities: {}
  }).then(function () {
    var first = (initial.works || [])[0];
    if (!first) return null;
    return send("tools/call", {name: "neemu_list_records", arguments: {work_id: first.work_id, kind: "screen"}});
  }).catch(function () { /* embedded snapshot stands */ });
})();
</script>
</body>
</html>
"##;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_cannot_close_the_script_block() {
        let payload = json!({"x": "</script><script>alert(1)</script>"});
        let page = embed_payload(&payload);
        // The only literal closing script tags are the template's own two.
        assert_eq!(page.matches("</script>").count(), 2);
        assert!(page.contains("\\u003c/script>"));
    }

    #[test]
    fn board_resource_carries_the_apps_shape() {
        let resource = board_resource();
        assert_eq!(resource.uri, BOARD_URI);
        assert_eq!(resource.mime_type.as_deref(), Some(APP_MIME_TYPE));
        let meta = resource.meta.expect("resource _meta");
        let ui = meta.get("ui").expect("ui object");
        assert_eq!(ui["csp"]["connectDomains"], json!([]));
        assert_eq!(ui["csp"]["resourceDomains"], json!([]));
        assert_eq!(ui["csp"]["frameDomains"], json!([]));
        assert_eq!(ui["csp"]["baseUriDomains"], json!([]));
        assert_eq!(ui["permissions"], json!({}));
    }

    #[test]
    fn extension_settings_name_the_apps_mime_type() {
        let settings = extension_settings();
        assert_eq!(settings["mimeTypes"], json!([APP_MIME_TYPE]));
    }
}
