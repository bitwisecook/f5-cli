// Copyright (C) 2026 James Deucker (bitwisecook) <https://github.com/bitwisecook>
// SPDX-License-Identifier: MIT

//! The `explain-flow` verb: trace each flow in a PCAP through the BIG-IP
//! config.

use std::path::Path;

use bigip_explain::flow::{ExplainFlowOptions, explain_flow};
use tcl_cli_support::{OutputTarget, write_text_output};

/// Entry point for `f5 explain-flow`.
// Arg list and bool flags mirror the verb's CLI options one-for-one; a struct
// would just re-wrap the same one-shot parameters.
#[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools)]
pub fn run_explain_flow(
    pcap: &Path,
    paths: &[std::path::PathBuf],
    tshark: bool,
    keylog: Option<&Path>,
    tshark_filter: Option<&str>,
    simulate: bool,
    no_event_bodies: bool,
    max_event_lines: usize,
    json: bool,
    output: Option<&Path>,
) -> anyhow::Result<u8> {
    let report = explain_flow(
        pcap,
        &ExplainFlowOptions {
            paths,
            passphrase: crate::cli::PassphraseArgs::default().to_options(),
            tshark,
            keylog,
            tshark_filter,
            simulate,
            no_event_bodies,
            max_event_lines,
        },
    )
    .map_err(anyhow::Error::msg)?;

    let rendered = if json {
        format!(
            "{}\n",
            tcl_cli_support::ensure_ascii(&serde_json::to_string_pretty(&report.to_value())?)
        )
    } else {
        report.to_text()
    };
    write_text_output(&OutputTarget::from_arg(output), &rendered)?;

    Ok(u8::from(report.matched_count() == 0))
}
