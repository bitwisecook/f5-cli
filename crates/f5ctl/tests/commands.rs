// SPDX-License-Identifier: MIT

use std::{path::Path, process::Command};

use serde_json::Value;

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_f5ctl"))
}

fn run(command: &mut Command) -> Value {
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    serde_json::from_slice(&output.stdout).unwrap()
}

fn fixture(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.deps/tcl-lsp/rust/.deps/bigip-control-rs/fixtures")
        .join(name)
}

#[test]
fn parses_values_for_shell_pipelines() {
    let endpoint = run(cli().args(["endpoint", "/Common/App/[2001:db8::1%0]:any"]));
    assert_eq!(endpoint["family"], 6);
    assert_eq!(endpoint["route_domain"], 0);
    assert_eq!(endpoint["port"], 0);
    let monitor = run(cli().args([
        "monitor-policy",
        "min 1 of { /Common/Checkout/tcp /Common/https }",
    ]));
    assert_eq!(monitor["mode"], "at_least");
}

#[test]
fn reads_a_named_object_from_a_saved_configuration() {
    let result = run(cli()
        .args(["archive-read", "scf"])
        .arg(fixture("archive-objects.scf"))
        .args([
            "ltm/virtual",
            "/Tenant/App/checkout",
            "default-pool.monitor",
        ]));
    assert_eq!(result["requested"]["presence"], "present");
    assert_eq!(result["view"]["authority"], "archive");
    assert!(result["view"]["objects"].as_array().unwrap().len() >= 2);
}

#[test]
fn rehearses_a_saved_fixture() {
    let result = run(cli()
        .arg("rehearse")
        .arg(fixture("estate/checkout-rehearsal.json")));
    assert!(result.is_object());
}

#[test]
fn separates_usage_and_operation_failures_from_json_results() {
    for (arguments, code) in [(["endpoint", ""], 1), (["unknown", "/Common/a"], 2)] {
        let output = cli().args(arguments).output().unwrap();
        assert_eq!(output.status.code(), Some(code));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}
