//! Project the pinned Tcl registry's traffic facts without duplicating its tables.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use tcl_registry::{
    event_facts::{event_facts, events_for_profile},
    events::EventRegistry,
    profiles::ProfileRegistry,
};

use crate::publication;

const REGISTRY_REVISION: &str = include_str!("../../../tcl-lsp.rev");

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Profile,
    Event,
    Flow,
    FactoryProfile,
    Observation,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct TrafficQuery {
    /// A catalogue type, event or flow, a named factory profile, or a published observation report.
    kind: Kind,
    /// For example `CLIENTSSL`, `HTTP_REQUEST_DATA`, `tcp_clientssl_http`,
    /// `/Common/clientssl`, or `trafficmap-lab-019`.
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
        match query.kind {
            Kind::FactoryProfile if !valid_factory_path(name) => {
                return Err(
                    "Supply a full factory profile path of up to 96 ASCII characters, such as /Common/clientssl.",
                );
            }
            Kind::FactoryProfile => {}
            _ if name.len() > 96 || !valid_identifier(name) => {
                return Err(
                    "Supply an identifier of 1–96 ASCII letters, numbers, underscores or hyphens.",
                );
            }
            _ => {}
        }
        let (kind, path, facts) = match query.kind {
            Kind::FactoryProfile => {
                return Ok(json!({
                    "status": "unknown",
                    "kind": "factory_profile",
                    "query": name,
                    "facts": null,
                    "scope": "Named factory inheritance requires build-specific profile evidence. The published profile table declares type implication, with no checked lookup for named defaults-from values.",
                    "catalogue": publication::declaration("maps/profiles.rs"),
                }));
            }
            Kind::Observation => {
                let evidence = publication::observation(name);
                return Ok(json!({
                    "status": if evidence.is_some() { "published_reference" } else { "unknown" },
                    "kind": "observation",
                    "query": name,
                    "facts": null,
                    "evidence": evidence,
                    "scope": "The public report records scoped traffic on its stated build and configurations. It is published as prose. The MCP has no checked observation rows or current runtime evidence for this query.",
                }));
            }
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
            "catalogue": publication::declaration(&format!("maps/{path}")),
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

fn valid_identifier(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
}

fn valid_factory_path(name: &str) -> bool {
    let Some(path) = name.strip_prefix('/') else {
        return false;
    };
    name.len() <= 96 && path.split_once('/').is_some() && path.split('/').all(valid_identifier)
}

fn registry_source(path: &str) -> String {
    format!(
        "https://github.com/bitwisecook/tcl-lsp/blob/{}/rust/tcl-registry/src/{path}",
        REGISTRY_REVISION.trim(),
    )
}
