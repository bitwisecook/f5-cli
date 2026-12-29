//! Task-oriented navigation into the SDK designs and manuals.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

const CONTROL_DOCS: &str = "https://bitwisecook.github.io/bigip-control-rs";

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum Task {
    ParseConfiguration,
    ReadArchive,
    QueryConfiguration,
    InspectTraffic,
    ReadDevice,
    ReadNativeRoute,
    CheckChange,
    RecoverRun,
    PlanEstate,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct GuideQuery {
    /// Work you need to perform.
    task: Task,
}

pub(crate) fn guide(query: &GuideQuery) -> Value {
    let (owner, calls, evidence, reference): (_, &[_], _, _) = match query.task {
        Task::ParseConfiguration => (
            "Configuration parser and object model",
            &["bigip-conf", "bigip-conf-tree", "bigip-object"],
            "Parse native configuration first. Keep source and object identity with the result.",
            "docs/design/layers.html",
        ),
        Task::ReadArchive => (
            "Archive driver and adaptor device",
            &["ArchiveDriver", "Adaptor.device", "Device.load"],
            "A view describes the saved source. Keep its format and source provenance.",
            "docs/design/api/adapter.html#follow-a-read-from-driver-to-typed-view",
        ),
        Task::QueryConfiguration => (
            "f5q query engine",
            &["f5q-source", "f5q-query"],
            "Build the query over a named source. Keep source completeness and absence evidence distinct.",
            "docs/design/layers.html",
        ),
        Task::InspectTraffic => (
            "Traffic map and source-specific configuration",
            &["traffic_map", "Device.load", "View.observation"],
            "Use typed map facts for profile types and representative events. Read attachments and rules for the named virtual server separately.",
            "docs/design/api/adapter.html",
        ),
        Task::ReadDevice => (
            "Adaptor device with a registered driver",
            &["Adaptor.device", "Device.load", "View.observation"],
            "Select the authority locally. Load the object keys and inspect the resulting observations.",
            "docs/design/api/adapter.html#follow-a-read-from-driver-to-typed-view",
        ),
        Task::ReadNativeRoute => (
            "Driver and connection",
            &["RestDriver.route", "Connection", "RestResponse"],
            "A direct response describes one request. Preserve its status, provenance and delivery evidence.",
            "docs/design/layers.html#connections-and-drivers",
        ),
        Task::CheckChange => (
            "Adaptor transaction",
            &[
                "Device.transaction",
                "Transaction.load",
                "Transaction.preview",
                "Transaction.qualify",
            ],
            "Read a fresh baseline, then inspect the proposed units and blockers. Qualification can read the footprint without admitting a write.",
            "docs/design/execution-timelines.html#preview-and-qualification",
        ),
        Task::RecoverRun => (
            "Original adaptor journal and admitted run",
            &["Adaptor.run", "Run.status", "Run.outcome"],
            "Keep the original run ID and journal. Read its status before continuing the same run.",
            "docs/design/async-calls.html#recovering-an-admitted-run",
        ),
        Task::PlanEstate => (
            "Estate and application definitions",
            &[
                "Estate definition",
                "Application schema",
                "Placement",
                "Adaptor authority map",
            ],
            "Resolve placement, resource identities and authority ownership before planning the change.",
            "docs/design/estate-definition.html",
        ),
    };
    json!({
        "owner": owner,
        "callsOrPackages": calls,
        "evidenceToKeep": evidence,
        "design": format!("{CONTROL_DOCS}/{reference}"),
        "nativeManuals": format!("{CONTROL_DOCS}/index.html"),
        "architecture": format!("{CONTROL_DOCS}/docs/design/layers.html"),
        "scope": "SDK navigation. Use the native manual for exact call names and wait semantics.",
    })
}
