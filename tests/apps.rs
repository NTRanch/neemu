//! The MCP Apps surface's protocol proof (SEP-1865).
//!
//! A scripted client drives the real binary over stdio through
//! two sessions against a fixture registry holding one cleared
//! work and one excluded work:
//! - Session A declares `io.modelcontextprotocol/ui` in its
//!   client capabilities: discover must advertise the extension
//!   back, the determination board must be listable and readable
//!   as a `ui://` resource with the Apps MIME type, and
//!   `neemu_list_records` must carry the `_meta.ui.resourceUri`
//!   link on its tools/list definition.
//! - Session B withholds the extension: `neemu_list_records`
//!   must still return the complete listing as ordinary text,
//!   byte-identical to session A's — the App is an enhancement,
//!   never the only path.
//!
//! Plus adversarial reads: an unknown `ui://` URI is a typed
//! refusal, a URI-less read is refused at the era guard, and a
//! work title carrying markup cannot break out of the board's
//! embedded JSON block (the unit half lives in `src/app.rs`).

mod common;

use common::{call, png_bytes, screen_cleared, temp_dir};
use serde_json::{json, Value as JsonValue};
use std::collections::HashMap;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;

struct Client {
    child: tokio::process::Child,
    pending: HashMap<JsonValue, JsonValue>,
    receiver: mpsc::UnboundedReceiver<JsonValue>,
    stdin: tokio::process::ChildStdin,
}

fn meta_with_ui() -> JsonValue {
    json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientInfo": {"name": "neemu-apps-test", "version": "test"},
        "io.modelcontextprotocol/clientCapabilities": {
            "extensions": {"io.modelcontextprotocol/ui": {"mimeTypes": ["text/html;profile=mcp-app"]}}
        },
    })
}

fn meta_without_ui() -> JsonValue {
    json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientInfo": {"name": "neemu-apps-test", "version": "test"},
        "io.modelcontextprotocol/clientCapabilities": {},
    })
}

async fn spawn_server(home: &std::path::Path) -> Client {
    let mut child = tokio::process::Command::new(env!("CARGO_BIN_EXE_neemu"))
        .arg("--home")
        .arg(home)
        .arg("--profile")
        .arg("full")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .expect("spawn neemu");
    let stdin = child.stdin.take().expect("stdin");
    let stdout = child.stdout.take().expect("stdout");
    let (sender, receiver) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        let mut lines = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if let Ok(value) = serde_json::from_str::<JsonValue>(&line) {
                let _ = sender.send(value);
            }
        }
    });
    Client {
        child,
        pending: HashMap::new(),
        receiver,
        stdin,
    }
}

impl Client {
    async fn send(&mut self, message: &JsonValue) {
        let mut text = message.to_string();
        text.push('\n');
        self.stdin.write_all(text.as_bytes()).await.expect("send");
        self.stdin.flush().await.expect("flush");
    }

    async fn receive_for(&mut self, id: &JsonValue) -> JsonValue {
        if let Some(response) = self.pending.remove(id) {
            return response;
        }
        loop {
            let response =
                tokio::time::timeout(std::time::Duration::from_secs(30), self.receiver.recv())
                    .await
                    .expect("response within deadline")
                    .expect("a response line");
            if response.get("id") == Some(id) {
                return response;
            }
            if let Some(other) = response.get("id").cloned() {
                self.pending.insert(other, response);
            }
        }
    }

    async fn rpc(&mut self, id: u64, method: &str, params: JsonValue) -> JsonValue {
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
            .await;
        self.receive_for(&json!(id)).await
    }

    async fn shutdown(mut self) {
        drop(self.stdin);
        let _ = tokio::time::timeout(std::time::Duration::from_secs(10), self.child.wait()).await;
    }
}

/// A fixture registry: one cleared work (title carries markup —
/// the board must embed it escaped) and one excluded work (no
/// adult evidence; its screen record is the blocking record).
/// Returns (registry home, cleared work id).
fn fixture_registry() -> (std::path::PathBuf, String) {
    // Two works need two distinct media manifests (work ids are
    // content-addressed over the manifest), so each work gets its
    // own media dir with distinct page bytes.
    let root = temp_dir("apps-fixture");
    let home = root.join("registry");
    let neemu = neemu::Neemu::open(home.clone()).expect("open registry");
    let register = |title: &str, seed: u8| -> String {
        let media = root.join(format!("media-{seed}"));
        std::fs::create_dir_all(&media).expect("media dir");
        for i in 0..2u8 {
            std::fs::write(
                media.join(format!("page-{:03}.png", i + 1)),
                png_bytes(800, 1200, seed + i),
            )
            .expect("write page");
        }
        let work = call(
            &neemu,
            "neemu_register_work",
            json!({
                "title": title,
                "tags": ["hypnosis", "adult"],
                "source": {"kind": "owner_supplied", "ref": "test fixture"},
                "media_dir": media.to_string_lossy(),
                "tier_claim": "A",
            }),
        );
        work["work_id"].as_str().expect("work id").to_string()
    };
    let cleared_id = register("</script><script>alert(1)</script>", 1);
    screen_cleared(&neemu, &cleared_id);
    let excluded_id = register("Excluded Fixture", 41);
    assert_ne!(
        cleared_id, excluded_id,
        "distinct manifests, distinct works"
    );
    let screen = call(
        &neemu,
        "neemu_screen_work",
        json!({"work_id": excluded_id, "evidence": {}}),
    );
    assert_eq!(screen["determination"], json!("excluded"));
    (home, cleared_id)
}

#[tokio::test]
async fn apps_session_negotiates_fetches_and_falls_back() {
    let (home, cleared_id) = fixture_registry();
    // ---- Session A: negotiates the Apps extension. ----
    let mut a = spawn_server(&home).await;
    let discover = a
        .rpc(1, "server/discover", json!({"_meta": meta_with_ui()}))
        .await;
    let result = discover.get("result").expect("discover result");
    let extensions = &result["capabilities"]["extensions"]["io.modelcontextprotocol/ui"];
    assert_eq!(
        extensions["mimeTypes"],
        json!(["text/html;profile=mcp-app"]),
        "discover must advertise the Apps extension: {discover}"
    );
    assert!(
        result["capabilities"].get("tools").is_some(),
        "tools capability kept: {discover}"
    );
    assert!(
        result["capabilities"].get("resources").is_some(),
        "resources capability present: {discover}"
    );
    // resources/list: exactly the one board surface.
    let list = a
        .rpc(2, "resources/list", json!({"_meta": meta_with_ui()}))
        .await;
    let resources = list["result"]["resources"].as_array().expect("resources");
    assert_eq!(resources.len(), 1, "exactly one surface: {list}");
    assert_eq!(resources[0]["uri"], json!("ui://neemu/determination-board"));
    assert_eq!(resources[0]["mimeType"], json!("text/html;profile=mcp-app"));
    assert_eq!(
        resources[0]["_meta"]["ui"]["csp"]["connectDomains"],
        json!([])
    );
    assert_eq!(
        resources[0]["_meta"]["ui"]["csp"]["resourceDomains"],
        json!([])
    );
    assert_eq!(resources[0]["_meta"]["ui"]["permissions"], json!({}));
    // resources/read: the rendered board with live fixture data.
    let read = a
        .rpc(
            3,
            "resources/read",
            json!({"uri": "ui://neemu/determination-board", "_meta": meta_with_ui()}),
        )
        .await;
    let contents = read["result"]["contents"].as_array().expect("contents");
    assert_eq!(contents.len(), 1);
    assert_eq!(contents[0]["mimeType"], json!("text/html;profile=mcp-app"));
    let html = contents[0]["text"].as_str().expect("page text");
    assert!(html.contains("id=\"board-data\""), "payload block present");
    assert!(
        html.contains("\"determination\":\"cleared\""),
        "cleared work rendered: {html}"
    );
    assert!(
        html.contains("\"determination\":\"excluded\""),
        "excluded work rendered"
    );
    assert!(
        html.contains("insufficient_evidence"),
        "blocking reason rendered from the screen record"
    );
    // The markup-carrying title cannot close the embedded block:
    // the only literal closing tags are the template's own two.
    assert_eq!(html.matches("</script>").count(), 2, "page: {html}");
    assert!(html.contains("\\u003c/script>"));
    // tools/list: the backing tool's definition carries the link.
    let tools = a
        .rpc(4, "tools/list", json!({"_meta": meta_with_ui()}))
        .await;
    let listing = tools["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .find(|t| t["name"] == "neemu_list_records")
        .expect("list_records definition")
        .clone();
    assert_eq!(
        listing["_meta"]["ui"]["resourceUri"],
        json!("ui://neemu/determination-board")
    );
    // Session A's text result for the backing tool.
    let call_a = a
        .rpc(
            5,
            "tools/call",
            json!({"name": "neemu_list_records",
                   "arguments": {"work_id": cleared_id, "kind": "screen"},
                   "_meta": meta_with_ui()}),
        )
        .await;
    let text_a = call_a["result"]["content"][0]["text"]
        .as_str()
        .expect("text result")
        .to_string();
    a.shutdown().await;
    // ---- Session B: withholds the extension. ----
    let mut b = spawn_server(&home).await;
    b.rpc(1, "server/discover", json!({"_meta": meta_without_ui()}))
        .await;
    let call_b = b
        .rpc(
            2,
            "tools/call",
            json!({"name": "neemu_list_records",
                   "arguments": {"work_id": cleared_id, "kind": "screen"},
                   "_meta": meta_without_ui()}),
        )
        .await;
    let text_b = call_b["result"]["content"][0]["text"]
        .as_str()
        .expect("text result")
        .to_string();
    b.shutdown().await;
    // The degradation proof: byte-identical text either way.
    assert_eq!(text_a, text_b, "text result must be byte-identical");
    let parsed: JsonValue = serde_json::from_str(&text_a).expect("listing JSON");
    assert_eq!(
        parsed["total"],
        json!(1),
        "the cleared work's screen record"
    );
}

#[tokio::test]
async fn unknown_resource_read_is_a_typed_refusal() {
    let home = temp_dir("apps-unknown");
    let mut client = spawn_server(&home).await;
    client
        .rpc(1, "server/discover", json!({"_meta": meta_with_ui()}))
        .await;
    let refusal = client
        .rpc(
            2,
            "resources/read",
            json!({"uri": "ui://neemu/nope", "_meta": meta_with_ui()}),
        )
        .await;
    assert_eq!(
        refusal["error"]["code"],
        json!(-32602),
        "refusal: {refusal}"
    );
    let message = refusal["error"]["message"].as_str().expect("message");
    assert!(
        message.contains("ui://neemu/nope"),
        "refusal names the URI: {message}"
    );
    client.shutdown().await;
}

#[tokio::test]
async fn read_without_uri_is_refused_at_the_guard() {
    let home = temp_dir("apps-nouri");
    let mut client = spawn_server(&home).await;
    let refusal = client
        .rpc(1, "resources/read", json!({"_meta": meta_with_ui()}))
        .await;
    assert_eq!(
        refusal["error"]["code"],
        json!(-32602),
        "refusal: {refusal}"
    );
    assert_eq!(
        refusal["error"]["message"],
        json!("resources/read requires a uri")
    );
    client.shutdown().await;
}
