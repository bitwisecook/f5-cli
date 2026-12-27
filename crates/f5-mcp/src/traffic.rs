//! Project the pinned Tcl registry's traffic facts without duplicating its tables.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use tcl_registry::{
    event_facts::{event_facts, events_for_profile},
    events::EventRegistry,
    profiles::ProfileRegistry,
};

const REGISTRY_REVISION: &str = include_str!("../../../tcl-lsp.rev");

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Profile,
    Event,
    Flow,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct TrafficQuery {
    /// Profile type, iRule event, or representative flow chain.
    kind: Kind,
    /// Registry identifier, such as `CLIENTSSL`, `HTTP_REQUEST_DATA`, or `tcp_clientssl_http`.
    #[schemars(length(min = 1, max = 96))]
    name: String,
}

pub(crate) struct TrafficMap {
    profiles: ProfileRegistry,
    events: EventRegistry,
}

impl TrafficMap {
    pub(crate) fn new() -> Self {
        Self {
            profiles: ProfileRegistry::build(),
            events: EventRegistry::build(),
        }
    }

    pub(crate) fn lookup(&self, query: &TrafficQuery) -> Result<Value, &'static str> {
        let name = &query.name;
        if name.is_empty()
            || name.len() > 96
            || !name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
        {
            return Err(
                "Supply a registry identifier of 1–96 ASCII letters, numbers, underscores or hyphens.",
            );
        }
        let (kind, path, facts) = match query.kind {
            Kind::Profile => ("profile", "profiles.rs", self.profile(name)),
            Kind::Event => ("event", "events.rs", self.event(name)),
            Kind::Flow => ("flow", "events.rs", self.flow(name)),
        };
        Ok(json!({
            "status": if facts.is_some() { "recorded" } else { "unknown" },
            "kind": kind,
            "query": name,
            "facts": facts,
            "evidence": {
                "basis": "pinned_typed_registry",
                "revision": REGISTRY_REVISION.trim(),
                "definition": registry_source(path),
                "eventCategories": registry_source("event_facts/generated.rs"),
            },
            "scope": "Type-level registry facts and representative chains. Configured attachments, factory profile inheritance, installed capabilities and actual firing require separate evidence.",
        }))
    }

    fn profile(&self, name: &str) -> Option<Value> {
        let profile = self.profiles.get_profile(&name.to_ascii_uppercase())?;
        Some(json!({
            "name": profile.name,
            "layer": profile.layer,
            "side": profile.side,
            "impliedProfileTypes": profile.inferred_parents(),
            "forbiddenProfileTypes": profile.forbidden_peers(),
            "eventsNamingThisProfileType": events_for_profile(profile.name),
        }))
    }

    fn event(&self, name: &str) -> Option<Value> {
        let name = name.to_ascii_uppercase();
        let event = self.events.get_props(&name)?;
        Some(json!({
            "name": name,
            "firingSide": event.side_label(),
            "transport": event.transport,
            "registryProfileTypes": event.implied_profiles,
            "categories": event_facts(&name).map(|facts| facts.categories),
            "multiplicity": self.events.multiplicity(&name),
            "setupEvent": event.setup_event,
            "dataCollectionProtocols": event.data_collect_protocols,
            "dataCollectionSide": self.events.data_collect_requirement(&name).map(|(_, side)| side),
        }))
    }

    fn flow(&self, name: &str) -> Option<Value> {
        let flow = self
            .events
            .flow_chains()
            .iter()
            .find(|chain| chain.chain_id.eq_ignore_ascii_case(name))?;
        let steps: Vec<_> = flow
            .steps
            .iter()
            .map(|step| {
                json!({
                    "event": step.event,
                    "phase": step.phase,
                    "conditional": step.conditional,
                    "condition": step.condition_note,
                })
            })
            .collect();
        Some(json!({
            "name": flow.chain_id,
            "description": flow.description,
            "profileTypes": flow.profiles,
            "steps": steps,
            "notes": flow.notes,
        }))
    }
}

fn registry_source(path: &str) -> String {
    format!(
        "https://github.com/bitwisecook/tcl-lsp/blob/{}/rust/tcl-registry/src/{path}",
        REGISTRY_REVISION.trim(),
    )
}
