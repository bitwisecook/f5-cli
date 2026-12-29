use std::{
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};

use serde_json::{Value, json};

const PUBLIC_MAP: &str = concat!(
    "https://github.com/bitwisecook/bigip-traffic-map/blob/",
    "7c3e8494cdb112b413f45801376494491c4caf23f20660163c87c8c765f378fd"
);

struct StdioServer {
    child: Child,
    input: ChildStdin,
    output: Receiver<String>,
    next_id: u64,
    stateless: bool,
}

impl StdioServer {
    fn start(stateless: bool) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_f5-mcp"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("start f5-mcp");
        let input = child.stdin.take().expect("stdin pipe");
        let stdout = child.stdout.take().expect("stdout pipe");
        let (sender, output) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            input,
            output,
            next_id: 0,
            stateless,
        }
    }

    fn send(&mut self, message: &Value) {
        writeln!(self.input, "{message}").expect("write JSON-RPC request");
        self.input.flush().expect("flush request");
    }

    fn receive(&self) -> Value {
        let line = self
            .output
            .recv_timeout(Duration::from_secs(10))
            .expect("receive JSON-RPC response");
        serde_json::from_str(&line).expect("stdout contains only JSON-RPC")
    }

    fn request(&mut self, method: &str, mut params: Value) -> Value {
        self.next_id += 1;
        if self.stateless {
            params["_meta"] = json!({
                "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                "io.modelcontextprotocol/clientCapabilities": {},
                "io.modelcontextprotocol/clientInfo": {"name": "f5-mcp-test", "version": "1"},
            });
        }
        let id = self.next_id;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        let response = self.receive();
        assert_eq!(response["jsonrpc"], "2.0");
        assert_eq!(response["id"], id);
        response
    }

    fn tool(&mut self, name: &str, arguments: &Value) -> Value {
        self.request("tools/call", json!({"name": name, "arguments": arguments}))
    }
}

impl Drop for StdioServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn legacy_stdio_exposes_bounded_read_only_evidence() {
    let mut server = StdioServer::start(false);
    let response = server.request(
        "initialize",
        json!({
            "protocolVersion": "2025-11-25",
            "clientInfo": {"name": "f5-mcp-test", "version": "1"},
            "capabilities": {}
        }),
    );
    assert_eq!(response["result"]["protocolVersion"], "2025-11-25");
    assert_eq!(response["result"]["serverInfo"]["name"], "f5-mcp");
    server.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));

    let listed = server.request("tools/list", json!({}));
    let tools = listed["result"]["tools"].as_array().expect("tools array");
    let mut names: Vec<_> = tools
        .iter()
        .map(|tool| tool["name"].as_str().expect("tool name"))
        .collect();
    names.sort_unstable();
    assert_eq!(names, ["sdk_guide", "traffic_map"]);
    for tool in tools {
        assert_eq!(tool["annotations"]["readOnlyHint"], true);
        assert_eq!(tool["annotations"]["destructiveHint"], false);
        assert_eq!(tool["annotations"]["openWorldHint"], false);
        assert_eq!(tool["inputSchema"]["additionalProperties"], false);
    }

    let response = server.tool(
        "traffic_map",
        &json!({"kind": "profile", "name": "clientssl"}),
    );
    let profile = &response["result"]["structuredContent"];
    assert_eq!(profile["status"], "recorded");
    assert_eq!(profile["facts"]["name"], "CLIENTSSL");
    assert!(
        profile["facts"]["impliedProfileTypes"]
            .as_array()
            .unwrap()
            .contains(&json!("TCP"))
    );
    assert_eq!(
        profile["evidence"]["revision"],
        include_str!("../../../tcl-lsp.rev").trim()
    );

    let response = server.tool(
        "traffic_map",
        &json!({"kind": "event", "name": "HTTP_REQUEST_DATA"}),
    );
    let event = &response["result"]["structuredContent"];
    assert_eq!(event["facts"]["setupEvent"], "HTTP_REQUEST");
    assert_eq!(event["facts"]["dataCollectionProtocols"], json!(["HTTP"]));
    assert_eq!(event["facts"]["dataCollectionSide"], "client");

    let response = server.tool(
        "traffic_map",
        &json!({"kind": "flow", "name": "tcp_clientssl_http"}),
    );
    let flow = &response["result"]["structuredContent"];
    assert_eq!(flow["facts"]["name"], "tcp_clientssl_http");
    assert!(
        flow["facts"]["steps"]
            .as_array()
            .unwrap()
            .iter()
            .any(|step| step["conditional"] == true)
    );

    let response = server.tool(
        "traffic_map",
        &json!({"kind": "event", "name": "NOT_A_KNOWN_EVENT"}),
    );
    let missing = &response["result"]["structuredContent"];
    assert_eq!(missing["status"], "unknown");
    assert!(missing["facts"].is_null());

    let response = server.tool(
        "traffic_map",
        &json!({"kind": "profile", "name": "x".repeat(97)}),
    );
    assert!(response.get("error").is_some() || response["result"]["isError"] == true);
    let response = server.tool(
        "sdk_guide",
        &json!({"task": "recover_run", "url": "https://device.example"}),
    );
    assert!(response.get("error").is_some() || response["result"]["isError"] == true);

    // Check that the bounded transport drains a long line and still answers a normal request.
    server.send(&json!({
        "jsonrpc": "2.0", "id": "oversized", "method": "tools/call",
        "params": { "name": "traffic_map", "arguments": { "kind": "event", "name": "x".repeat(70_000) } }
    }));
    let response = server.receive();
    assert_eq!(response["id"], "oversized");
    assert!(response.get("error").is_some());

    let recovery = server.tool("sdk_guide", &json!({"task": "recover_run"}));
    assert_eq!(
        recovery["result"]["structuredContent"]["callsOrPackages"],
        json!(["Adaptor.run", "Run.status", "Run.outcome"])
    );
    let resources = server.request("resources/list", json!({}));
    assert_eq!(
        resources["result"]["resources"][0]["uri"],
        "bigip://catalogue/mcp"
    );
    let other = server.request("resources/read", json!({"uri": "file:///etc/hosts"}));
    assert!(other.get("error").is_some());
}

#[test]
fn public_evidence_distinguishes_factory_unknowns_and_scoped_reports() {
    let mut server = StdioServer::start(true);
    let response = server.request("server/discover", json!({}));
    assert_eq!(response["result"]["resultType"], "complete");

    let response = server.tool(
        "traffic_map",
        &json!({"kind": "profile", "name": "clientssl"}),
    );
    let profile = &response["result"]["structuredContent"];
    assert_eq!(profile["catalogue"]["basis"], "catalogue_declaration");
    assert_eq!(profile["evidence"]["basis"], "pinned_typed_registry");
    assert_eq!(
        profile["catalogue"]["uri"],
        format!("{PUBLIC_MAP}/maps/profiles.rs")
    );

    let response = server.tool(
        "traffic_map",
        &json!({
            "kind": "factory_profile", "name": "/Common/clientssl"
        }),
    );
    let factory = &response["result"]["structuredContent"];
    assert_eq!(factory["status"], "unknown");
    assert!(factory["facts"].is_null());
    assert_eq!(factory["catalogue"]["basis"], "catalogue_declaration");

    let response = server.tool(
        "traffic_map",
        &json!({
            "kind": "factory_profile", "name": "/Common/../clientssl"
        }),
    );
    assert!(response.get("error").is_some() || response["result"]["isError"] == true);

    let response = server.tool(
        "traffic_map",
        &json!({
            "kind": "observation", "name": "trafficmap-lab-019"
        }),
    );
    let observation = &response["result"]["structuredContent"];
    assert_eq!(observation["status"], "published_reference");
    assert!(observation["facts"].is_null());
    assert_eq!(
        observation["evidence"]["basis"],
        "published_scoped_observation"
    );
    assert_eq!(
        observation["evidence"]["uri"],
        format!("{PUBLIC_MAP}/observations/trafficmap-lab-019.md")
    );

    let response = server.tool(
        "traffic_map",
        &json!({
            "kind": "observation", "name": "unpublished"
        }),
    );
    let unrecorded = &response["result"]["structuredContent"];
    assert_eq!(unrecorded["status"], "unknown");
    assert!(unrecorded["evidence"].is_null());
}

#[test]
fn stateless_stdio_serves_discovery_and_the_fixed_resource() {
    let mut server = StdioServer::start(true);
    let discovery = server.request("server/discover", json!({}));
    assert_eq!(discovery["result"]["resultType"], "complete");
    assert!(
        discovery["result"]["supportedVersions"]
            .as_array()
            .unwrap()
            .contains(&json!("2026-07-28"))
    );

    let tools = server.request("tools/list", json!({}));
    assert_eq!(tools["result"]["cacheScope"], "public");
    assert_eq!(tools["result"]["tools"].as_array().unwrap().len(), 2);

    let response = server.request("resources/read", json!({"uri": "bigip://catalogue/mcp"}));
    let resource = &response["result"];
    assert_eq!(resource["cacheScope"], "public");
    assert_eq!(resource["contents"][0]["uri"], "bigip://catalogue/mcp");
    assert_eq!(resource["contents"][0]["mimeType"], "text/markdown");
    assert!(
        resource["contents"][0]["text"]
            .as_str()
            .unwrap()
            .contains(&format!("{PUBLIC_MAP}/observations/trafficmap-lab-019.md"))
    );
    assert!(
        resource["contents"][0]["text"]
            .as_str()
            .unwrap()
            .contains("representative flow")
    );
}
