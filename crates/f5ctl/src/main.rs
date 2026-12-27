// SPDX-License-Identifier: MIT

//! Shell commands over the in-process BIG-IP SDK.

use std::{
    env,
    error::Error,
    ffi::{OsStr, OsString},
    fs::File,
    io::{self, Read as _, Write as _},
    path::Path,
    process::ExitCode,
};

use bigip_control::{
    Call, ObjectRef, Presence, Read,
    blocking::{Adaptor, Device, Driver, Providers},
    driver::archive::{ArchiveDriver, parse_format},
    transport::Connection,
};
use bigip_control_protocol::{MAX_REQUEST_BYTES, invoke_value, model::ViewMessage};
use serde_json::{Value, json};

mod management;
use management::Journal;

const HELP: &str = "Usage: f5ctl <command> [arguments]

  endpoint DESTINATION                   Parse a BIG-IP destination
  monitor-policy EXPRESSION              Parse a pool monitor policy
  archive-read FORMAT FILE KIND NAME [LINK ...]
                                         Read a named object and follow links
  rehearse FILE                          Rehearse a deployment on fixtures
  read KIND NAME [LINK ...]              Read a device over HTTPS
  plan-pool-description REQUEST_ID NAME DESCRIPTION
                                         Store a checked change preview
  apply PREVIEW                          Submit a stored preview and get its outcome
  run-status REQUEST_ID                  Read the status of an admitted run
  resume REQUEST_ID                      Resolve an existing run by its request ID
  --help                                 Show this help
  --version                              Show the CLI version

Archive formats: scf, ucs, qkview. Quote names or paths that contain spaces.
Commands report JSON on stdout and errors on stderr.";

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let Some((command, parameters)) = args.split_first() else {
        return usage();
    };
    let result = match (command.to_str(), parameters) {
        (Some("help" | "--help" | "-h"), []) => {
            println!("{HELP}");
            return ExitCode::SUCCESS;
        }
        (Some("--version" | "-V"), []) => {
            println!("f5ctl {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        (Some("endpoint"), [destination]) => parse("endpoint_parse", destination),
        (Some("monitor-policy"), [expression]) => parse("monitor_policy", expression),
        (Some("archive-read"), [format, file, kind, name, links @ ..]) => {
            archive_read(format, Path::new(file), kind, name, links)
        }
        (Some("rehearse"), [file]) => rehearse(Path::new(file)),
        (Some("read"), [kind, name, links @ ..]) => live_read(kind, name, links),
        (Some("plan-pool-description"), [request_id, name, description]) => {
            plan_pool_description(request_id, name, description)
        }
        (Some("apply"), [file]) => apply(Path::new(file)),
        (Some("run-status"), [request_id]) => run_status(request_id),
        (Some("resume"), [request_id]) => resume(request_id),
        _ => return usage(),
    };
    if let Err(error) = result.and_then(|document| write_json(&document)) {
        eprintln!("f5ctl: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn usage() -> ExitCode {
    eprintln!("{HELP}");
    ExitCode::from(2)
}

fn text<'a>(argument: &'a OsStr, label: &str) -> Result<&'a str, Box<dyn Error>> {
    argument
        .to_str()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("{label} must contain UTF-8 text").into())
}

fn parse(operation: &str, value: &OsStr) -> Result<Value, Box<dyn Error>> {
    Ok(invoke_value(operation, json!(text(value, "input")?))?)
}

fn archive_read(
    format: &OsStr,
    file: &Path,
    kind: &OsStr,
    name: &OsStr,
    links: &[OsString],
) -> Result<Value, Box<dyn Error>> {
    let format = parse_format(text(format, "archive format")?)?;
    let kind = text(kind, "catalogue kind")?;
    let name = object_name(name)?;
    let source = ArchiveDriver::new(Connection::file(file));
    let driver = Driver::archive(&source, Some(format), None);
    let adaptor = Adaptor::open([("archive", driver)], Providers::in_memory())?;
    read_object(&adaptor.device("archive")?, &Call::new(), kind, name, links)
}

fn object_name(name: &OsStr) -> Result<&str, Box<dyn Error>> {
    let value = text(name, "object name")?;
    if !value.starts_with('/') || value.ends_with('/') {
        return Err("give the full object name, such as /Common/checkout".into());
    }
    Ok(value)
}

fn read_object(
    device: &Device,
    call: &Call,
    kind: &str,
    name: &str,
    links: &[OsString],
) -> Result<Value, Box<dyn Error>> {
    let key = ObjectRef::new(kind, name);
    let mut read = Read::key(key.clone());
    for link in links {
        read = read.follow(text(link, "link path")?);
    }
    let view = device.load(call, read)?;
    let presence = match view
        .observation(&key)
        .map(|observation| &observation.presence)
    {
        Some(Presence::Present) => "present",
        Some(Presence::Absent) => "absent",
        Some(Presence::Unknown(_)) | None => "unknown",
    };
    Ok(json!({
        "requested": {"kind": kind, "name": name, "presence": presence},
        "view": ViewMessage::new(&view),
    }))
}

fn read_json(file: &Path) -> Result<Value, Box<dyn Error>> {
    let mut bytes = Vec::new();
    File::open(file)?
        .take(u64::try_from(MAX_REQUEST_BYTES)? + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_REQUEST_BYTES {
        return Err("the JSON input exceeds 16 MiB".into());
    }
    Ok(serde_json::from_slice(&bytes)?)
}

fn rehearse(file: &Path) -> Result<Value, Box<dyn Error>> {
    Ok(invoke_value("estate_rehearse", read_json(file)?)?)
}

fn live_read(kind: &OsStr, name: &OsStr, links: &[OsString]) -> Result<Value, Box<dyn Error>> {
    management::read_live(text(kind, "catalogue kind")?, object_name(name)?, links)
}

fn plan_pool_description(
    request_id: &OsStr,
    name: &OsStr,
    description: &OsStr,
) -> Result<Value, Box<dyn Error>> {
    let request_id = text(request_id, "request ID")?;
    let name = object_name(name)?;
    let description = description
        .to_str()
        .ok_or("the description must be UTF-8")?;
    management::with_adaptor(Journal::Memory, |adaptor, host, call| {
        management::plan_pool_description(
            &adaptor.device(host)?,
            call,
            request_id,
            name,
            description,
        )
    })
}

fn apply(file: &Path) -> Result<Value, Box<dyn Error>> {
    let stored = read_json(file)?;
    management::with_adaptor(Journal::Required, |adaptor, host, call| {
        management::apply(&adaptor.device(host)?, call, &stored)
    })
}

fn run_status(request_id: &OsStr) -> Result<Value, Box<dyn Error>> {
    let request_id = text(request_id, "request ID")?;
    management::with_adaptor(Journal::Required, |adaptor, _, _| {
        management::status(&adaptor.run_for_request(request_id)?)
    })
}

fn resume(request_id: &OsStr) -> Result<Value, Box<dyn Error>> {
    let request_id = text(request_id, "request ID")?;
    management::with_adaptor(Journal::Required, |adaptor, _, call| {
        management::outcome(&adaptor.run_for_request(request_id)?, call)
    })
}

fn write_json(document: &Value) -> Result<(), Box<dyn Error>> {
    let mut stream = io::stdout().lock();
    serde_json::to_writer(&mut stream, document)?;
    stream.write_all(b"\n")?;
    stream.flush()?;
    Ok(())
}
