// Copyright (C) 2026 James Deucker (bitwisecook) <https://github.com/bitwisecook>
// SPDX-License-Identifier: MIT

//! One answer for each configuration that a command reads.
//!
//! One configuration gives the plain output of the command. More than one, or
//! an estate, gives the output of each with its name, and names each device
//! that cannot be read.

use std::path::{Path, PathBuf};

use f5q_source::Source;
use f5q_source::configuration::{Configuration, configurations};
use serde_json::{Value, json};

use crate::cli::SourceArgs;

/// The output of a command for one configuration, and its exit code.
pub(crate) struct Answer {
    pub text: String,
    pub code: u8,
}

/// How to put the answers together.
#[derive(Clone, Copy)]
pub(crate) enum Form {
    /// One JSON array with `uri` and `answer`, or `uri` and `error`.
    Json,
    /// One after the other, each below a comment that names it. The text is
    /// what starts a comment.
    Text(&'static str),
}

/// Names each device that is not in the answer, and ends with one line that a
/// reader cannot take for a complete answer.
pub(crate) fn warn_of_missing<'a>(faults: impl IntoIterator<Item = (&'a String, &'a String)>) {
    let mut count = 0;
    for (uri, why) in faults {
        count += 1;
        eprintln!("warning: {uri} is not in the answer: {why}");
    }
    match count {
        0 => {}
        1 => eprintln!("warning: the answer is not complete: 1 device is missing"),
        _ => eprintln!("warning: the answer is not complete: {count} devices are missing"),
    }
}

/// Runs a command on each configuration of the inputs. The exit code is the
/// lowest one, so a search succeeds when one device has a match.
pub(crate) fn answer_each(
    inputs: &[PathBuf],
    sources: &SourceArgs,
    form: Form,
    mut run: impl FnMut(&Configuration) -> anyhow::Result<Answer>,
) -> anyhow::Result<Answer> {
    let inputs: Vec<_> = inputs
        .iter()
        .map(|input| input.to_string_lossy().into_owned())
        .collect();
    let all = configurations(&inputs, &sources.to_options()).map_err(anyhow::Error::msg)?;
    if let ([only], false) = (all.found.as_slice(), all.estate) {
        return run(only);
    }
    let mut faults = all.faults;
    let mut code = u8::MAX;
    let mut answers = Vec::new();
    for configuration in &all.found {
        let answer = match run(configuration) {
            Ok(answer) => answer,
            Err(why) => {
                faults.push((configuration.uri(), why.to_string()));
                continue;
            }
        };
        code = code.min(answer.code);
        answers.push((configuration.uri(), answer.text));
    }
    warn_of_missing(faults.iter().map(|(uri, why)| (uri, why)));
    if answers.is_empty() {
        anyhow::bail!("no input gives an answer");
    }
    let text = match form {
        Form::Text(comment) => {
            let answers = answers
                .iter()
                .map(|(uri, text)| format!("{comment} {uri}\n{}\n", text.trim_end()));
            let faults = faults.iter().map(|(uri, why)| {
                format!("{comment} {uri}: not read: {}\n", why.replace('\n', " "))
            });
            answers.chain(faults).collect::<Vec<_>>().join("\n")
        }
        Form::Json => {
            let mut array = Vec::new();
            for (uri, text) in answers {
                let answer: Value = serde_json::from_str(&text)?;
                array.push(json!({ "uri": uri, "answer": answer }));
            }
            let faults = faults.iter();
            array.extend(faults.map(|(uri, why)| json!({ "uri": uri, "error": why })));
            let text = serde_json::to_string_pretty(&array)?;
            tcl_cli_support::ensure_ascii(&text) + "\n"
        }
    };
    Ok(Answer { text, code })
}

/// The URI and text of an input that must be one configuration.
pub(crate) fn read_one(input: &str, sources: &SourceArgs) -> Result<(String, String), String> {
    if !f5q_source::is_remote(input) {
        return bigip_conf::input::read_path(input, false, &sources.passphrase.to_options())
            .map_err(|error| error.to_string());
    }
    let mut read = read_all(input, sources)?;
    if read.len() > 1 {
        return Err(more_than_one(input));
    }
    Ok(read.remove(0))
}

fn more_than_one(input: &str) -> String {
    format!("{input}: this command reads one device. Add #NAME to choose it")
}

/// The text of one configuration, and the kinds that were not read if it comes
/// from a live device. The text of a device has the objects that F5 supplies.
pub(crate) fn read_side(
    input: &Path,
    sources: &SourceArgs,
) -> anyhow::Result<(String, Option<Vec<String>>)> {
    let name = input.to_string_lossy();
    if !f5q_source::is_remote(&name) {
        return Ok((read_one_path(input, sources)?, None));
    }
    let mut opened =
        f5q_source::open(&name, false, &sources.to_options()).map_err(anyhow::Error::msg)?;
    if opened.len() > 1 {
        anyhow::bail!(more_than_one(&name));
    }
    f5q_source::load_devices(&mut opened);
    match opened.pop().map(|named| named.source) {
        Some(Source::File(file)) => Ok((file.source, None)),
        Some(Source::Device(device)) => Ok((device.text(), Some(device.unread().to_vec()))),
        Some(Source::Fault(why)) => anyhow::bail!(why),
        None => anyhow::bail!("{name}: there is no device"),
    }
}

/// The URI and text of each configuration of an input.
pub(crate) fn read_all(input: &str, sources: &SourceArgs) -> Result<Vec<(String, String)>, String> {
    if !f5q_source::is_remote(input) {
        return read_one(input, sources).map(|one| vec![one]);
    }
    let all = configurations(&[input.to_owned()], &sources.to_options())?;
    warn_of_missing(all.faults.iter().map(|(uri, why)| (uri, why)));
    let loaded = all.found.into_iter().flat_map(|one| one.loaded);
    Ok(loaded.map(|one| (one.uri, one.source)).collect())
}

/// [`read_one`] for a path.
pub(crate) fn read_one_path(input: &Path, sources: &SourceArgs) -> anyhow::Result<String> {
    let read = read_one(&input.to_string_lossy(), sources).map_err(anyhow::Error::msg)?;
    Ok(read.1)
}
