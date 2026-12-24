// Copyright (C) 2026 James Deucker (bitwisecook) <https://github.com/bitwisecook>
// SPDX-License-Identifier: MIT

//! The `explain` verb: describe the plan for a virtual server or pool.

use std::path::Path;

use bigip_explain::config::{ExplainKind, compute_explain, format_text, full_path_of};
use serde::Serialize;
use tcl_cli_support::{OutputTarget, write_text_output};

use super::answer::{Answer, Form, answer_each};

#[derive(Serialize)]
struct SectionJson {
    heading: &'static str,
    lines: Vec<String>,
}

#[derive(Serialize)]
struct ExplainJson {
    target: String,
    kind: String,
    found: bool,
    sections: Vec<SectionJson>,
}

/// `f5 explain`.
pub fn run_explain(
    kind: &str,
    target: &str,
    inputs: &[std::path::PathBuf],
    json: bool,
    output: Option<&Path>,
    sources: &crate::cli::SourceArgs,
) -> anyhow::Result<u8> {
    // `kind` is clap-validated to "virtual"/"pool"/"auto" (see `cli.rs`), so
    // the parse always succeeds for the non-"auto" case. An unparseable value
    // falls back to `None` (== "auto") rather than an unmatchable hint.
    let kind_hint = if kind == "auto" {
        None
    } else {
        kind.parse::<ExplainKind>().ok()
    };

    let form = if json { Form::Json } else { Form::Text("#") };
    let answer = answer_each(inputs, sources, form, |configuration| {
        let configs: Vec<_> = configuration.loaded.iter().map(|one| &one.config).collect();
        // Use the first config that resolves the target; otherwise the first.
        let mut chosen = 0usize;
        let mut report = compute_explain(configs[0], target, kind_hint);
        for (i, cfg) in configs.iter().enumerate() {
            let r = compute_explain(cfg, target, kind_hint);
            if r.found {
                chosen = i;
                report = r;
                break;
            }
        }

        let rendered = if json {
            let payload = ExplainJson {
                target: report.target.clone(),
                kind: report.kind.clone(),
                found: report.found,
                sections: report
                    .sections
                    .iter()
                    .map(|(h, lines)| SectionJson {
                        heading: h,
                        lines: lines.clone(),
                    })
                    .collect(),
            };
            format!(
                "{}\n",
                tcl_cli_support::ensure_ascii(&serde_json::to_string_pretty(&payload)?)
            )
        } else {
            let full_path = full_path_of(&report, configs[chosen], kind_hint);
            let mut text = format_text(&report, &full_path);
            if !text.ends_with('\n') {
                text.push('\n');
            }
            text
        };

        Ok(Answer {
            text: rendered,
            code: u8::from(!report.found),
        })
    })?;
    write_text_output(&OutputTarget::from_arg(output), &answer.text)?;
    Ok(answer.code)
}
