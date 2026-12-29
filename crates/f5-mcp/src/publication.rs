//! References into immutable public traffic-map sources.

use serde_json::{Value, json};

const REPO: &str = "https://github.com/bitwisecook/bigip-traffic-map";
const REVISION: &str = "7c3e8494cdb112b413f45801376494491c4caf23f20660163c87c8c765f378fd";
const REPORT_ID: &str = "trafficmap-lab-019";

pub(crate) fn declaration(table: &str) -> Value {
    json!({
        "basis": "catalogue_declaration",
        "revision": REVISION,
        "uri": file_uri(table),
    })
}

pub(crate) fn observation(name: &str) -> Option<Value> {
    name.eq_ignore_ascii_case(REPORT_ID).then(|| {
        json!({
            "basis": "published_scoped_observation",
            "id": REPORT_ID,
            "revision": REVISION,
            "uri": observation_uri(),
        })
    })
}

pub(crate) fn scope_links() -> String {
    format!(
        "## Published evidence\n\n- [Profile catalogue]({})\n- [Scoped HTTPS observation report]({})\n",
        file_uri("maps/profiles.rs"),
        observation_uri(),
    )
}

fn observation_uri() -> String {
    file_uri("observations/trafficmap-lab-019.md")
}

fn file_uri(path: &str) -> String {
    format!("{REPO}/blob/{REVISION}/{path}")
}
