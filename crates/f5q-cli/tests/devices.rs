// Copyright (C) 2026 James Deucker (bitwisecook) <https://github.com/bitwisecook>
// SPDX-License-Identifier: MIT

//! Every command that reads a configuration reads a device and an estate too.
//! The saved configuration of the device gives the expected answers.

use std::path::PathBuf;
use std::process::Command;

use f5q_fixture::{
    CHECKOUT, CHECKOUT_REST, PASSPHRASE, PASSWORD, USER, checkout_ucs, closed_port, encrypted_ucs,
    https, ssh,
};
use serde_json::Value;

struct Estate {
    directory: PathBuf,
    _rest: https::Endpoint,
    _tmsh: ssh::Endpoint,
}

struct Run {
    stdout: String,
    stderr: String,
    code: i32,
}

impl Estate {
    /// `lb-a` over REST, `lb-b` over tmsh, and `lb-c` as an archive.
    fn start(name: &str, more: &str) -> Self {
        let directory = std::env::temp_dir().join(format!("f5q-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let (rest, tmsh) = (
            https::Endpoint::start(CHECKOUT_REST),
            ssh::Endpoint::start(),
        );
        let text = format!(
            "device lb-a -address 127.0.0.1 -labels {{user {USER} connect rest port {}}}\n\
             device lb-b -address 127.0.0.1 -labels {{user {USER} connect tmsh ssh-port {}}}\n\
             device lb-c -labels {{archive lb-c.ucs}}\n{more}",
            rest.port, tmsh.port,
        );
        std::fs::write(directory.join("shops.tcl"), text).unwrap();
        std::fs::write(directory.join("lb-c.ucs"), checkout_ucs()).unwrap();
        std::fs::write(directory.join("bigip.conf"), CHECKOUT).unwrap();
        Self {
            directory,
            _rest: rest,
            _tmsh: tmsh,
        }
    }

    fn run(&self, args: &[&str]) -> Run {
        let output = Command::new(env!("CARGO_BIN_EXE_f5-query"))
            .args(args)
            .args(["--insecure", "--no-prompt"])
            .current_dir(&self.directory)
            .env("F5_PASSWORD", PASSWORD)
            .env("XDG_CONFIG_HOME", &self.directory)
            .output()
            .unwrap();
        Run {
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
            code: output.status.code().unwrap(),
        }
    }

    fn json(&self, args: &[&str]) -> Value {
        let run = self.run(args);
        serde_json::from_str(&run.stdout)
            .unwrap_or_else(|error| panic!("{args:?}: {error}: {}{}", run.stdout, run.stderr))
    }
}

impl Drop for Estate {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

/// The names in `/Shop` under a key, whatever their place. The devices have
/// more objects in `/Common` than the saved configuration.
fn names(value: &Value, key: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack = vec![value];
    while let Some(value) = stack.pop() {
        match value {
            Value::Array(items) => stack.extend(items),
            Value::Object(fields) => {
                let name = fields.get(key).and_then(Value::as_str);
                found.extend(
                    name.filter(|name| name.contains("/Shop/"))
                        .map(str::to_owned),
                );
                stack.extend(fields.values());
            }
            _ => {}
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

#[test]
fn each_device_answers_as_its_saved_configuration() {
    let estate = Estate::start("verbs", "");
    for (args, key) in [
        (&["stats", "--json"][..], "identifier"),
        (&["grep", "--json", "/Shop/green"], "fullPath"),
        (&["graph", "--format", "json"], "identifier"),
        (
            &["explain", "--json", "virtual", "/Shop/checkout"],
            "target",
        ),
    ] {
        let expected = names(&estate.json(&[args, &["bigip.conf"]].concat()), key);
        assert!(!expected.is_empty(), "{args:?}");
        let answers = estate.json(&[args, &["estate:shops.tcl"]].concat());
        let answers = answers.as_array().unwrap();
        let uris: Vec<_> = answers.iter().map(|answer| &answer["uri"]).collect();
        assert_eq!(uris, ["bigip://lb-a", "bigip://lb-b", "bigip://lb-c"]);
        for answer in answers {
            let uri = &answer["uri"];
            assert_eq!(names(&answer["answer"], key), expected, "{args:?} {uri}");
        }
    }
}

/// The REST device has a fault in a persistence kind, and such a profile can
/// use an iRule or a pool.
#[test]
fn a_cleanup_needs_every_kind_that_can_use_a_candidate() {
    let estate = Estate::start("cleanup", "");
    let args = ["cleanup", "--json", "--no-keep-common", "estate:shops.tcl"];
    let answers = estate.json(&args);
    let answer = |place: usize| &answers[place]["answer"];
    assert_eq!(answer(0)["candidates"], serde_json::json!([]), "{answers}");
    assert_eq!(answer(1)["candidates"], serde_json::json!([]), "{answers}");
    assert_eq!(answers[2]["uri"], "bigip://lb-a");
    let why = answers[2]["error"].as_str().unwrap();
    assert!(why.contains("ltm persistence universal"), "{why}");
    let run = estate.run(&["cleanup", "estate:shops.tcl#lb-a"]);
    assert_eq!((run.code, run.stdout.as_str()), (2, ""), "{}", run.stderr);
}

/// A pool that only moved in the file is the same pool.
#[test]
fn a_diff_shows_objects_and_not_positions() {
    let estate = Estate::start("moved", "");
    let moved = format!("ltm pool /Shop/first {{ }}\n{CHECKOUT}");
    let moved = moved.replace("priority-group 10", "priority-group 20");
    std::fs::write(estate.directory.join("moved.conf"), moved).unwrap();
    let diff = estate.json(&["diff", "--json", "bigip.conf", "moved.conf"]);
    assert_eq!(names(&diff["added"], "fullPath"), ["/Shop/first"]);
    assert_eq!(names(&diff["modified"], "fullPath"), ["/Shop/blue"]);
}

#[test]
fn a_name_chooses_one_device_of_an_estate() {
    let estate = Estate::start("one", "");
    for name in ["lb-a", "lb-b", "lb-c"] {
        let input = format!("estate:shops.tcl#{name}");
        let diff = estate.json(&["diff", "--json", "bigip.conf", &input]);
        for change in ["added", "removed", "modified"] {
            assert_eq!(names(&diff[change], "fullPath"), [""; 0], "{name}: {diff}");
        }
    }
    let run = estate.run(&["diff", "bigip.conf", "estate:shops.tcl"]);
    assert_eq!(run.code, 2, "{}", run.stdout);
    assert!(run.stderr.contains("Add #NAME"), "{}", run.stderr);
    let run = estate.run(&["stats", "estate:shops.tcl#lb-x"]);
    assert!(
        run.stderr.contains("no BIG-IP device lb-x"),
        "{}",
        run.stderr
    );
}

#[test]
fn a_device_that_does_not_answer_is_named() {
    let more = format!(
        "device lb-d -address 127.0.0.1 -labels {{user {USER} connect rest port {}}}\n",
        closed_port()
    );
    let estate = Estate::start("fault", &more);
    let run = estate.run(&["stats", "estate:shops.tcl"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stdout.starts_with("# bigip://lb-a\n"), "{}", run.stdout);
    assert!(
        run.stdout.contains("# bigip://lb-d: not read: "),
        "{}",
        run.stdout
    );
    assert!(
        run.stderr.contains("bigip://lb-d is not in the answer"),
        "{}",
        run.stderr
    );
    let last = "warning: the answer is not complete: 1 device is missing\n";
    assert!(run.stderr.ends_with(last), "{}", run.stderr);
    let answers = estate.json(&["stats", "--json", "estate:shops.tcl"]);
    assert!(answers[3]["error"].is_string(), "{answers}");
}

#[test]
fn the_rules_of_each_device_can_be_extracted_and_checked() {
    let estate = Estate::start("rules", "");
    let run = estate.run(&["irule", "extract", "estate:shops.tcl#lb-a", "rules"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        std::fs::read_dir(estate.directory.join("rules"))
            .unwrap()
            .count(),
        1
    );
    let run = estate.run(&["irule", "lint", "--json", "estate:shops.tcl"]);
    assert!(run.code <= 1, "{}", run.stderr);
    let run = estate.run(&["convert", "scf2as3", "estate:shops.tcl#lb-b"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
}

/// A command that logs in to one device takes its address, user and ports
/// from the estate.
#[test]
fn a_device_command_takes_its_device_from_the_estate() {
    let estate = Estate::start("reach", "");
    let pulled = estate.run(&[
        "pull",
        "pool",
        "/Shop/green",
        "--host",
        "estate:shops.tcl#lb-a",
    ]);
    assert_eq!(pulled.code, 0, "{}", pulled.stderr);
    assert!(
        pulled.stdout.contains("ltm pool /Shop/green"),
        "{}",
        pulled.stdout
    );
    let tmsh = ["--host", "estate:shops.tcl#lb-b"];
    let field = ["--via", "ssh", "--field", "monitor_policy"];
    let read = estate.run(&[&["tmsh-read", "pool", "/Shop/blue"], &field[..], &tmsh].concat());
    assert!(read.stdout.contains("checkout_http"), "{}", read.stderr);
    let fetched = estate.run(&[&["fetch", "--transport", "ssh", "-o", "-"], &tmsh[..]].concat());
    assert_eq!(fetched.stdout, CHECKOUT, "{}", fetched.stderr);

    for (host, problem) in [
        ("estate:shops.tcl", "Add #NAME"),
        ("estate:shops.tcl#lb-c", "this is an archive"),
        ("estate:shops.tcl#lb-z", "no BIG-IP device lb-z"),
    ] {
        let run = estate.run(&["pull", "pool", "/Shop/green", "--host", host]);
        assert_eq!((run.code, run.stdout.as_str()), (2, ""));
        assert!(run.stderr.contains(problem), "{}", run.stderr);
    }
}

/// A capture is explained with the configuration of every device and archive.
#[test]
fn a_capture_is_explained_by_an_estate() {
    let estate = Estate::start("capture", "device lb-d -labels {archive flow.conf}\n");
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    for (from, to) in [("matched.conf", "flow.conf"), ("matched.pcap", "flow.pcap")] {
        let from = fixtures.join(format!("explain-flow-{from}"));
        std::fs::copy(from, estate.directory.join(to)).unwrap();
    }
    let file = estate.run(&["explain-flow", "flow.pcap", "flow.conf"]);
    assert_eq!(file.code, 0, "{}", file.stderr);
    let all = estate.run(&["explain-flow", "flow.pcap", "estate:shops.tcl"]);
    assert_eq!((all.code, all.stdout), (0, file.stdout), "{}", all.stderr);
    let one = estate.run(&["explain-flow", "flow.pcap", "estate:shops.tcl#lb-a"]);
    assert_eq!(one.code, 1, "{}{}", one.stdout, one.stderr);
}

/// The names for a capture come from every device and archive.
#[test]
fn a_capture_gets_its_names_from_an_estate() {
    let estate = Estate::start("names", "");
    let names = |config: &str| {
        let run = estate.run(&["enrich-pcapng", "--dry-run", "-c", config, "in", "out"]);
        assert_eq!(run.code, 0, "{}", run.stderr);
        run.stdout
    };
    let file = names("bigip.conf");
    assert!(!file.is_empty());
    assert_eq!(names("lb-c.ucs"), file);
    assert_eq!(names("estate:shops.tcl#lb-c"), file);
    for device in ["lb-a", "lb-b"] {
        assert_eq!(names(&format!("estate:shops.tcl#{device}")), file);
    }
    let run = estate.run(&["enrich-wireshark", "-c", "estate:shops.tcl", "profile"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(estate.directory.join("profile/hosts").is_file());
}

/// An archive was split as if its bytes were text.
#[test]
fn an_archive_splits_as_its_configuration() {
    let estate = Estate::start("split", "");
    let split = |input: &str, output: &str| {
        let run = estate.run(&["split", input, output]);
        assert_eq!(run.code, 0, "{}", run.stderr);
        std::fs::read_to_string(estate.directory.join(output).join("Shop.conf")).unwrap()
    };
    assert_eq!(split("lb-c.ucs", "archive"), split("bigip.conf", "file"));
}

/// The example in the manual runs without a device.
#[test]
fn the_estate_example_reads_a_saved_configuration() {
    let script = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/read-an-estate.sh"
    );
    let output = Command::new("bash")
        .arg(script)
        .env("F5_QUERY", env!("CARGO_BIN_EXE_f5-query"))
        .output()
        .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "{text}");
    for expected in [
        "bigip://lb-saved\t/Shop/checkout\t",
        "[ltm_rule] /Shop/route",
    ] {
        assert!(text.contains(expected), "{expected}: {text}");
    }
}

#[test]
fn a_supplied_profile_is_not_reported_as_missing() {
    let estate = Estate::start("supplied", "");
    for input in [
        "bigip.conf",
        "estate:shops.tcl#lb-a",
        "estate:shops.tcl#lb-b",
    ] {
        let run = estate.run(&["explain", "virtual", "/Shop/checkout", input]);
        assert!(
            run.stdout.contains("/Common/tcp (supplied by BIG-IP)"),
            "{input}: {}",
            run.stdout
        );
    }
    let text = "ltm virtual /Shop/a {\n    profiles {\n        /Shop/gone { }\n    }\n}\n";
    std::fs::write(estate.directory.join("gone.conf"), text).unwrap();
    let run = estate.run(&["explain", "virtual", "/Shop/a", "gone.conf"]);
    assert!(
        run.stdout.contains("/Shop/gone (unresolved)"),
        "{}",
        run.stdout
    );
}

/// The passphrase comes from the variable that the user names, and without one
/// the command names the default variable.
#[test]
fn an_encrypted_archive_needs_its_passphrase() {
    let estate = Estate::start("encrypted", "device lb-e -labels {archive secret.ucs}\n");
    std::fs::write(estate.directory.join("secret.ucs"), encrypted_ucs()).unwrap();
    let run = |variable: Option<&str>, input: &str| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_f5-query"));
        command.args(["stats", input, "--no-passphrase-prompt"]);
        if let Some(variable) = variable {
            command.args(["--passphrase-env", variable]);
        }
        command
            .current_dir(&estate.directory)
            .env_remove("F5_UCS_PASSPHRASE")
            .env("SHOP_PASSPHRASE", PASSPHRASE)
            .output()
            .unwrap()
    };
    for input in ["secret.ucs", "estate:shops.tcl#lb-e"] {
        let output = run(Some("SHOP_PASSPHRASE"), input);
        assert!(output.status.success(), "{input}: {output:?}");
        assert!(String::from_utf8_lossy(&output.stdout).contains("objects: "));
        let output = run(None, input);
        assert!(!output.status.success(), "{input}");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(error.contains("F5_UCS_PASSPHRASE"), "{input}: {error}");
    }
}

#[test]
fn cleanup_keeps_settings_and_the_records_of_the_control_sdk() {
    let estate = Estate::start("cleanup", "");
    let text = "ltm data-group internal /Shop/bigip_gen_shop { type string }\n\
                ltm data-group internal /Shop/bigip_fence_shop { type string }\n\
                ltm data-group internal /Shop/unused { type string }\n\
                ltm persistence global-settings { }\n\
                ltm default-node-monitor { rule none }\n";
    std::fs::write(estate.directory.join("records.conf"), text).unwrap();
    let run = estate.run(&["cleanup", "records.conf"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(run.stdout.contains("/Shop/unused"), "{}", run.stdout);
    for kept in [
        "bigip_gen_",
        "bigip_fence_",
        "global-settings",
        "default-node-monitor",
    ] {
        assert!(!run.stdout.contains(kept), "{kept}: {}", run.stdout);
    }
}

#[test]
fn a_redacted_file_has_no_secret() {
    let estate = Estate::start("redact", "");
    let text = "ltm auth ldap /Shop/a {\n    bind-pw marked-1\n}\n\
                ltm persistence cookie /Shop/b {\n    cookie-key marked-2\n}\n\
                net ipsec ike-peer /Shop/c {\n    preshared-key-encrypted marked-3\n}\n\
                sys snmp {\n    communities {\n        /Common/d {\n            \
                community-name marked-4\n        }\n    }\n}\n";
    std::fs::write(estate.directory.join("secrets.conf"), text).unwrap();
    let run = estate.run(&["redact", "secrets.conf"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(
        run.stdout.matches("<REDACTED>").count(),
        4,
        "{}",
        run.stdout
    );
    assert!(!run.stdout.contains("marked"), "{}", run.stdout);
}

/// One quotation mark alone in code joined the objects after it, and their
/// secrets stayed in the output.
#[test]
fn a_redacted_file_has_no_secret_after_a_quotation_mark_alone() {
    let estate = Estate::start("quote", "");
    let rule = |name: &str| {
        format!("ltm rule /Shop/{name} {{\nwhen RULE_INIT {{\n    # a \" here\n}}\n}}\n")
    };
    let user = "auth user shop {\n    encrypted-password marked\n}\n";
    // The description looks like the end of the monitor and a new object.
    let text = "ltm monitor https /Shop/m {\n    description \"a\n}\nltm pool /Shop/x { }\n\"\n    \
                password marked\n}\n";
    for (name, text) in [
        ("end.conf", [&rule("a"), user].concat()),
        ("two.conf", [&rule("a"), user, &rule("b"), user].concat()),
        ("last.conf", [user, &rule("a")].concat()),
        ("text.conf", [text, user].concat()),
    ] {
        std::fs::write(estate.directory.join(name), text).unwrap();
        let run = estate.run(&["redact", name]);
        assert_eq!(run.code, 0, "{name}: {}", run.stderr);
        assert!(run.stdout.contains("<REDACTED>"), "{name}");
        assert!(!run.stdout.contains("marked"), "{name}: {}", run.stdout);
    }
}

#[test]
fn a_diff_says_that_it_does_not_compare_every_setting() {
    let estate = Estate::start("note", "");
    for (name, address) in [("a.conf", "192.0.2.1/24"), ("b.conf", "192.0.2.9/24")] {
        let text = format!("net self /Common/s {{\n    address {address}\n}}\n");
        std::fs::write(estate.directory.join(name), text).unwrap();
    }
    let run = estate.run(&["diff", "a.conf", "b.conf"]);
    assert!(run.stdout.contains("does not compare every setting"));
    let json = estate.json(&["diff", "--json", "a.conf", "b.conf"]);
    let note = json["note"].as_str().unwrap();
    assert!(note.contains("does not compare every setting"));
}

#[test]
fn a_diff_names_a_different_secret_without_its_value() {
    let estate = Estate::start("secret", "");
    let text = |password: &str| {
        format!(
            "ltm monitor https /Shop/m {{\n    interval 5\n    password {password}\n}}\n\
             sys snmp {{\n    communities {{\n        /Common/c {{\n            \
             community-name {password}\n        }}\n    }}\n}}\n"
        )
    };
    for (name, password) in [
        ("a.conf", "marked-1"),
        ("b.conf", "marked-2"),
        ("c.conf", "<REDACTED>"),
    ] {
        std::fs::write(estate.directory.join(name), text(password)).unwrap();
    }
    let run = estate.run(&["diff", "a.conf", "b.conf"]);
    assert_eq!(run.code, 1, "{}", run.stderr);
    assert!(
        run.stdout
            .contains("[monitor] /Shop/m\n    password: the secret is different"),
        "{}",
        run.stdout
    );
    assert!(
        run.stdout
            .contains("community-name: the secret is different"),
        "{}",
        run.stdout
    );
    let json = estate.run(&["diff", "--json", "a.conf", "b.conf"]);
    assert!(json.stdout.contains("\"password\""), "{}", json.stdout);
    for output in [run.stdout, json.stdout] {
        assert!(!output.contains("marked"), "{output}");
    }
    for same in ["a.conf", "c.conf"] {
        assert_eq!(estate.run(&["diff", "a.conf", same]).code, 0, "{same}");
    }
}

#[test]
fn the_json_of_a_device_hides_its_secrets() {
    let mut replies: Value = serde_json::from_str(CHECKOUT_REST).unwrap();
    replies["ltm/monitor/http"] = serde_json::json!([{
        "name": "m", "partition": "Shop", "fullPath": "/Shop/m",
        "username": "probe", "password": "marked-1", "apiKey": "marked-2",
    }]);
    let device = https::Endpoint::start(&replies.to_string());
    let run = |more: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_f5-query"))
            .args(["pull", "monitor-http", "/Shop/m", "--json", "--no-prompt"])
            .args(["--host", "127.0.0.1", "--user", USER])
            .args(["--port", &device.port.to_string()])
            .args(more)
            .env("F5_PASSWORD", PASSWORD)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).unwrap()
    };
    let hidden = run(&[]);
    assert!(
        hidden.contains("probe") && hidden.contains("<REDACTED>"),
        "{hidden}"
    );
    assert!(!hidden.contains("marked"), "{hidden}");
    assert!(run(&["--show-secrets"]).contains("marked-1"));
}

#[test]
fn a_device_is_the_same_as_its_own_file() {
    let mut replies: Value = serde_json::from_str(CHECKOUT_REST).unwrap();
    replies["ltm/monitor/http"] = serde_json::json!([{
        "name": "m", "partition": "Shop", "fullPath": "/Shop/m",
        "defaultsFrom": "/Common/http", "destination": "*:*",
    }, {
        "name": "n", "partition": "Shop", "fullPath": "/Shop/n",
        "defaultsFrom": "/Common/http", "destination": "*:*", "password": "$M$aa$marked",
    }]);
    replies["ltm/persistence/universal"] = serde_json::json!([]);
    replies["auth/partition"] = serde_json::json!([{ "name": "Common", "fullPath": "Common" }]);
    replies["ltm/profile/tcp"] = serde_json::json!([{
        "name": "s3-tcp", "partition": "Common", "fullPath": "/Common/s3-tcp",
        "defaultsFrom": "/Common/tcp",
    }]);
    let device = https::Endpoint::start(&replies.to_string());
    let estate = Estate::start(
        "own",
        &format!(
            "device lb-m -address 127.0.0.1 -labels {{user {USER} connect rest port {}}}\n",
            device.port
        ),
    );
    let monitor = |name: &str| {
        format!(
            "ltm monitor http /Shop/{name} {{\n    defaults-from /Common/http\n    \
             destination *:*\n    password $M$bb$marked\n}}\n"
        )
    };
    let text = |more: &str| {
        let own = [CHECKOUT, &monitor("m"), &monitor("n"), more].concat();
        own + "sys file ssl-crl /Shop/crl { }\nauth user root {\n    shell bash\n}\n"
    };
    std::fs::write(estate.directory.join("own.conf"), text("")).unwrap();
    for (one, other) in [
        ("own.conf", "estate:shops.tcl#lb-m"),
        ("estate:shops.tcl#lb-m", "own.conf"),
    ] {
        let run = estate.run(&["diff", one, other]);
        assert!(!run.stdout.contains("/Shop/m"), "{}", run.stdout);
        assert!(!run.stdout.contains("/Shop/n"), "{}", run.stdout);
        assert!(!run.stdout.contains("/Shop/crl"), "{}", run.stdout);
        assert!(!run.stdout.contains("root"), "{}", run.stdout);
        assert!(!run.stdout.contains("[auth partition]"), "{}", run.stdout);
        assert!(!run.stdout.contains("s3-tcp"), "{}", run.stdout);
        assert!(
            run.stderr.contains("cannot compare these secrets"),
            "{}",
            run.stderr
        );
        assert!(
            run.stderr.contains("/Shop/m password, /Shop/n password"),
            "{}",
            run.stderr
        );
        assert!(run.stderr.contains("sys file ssl-crl"), "{}", run.stderr);
        assert!(![run.stdout, run.stderr].concat().contains("marked"));
    }
    let run = estate.run(&["cleanup", "--no-keep-common", "estate:shops.tcl#lb-m"]);
    assert!(run.stdout.contains("/Shop/m"), "{}", run.stderr);
    assert!(!run.stdout.contains("s3-tcp"), "{}", run.stdout);
    let as3 = "ltm data-group internal /Common/appsvcs/dataStore {\n    type string\n}\n\
               ltm data-group internal /Common/mine {\n    type string\n}\n\
               auth partition Sales {\n    description \"Updated by AS3 at noon\"\n}\n\
               ltm pool /Sales/app/web { }\n";
    std::fs::write(estate.directory.join("as3.conf"), as3).unwrap();
    let run = estate.run(&["cleanup", "--no-keep-common", "as3.conf"]);
    assert!(run.stdout.contains("/Common/mine"), "{}", run.stderr);
    assert!(!run.stdout.contains("dataStore") && !run.stdout.contains("/Sales/"));
    assert!(run.stderr.contains("AS3 manages /Sales/"), "{}", run.stderr);
    std::fs::write(estate.directory.join("more.conf"), text(&monitor("gone"))).unwrap();
    let run = estate.run(&["diff", "more.conf", "estate:shops.tcl#lb-m"]);
    assert!(
        run.stdout.contains("- [monitor] /Shop/gone"),
        "{}",
        run.stdout
    );
}
