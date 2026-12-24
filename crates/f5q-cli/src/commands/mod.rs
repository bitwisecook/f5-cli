// Copyright (C) 2026 James Deucker (bitwisecook) <https://github.com/bitwisecook>
// SPDX-License-Identifier: MIT

//! Verb handlers for the `f5-query` CLI.
//!
//! The handlers here need only file I/O plus the `bigip-conf` parser.

pub mod application_plan;
pub mod cleanup;
pub mod convert;
pub mod diff;
pub mod emit;
pub mod enrich_pcapng;
pub mod enrich_wireshark;
pub mod estate_plan;
pub mod explain;
pub mod explain_flow;
pub mod extract;
pub mod fetch;
pub mod graph;
pub mod grep;
mod input;
pub mod irule;
pub(crate) mod live;
pub mod merge;
pub mod pcap_remap;
mod private;
pub mod profile;
pub mod pull;
pub mod push;
pub mod query;
pub mod redact;
pub mod registry_dump;
pub mod remote;
pub mod rename;
pub mod scf;
pub mod secrets;
pub mod split;
pub mod stats;
pub mod tmsh;
pub mod tmsh_read;
pub mod unredact;
pub mod validate;

/// One view of every loaded configuration.
///
/// A view holds an object once. When two inputs define the same object, such
/// as both members of a device group, the first definition stays and a warning
/// names the rest. A name without a partition gets the one that `tmsh list`
/// output states, or `Common`.
pub(crate) fn object_view(loaded: &[bigip_conf::input::LoadedConfig]) -> bigip_object::View {
    let partitions: Vec<_> = loaded
        .iter()
        .map(|config| f5q_query::view::listed_partition(&config.source))
        .collect();
    let sources: Vec<_> = loaded
        .iter()
        .zip(&partitions)
        .map(|(config, partition)| f5q_query::view::TextSource {
            uri: &config.uri,
            text: &config.source,
            partition: partition.as_deref().unwrap_or("Common"),
        })
        .collect();
    let (view, repeated) = f5q_query::view::read_view(&sources);
    warn_of_repeated(&repeated);
    view
}

/// Names the definitions that are not merged.
pub(crate) fn warn_of_repeated(repeated: &[String]) {
    if let Some(first) = repeated.first() {
        eprintln!(
            "warning: {} repeated definition(s), the first is {first}: only the values of the \
             first definition of an object are used",
            repeated.len()
        );
    }
}

/// The `(file, text)` pairs that [`object_view`] read.
pub(crate) fn view_files(loaded: &[bigip_conf::input::LoadedConfig]) -> Vec<(&str, &str)> {
    loaded
        .iter()
        .map(|config| (config.uri.as_str(), config.source.as_str()))
        .collect()
}
