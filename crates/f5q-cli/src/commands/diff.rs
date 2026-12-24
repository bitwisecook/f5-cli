// Copyright (C) 2026 James Deucker (bitwisecook) <https://github.com/bitwisecook>
// SPDX-License-Identifier: MIT

//! The `diff` verb — object-aware diff between two BIG-IP configs.
//!
//! Parses both configs with `bigip-conf`, groups objects by kind, and classifies
//! each full-path as added / removed / modified, comparing a fixed set of
//! "interesting" fields.
//!
//! Field values are read from each object's canonical JSON (`canon_fields`).
//! Object-list fields (pool `members`, data-group `records`) are formatted
//! deterministically, so change *detection* is correct even where their display
//! form differs.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;

use bigip_conf::canonical::Canon;
use bigip_conf::hide::{HIDDEN, secrets_in_block};
use bigip_conf::model::BigipGenericObject;
use bigip_conf::parser::{BigipConfig, parse_bigip_conf};
use serde::Serialize;
use serde_json::Value;

/// Fields compared inside a modified object.
const INTERESTING_FIELDS: &[&str] = &[
    "destination",
    "pool",
    "rules",
    "profiles",
    "persist",
    "snatpool",
    "source_address_translation",
    "members",
    "monitor",
    "load_balancing_mode",
    "address",
    "kind",
    "value_type",
    "records",
    "monitor_type",
    "persistence_type",
    "profile_type",
    "source",
];

/// `(module, object_type)` pairs with a specialised typed inventory, excluded
/// from the `generic` kind.
const SPECIALISED: &[(&str, &str)] = &[
    ("ltm", "virtual"),
    ("ltm", "pool"),
    ("ltm", "node"),
    ("ltm", "monitor"),
    ("ltm", "snatpool"),
    ("ltm", "persistence"),
    ("ltm", "rule"),
    ("ltm", "data-group"),
    ("ltm", "profile"),
];

/// Map a `Placed.table_name` to the diff "kind".
fn table_to_kind(table: &str) -> Option<&'static str> {
    match table {
        "virtual_servers" => Some("virtual"),
        "pools" => Some("pool"),
        "nodes" => Some("node"),
        "profiles" => Some("profile"),
        "monitors" => Some("monitor"),
        "data_groups" => Some("data-group"),
        "snat_pools" => Some("snatpool"),
        "persistence" => Some("persistence"),
        "rules" => Some("rule"),
        _ => None,
    }
}

/// `kind -> {full_path: canonical-fields}`.
type Inventories = BTreeMap<String, BTreeMap<String, Value>>;

/// The secrets of an object, `path of the field -> values`.
type ObjectSecrets = BTreeMap<String, Vec<String>>;

/// The secrets of each object by its diff kind, its tmsh kind and its path.
type Secrets = BTreeMap<(&'static str, String, String), ObjectSecrets>;

fn read_secrets(cfg: &BigipConfig) -> Secrets {
    let mut all = Secrets::new();
    for entry in &cfg.generic_objects {
        let (kind, object) = (kind_of(entry), &entry.1);
        let mut secrets = ObjectSecrets::new();
        for secret in secrets_in_block(&kind, &object.body) {
            if !matches!(secret.value.as_str(), "" | "none") {
                secrets.entry(secret.path).or_default().push(secret.value);
            }
        }
        all.insert((label_of(object), kind, object.identifier.clone()), secrets);
    }
    all
}

/// Whether a device or a redacted file hides one of the values.
fn is_hidden(values: Option<&Vec<String>>) -> bool {
    values.is_some_and(|values| {
        values.iter().any(|value| {
            ["<clear>", "<encrypted>", HIDDEN]
                .iter()
                .any(|mark| value.starts_with(mark))
        })
    })
}

/// The fields whose secret is not the same, and those that nothing can compare
/// because one side hides the value.
fn different_secrets(
    before: &ObjectSecrets,
    after: &ObjectSecrets,
    is_live: bool,
) -> (Vec<String>, Vec<String>) {
    let paths: BTreeSet<_> = before.keys().chain(after.keys()).collect();
    paths
        .into_iter()
        .filter(|path| is_live || before.get(*path) != after.get(*path))
        .cloned()
        .partition(|path| {
            let (one, other) = (before.get(path), after.get(path));
            let both = one.is_some() && other.is_some();
            !is_live && !(both && (is_hidden(one) || is_hidden(other)))
        })
}

/// One of the two configurations.
struct Side {
    text: String,
    config: BigipConfig,
    /// The kinds that a live device did not give. `None` for a file.
    unread: Option<Vec<String>>,
}

impl Side {
    fn read(path: &Path, sources: &crate::cli::SourceArgs) -> anyhow::Result<Self> {
        let (source, unread) = super::answer::read_side(path, sources)?;
        // Accept tmsh-script input as well as SCF so `tmsh create/modify` headers
        // compare against the same objects, not `tmsh`-module generics.
        let text = crate::commands::scf::to_scf(&source);
        let config = parse_bigip_conf(&text, "Common");
        Ok(Self {
            text,
            config,
            unread,
        })
    }

    /// Takes the objects out that the other side cannot have, because it is a
    /// live device and F5Q does not read their kind. Returns these kinds.
    fn keep_what_is_read(&mut self, other: &Self) -> BTreeSet<String> {
        let Some(unread) = &other.unread else {
            return BTreeSet::new();
        };
        let seen: HashSet<_> = other.config.generic_objects.iter().map(kind_of).collect();
        let is_read = |kind: &str| {
            let in_family = |family: &str| {
                kind.strip_prefix(family)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
            };
            seen.contains(kind)
                || f5q_query::projection::kinds().any(in_family)
                    && !unread.iter().any(|unread| in_family(unread))
        };
        let mut kinds = BTreeSet::new();
        let mut gone = HashSet::new();
        self.config.generic_objects.retain(|entry| {
            let kind = kind_of(entry);
            let keep = is_read(&kind);
            if !keep {
                gone.insert((label_of(&entry.1), entry.1.identifier.clone()));
                kinds.insert(kind);
            }
            keep
        });
        self.config.objects.retain(|placed| {
            let label = table_to_kind(placed.table_name).unwrap_or("generic");
            !gone.contains(&(label, placed.full_path.clone()))
        });
        kinds
    }

    fn inventories(&self) -> Inventories {
        let mut inventories = kind_inventories(&self.config);
        for object in inventories.values_mut().flat_map(BTreeMap::values_mut) {
            to_plain_text(object, &self.text);
        }
        inventories
    }
}

fn kind_of((_key, object): &(String, BigipGenericObject)) -> String {
    format!("{} {}", object.module, object.object_type)
}

/// The diff kind of an object.
fn label_of(object: &BigipGenericObject) -> &'static str {
    let family = object.object_type.split(' ').next().unwrap_or_default();
    SPECIALISED
        .iter()
        .find(|kind| **kind == (object.module.as_str(), family))
        .map_or("generic", |(_, family)| *family)
}

fn kind_inventories(cfg: &BigipConfig) -> Inventories {
    let mut inv: Inventories = BTreeMap::new();
    // All typed kinds are always present (possibly empty).
    for kind in [
        "virtual",
        "pool",
        "node",
        "profile",
        "monitor",
        "data-group",
        "snatpool",
        "persistence",
        "rule",
        "generic",
    ] {
        inv.insert(kind.to_owned(), BTreeMap::new());
    }

    for placed in &cfg.objects {
        if let Some(kind) = table_to_kind(placed.table_name) {
            inv.get_mut(kind)
                .unwrap()
                .insert(placed.full_path.clone(), placed.object.canon_fields());
        }
    }

    let specialised: HashSet<(&str, &str)> = SPECIALISED.iter().copied().collect();
    let generic = inv.get_mut("generic").unwrap();
    for (_key, obj) in &cfg.generic_objects {
        if specialised.contains(&(obj.module.as_str(), obj.object_type.as_str())) {
            continue;
        }
        generic.insert(obj.identifier.clone(), obj.canon_fields());
    }
    inv
}

#[derive(Serialize)]
struct FieldChange {
    field: &'static str,
    before: String,
    after: String,
}

#[derive(Serialize)]
struct ObjectChange {
    #[serde(rename = "fullPath")]
    full_path: String,
    kind: String,
    status: &'static str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    fields: Vec<FieldChange>,
    /// The names of the fields whose secret is not the same, without a value.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    secrets: Vec<String>,
}

#[derive(Serialize)]
struct Summary {
    added: usize,
    removed: usize,
    modified: usize,
}

#[derive(Serialize)]
struct DiffReport {
    added: Vec<ObjectChange>,
    removed: Vec<ObjectChange>,
    modified: Vec<ObjectChange>,
    summary: Summary,
}

/// `f5 diff` — object-aware diff between two configs.
pub fn run_diff(
    before_path: &Path,
    after_path: &Path,
    json: bool,
    output: Option<&Path>,
    sources: &crate::cli::SourceArgs,
) -> anyhow::Result<u8> {
    let mut before = Side::read(before_path, sources)?;
    let mut after = Side::read(after_path, sources)?;
    let mut unread_kinds = before.keep_what_is_read(&after);
    unread_kinds.extend(after.keep_what_is_read(&before));
    let is_live = before.unread.is_some() || after.unread.is_some();
    let (a_inv, b_inv) = (before.inventories(), after.inventories());
    let (a_secrets, b_secrets) = (read_secrets(&before.config), read_secrets(&after.config));

    let mut added: Vec<ObjectChange> = Vec::new();
    let mut removed: Vec<ObjectChange> = Vec::new();
    let mut modified: Vec<ObjectChange> = Vec::new();

    let mut kinds: BTreeSet<&String> = BTreeSet::new();
    kinds.extend(a_inv.keys());
    kinds.extend(b_inv.keys());

    let empty = BTreeMap::new();
    for kind in kinds {
        let a_kind = a_inv.get(kind).unwrap_or(&empty);
        let b_kind = b_inv.get(kind).unwrap_or(&empty);

        let mut b_only: Vec<&String> = b_kind.keys().filter(|p| !a_kind.contains_key(*p)).collect();
        b_only.sort();
        for path in b_only {
            added.push(ObjectChange {
                full_path: path.clone(),
                kind: kind.clone(),
                status: "added",
                fields: Vec::new(),
                secrets: Vec::new(),
            });
        }

        let mut a_only: Vec<&String> = a_kind.keys().filter(|p| !b_kind.contains_key(*p)).collect();
        a_only.sort();
        for path in a_only {
            removed.push(ObjectChange {
                full_path: path.clone(),
                kind: kind.clone(),
                status: "removed",
                fields: Vec::new(),
                secrets: Vec::new(),
            });
        }

        let mut common: Vec<&String> = a_kind.keys().filter(|p| b_kind.contains_key(*p)).collect();
        common.sort();
        for path in common {
            let fields = diff_object(&a_kind[path], &b_kind[path]);
            if !fields.is_empty() {
                modified.push(ObjectChange {
                    full_path: path.clone(),
                    kind: kind.clone(),
                    status: "modified",
                    fields,
                    secrets: Vec::new(),
                });
            }
        }
    }
    add_secrets(&mut modified, &a_secrets, &b_secrets, is_live);
    if !unread_kinds.is_empty() {
        eprintln!(
            "warning: not compared, because f5-query does not read these kinds from a device: {}",
            unread_kinds.into_iter().collect::<Vec<_>>().join(", ")
        );
    }
    modified.sort_by(|a, b| (&a.kind, &a.full_path).cmp(&(&b.kind, &b.full_path)));

    let report = DiffReport {
        summary: Summary {
            added: added.len(),
            removed: removed.len(),
            modified: modified.len(),
        },
        added,
        removed,
        modified,
    };

    let has_changes =
        !report.added.is_empty() || !report.removed.is_empty() || !report.modified.is_empty();

    let mut rendered = if json {
        tcl_cli_support::ensure_ascii(&serde_json::to_string_pretty(&report)?)
    } else {
        format_text(&report)
    };
    if !rendered.ends_with('\n') {
        rendered.push('\n');
    }

    let target = tcl_cli_support::OutputTarget::from_arg(output);
    tcl_cli_support::write_text_output(&target, &rendered)?;
    Ok(u8::from(has_changes))
}

/// Adds the secrets that are different, and warns of those that one side hides.
fn add_secrets(
    modified: &mut Vec<ObjectChange>,
    a_secrets: &Secrets,
    b_secrets: &Secrets,
    is_live: bool,
) {
    let mut hidden = Vec::new();
    for (key, before) in a_secrets {
        let Some(after) = b_secrets.get(key) else {
            continue;
        };
        let (kind, tmsh, path) = key;
        let full_path = if path.is_empty() { tmsh } else { path };
        let (secrets, unknown) = different_secrets(before, after, is_live);
        hidden.extend(unknown.iter().map(|field| format!("{full_path} {field}")));
        if secrets.is_empty() {
            continue;
        }
        let known = modified
            .iter_mut()
            .find(|change| change.kind == *kind && change.full_path == *full_path);
        if let Some(change) = known {
            change.secrets.extend(secrets);
        } else {
            modified.push(ObjectChange {
                full_path: full_path.clone(),
                kind: (*kind).to_owned(),
                status: "modified",
                fields: Vec::new(),
                secrets,
            });
        }
    }
    if !hidden.is_empty() {
        eprintln!(
            "warning: cannot compare these secrets, because one side hides them: {}",
            hidden.join(", ")
        );
    }
}

/// Puts the text in place of its position, because an object can be at another
/// position and still be the same. Takes the quotes of a word away, because they
/// are not part of it.
fn to_plain_text(value: &mut Value, text: &str) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(|item| to_plain_text(item, text)),
        Value::Object(fields) => {
            for (name, field) in fields {
                if name != "field_offsets" {
                    to_plain_text(field, text);
                    continue;
                }
                let offsets = field.get_mut("m").and_then(Value::as_object_mut);
                for offset in offsets.into_iter().flat_map(|all| all.values_mut()) {
                    let at = |end: usize| usize::try_from(offset["t"][end].as_u64()?).ok();
                    let found = at(0).zip(at(1)).and_then(|(from, to)| text.get(from..to));
                    if let Some(found) = found {
                        *offset = found.into();
                    }
                }
            }
        }
        Value::String(word) => {
            let inside = word
                .strip_prefix('"')
                .and_then(|rest| rest.strip_suffix('"'));
            if let Some(inside) = inside.filter(|inside| !inside.contains(['"', '\\'])) {
                *word = inside.to_owned();
            }
        }
        _ => {}
    }
}

/// Compare the interesting fields of two objects.
fn diff_object(before: &Value, after: &Value) -> Vec<FieldChange> {
    let mut changes = Vec::new();
    for &field in INTERESTING_FIELDS {
        let b = field_value(before, field);
        let a = field_value(after, field);
        if b != a {
            changes.push(FieldChange {
                field,
                before: b,
                after: a,
            });
        }
    }
    changes
}

/// Extract a field as a comparable string.
fn field_value(obj: &Value, field: &str) -> String {
    let Some(val) = obj.get(field) else {
        return String::new();
    };
    if val.is_null() {
        return String::new();
    }
    if field == "source" {
        return normalise_irule_source(val.as_str().unwrap_or(""));
    }
    if let Some(arr) = val.as_array() {
        let mut items: Vec<String> = arr.iter().map(py_str).collect();
        items.sort();
        return items.join(",");
    }
    py_str(val)
}

/// Best-effort string form of a JSON scalar/collection (object elements are
/// rendered approximately).
fn py_str(val: &Value) -> String {
    match val {
        Value::Null => "None".to_owned(),
        Value::Bool(true) => "True".to_owned(),
        Value::Bool(false) => "False".to_owned(),
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}

/// Strip comments and collapse whitespace.
fn normalise_irule_source(source: &str) -> String {
    let mut no_comments = String::with_capacity(source.len());
    for line in source.split_inclusive('\n') {
        let body = line.find('#').map_or(line, |idx| &line[..idx]);
        no_comments.push_str(body);
        if body.len() < line.len() && line.ends_with('\n') {
            no_comments.push('\n');
        }
    }
    no_comments.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Text report.
fn format_text(report: &DiffReport) -> String {
    let mut lines: Vec<String> = vec![format!(
        "diff: +{} added, -{} removed, ~{} modified",
        report.added.len(),
        report.removed.len(),
        report.modified.len()
    )];
    for c in &report.added {
        lines.push(format!("+ [{}] {}", c.kind, c.full_path));
    }
    for c in &report.removed {
        lines.push(format!("- [{}] {}", c.kind, c.full_path));
    }
    for c in &report.modified {
        lines.push(format!("~ [{}] {}", c.kind, c.full_path));
        for fc in &c.fields {
            lines.push(format!(
                "    {}: {} -> {}",
                fc.field,
                py_repr(&fc.before),
                py_repr(&fc.after)
            ));
        }
        for field in &c.secrets {
            lines.push(format!("    {field}: the secret is different"));
        }
    }
    lines.join("\n")
}

/// Render a string in repr form (single-quoted with escapes).
fn py_repr(s: &str) -> String {
    use std::fmt::Write as _;
    let use_double = s.contains('\'') && !s.contains('"');
    let quote = if use_double { '"' } else { '\'' };
    let mut out = String::with_capacity(s.len() + 2);
    out.push(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\x{:02x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}
