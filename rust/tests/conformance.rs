//! Runs the repo's conformance cases, each a folder whose `expected.json` states
//! what its input reads to:
//!
//! - `conformance/definitions/`: a `yaml-dsl.yml`, to its DSLs or its problems;
//! - `conformance/yaml/`: an `input.yml`, read with the tag keys of an optional
//!   `tag-keys.json`, to its node tree or its problem;
//! - `conformance/schema/`: a `document.yml` validated against a `schema.json`, read
//!   by the DSL `validator` block of an optional `validator.json`, each value at a
//!   pointer of an optional `unknown-values.json` read as a reference, each entry
//!   at a pointer of an optional `deferred-keys.json` keyed by a deferred key,
//!   each map at a pointer of an optional `merge-calls.json` read as a call of
//!   the macro it names, its content not known, against the schema node an optional
//!   `fragment.json` points at, to its problems and
//!   the subjects of an optional `subjects.json`, or to why the schema is not read;
//! - `conformance/patterns/cases.json`: each pattern, to its named groups and the
//!   captures of each text, or to not compiling;
//! - `conformance/templates/`: an `input.yml` read as a template of the template
//!   language of the category's `yaml-dsl.yml`, to its masked text, actions,
//!   conditionals and loops, loop variables and problems;
//! - `conformance/schema-resolution/`: the schema of the document a `case.json`
//!   names, found by its modeline and the case's search paths, each served path of
//!   the case answered by a server, to the candidates tried, the schema found and
//!   the problems. `{case}` stands for the case folder's `file` URL and `{server}`
//!   for the server's.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use fancy_regex::Regex;
use serde_json::{Map, Value, json};
use yaml_dsl_spec::definition::{TagKey, Validator};
use yaml_dsl_spec::resolved::{
    Call, MapEntry, Reference, Target, Value as ResolvedValue, ValueKind,
};
use yaml_dsl_spec::schema::SchemaCache;
use yaml_dsl_spec::schema::resolution::{CandidateNamer, SchemaFinding, SchemaSearchPath};
use yaml_dsl_spec::{
    DateFormat, DateFormatPart, Diagnostic, LayoutPart, Node, NodeKind, Position, Severity,
    TemplateBlock, TemplateDefinition, ValidationRules, format_layout, parse_layout,
    read_definitions, read_template, yaml_reader,
};

fn conformance_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../conformance")
}

/// The case folders of a category holding `input`, beside the crate in a
/// checkout; absent from a published crate.
fn case_folders(category: &str, input: &str) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(conformance_folder().join(category)) else {
        return Vec::new();
    };
    let mut folders: Vec<_> = entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.join(input).is_file())
        .collect();
    folders.sort();
    folders
}

/// Each case of a category read to what it reads to, and every case whose
/// `expected.json` states otherwise, with what it read to.
fn mismatches_of(category: &str, input: &str, reading: impl Fn(&Path) -> Value) -> Vec<String> {
    let folders = case_folders(category, input);
    if conformance_folder().is_dir() {
        assert!(!folders.is_empty(), "no {category} cases");
    }
    let mut mismatches = Vec::new();
    for folder in folders {
        let actual = reading(&folder);
        let expected: Option<Value> = fs::read_to_string(folder.join("expected.json"))
            .ok()
            .map(|expected| serde_json::from_str(&expected).unwrap());
        if expected.as_ref() != Some(&actual) {
            mismatches.push(format!(
                "{}/{}: {}",
                category,
                folder.file_name().unwrap().to_string_lossy(),
                serde_json::to_string_pretty(&actual).unwrap()
            ));
        }
    }
    mismatches
}

fn problem_json(problem: &Diagnostic) -> Value {
    let mut fields = Map::new();
    if let Some(position) = &problem.position {
        fields.insert("line".to_owned(), json!(position.line));
        fields.insert("column".to_owned(), json!(position.column));
    }
    fields.insert("message".to_owned(), json!(problem.message));
    if let Some(notes) = problem.notes.as_deref() {
        for (name, note) in [
            ("label", &notes.label),
            ("rule", &notes.rule),
            ("schema", &notes.schema),
            ("help", &notes.help),
        ] {
            if let Some(note) = note {
                fields.insert(name.to_owned(), json!(note));
            }
        }
    }
    Value::Object(fields)
}

fn node_json(node: &Node) -> Value {
    let mut fields = Map::new();
    let kind = match &node.kind {
        NodeKind::Null => "null",
        NodeKind::Bool(_) => "bool",
        NodeKind::Number(_) => "number",
        NodeKind::String(_) => "string",
        NodeKind::List(_) => "list",
        NodeKind::Map(_) => "map",
    };
    fields.insert("kind".to_owned(), json!(kind));
    fields.insert("line".to_owned(), json!(node.position.line));
    fields.insert("column".to_owned(), json!(node.position.column));
    match &node.kind {
        NodeKind::Null => {}
        NodeKind::Bool(flag) => {
            fields.insert("value".to_owned(), json!(flag));
        }
        NodeKind::Number(text) | NodeKind::String(text) => {
            fields.insert("value".to_owned(), json!(text));
        }
        NodeKind::List(items) => {
            fields.insert(
                "items".to_owned(),
                Value::Array(items.iter().map(node_json).collect()),
            );
        }
        NodeKind::Map(entries) => {
            let entries = entries
                .iter()
                .map(|entry| {
                    json!({
                        "key": entry.key,
                        "line": entry.key_position.line,
                        "column": entry.key_position.column,
                        "value": node_json(&entry.value),
                    })
                })
                .collect();
            fields.insert("entries".to_owned(), Value::Array(entries));
        }
    }
    Value::Object(fields)
}

fn optional_json(path: &Path) -> Option<Value> {
    fs::read_to_string(path)
        .ok()
        .map(|text| serde_json::from_str(&text).unwrap())
}

fn definitions_reading(folder: &Path) -> Value {
    let text = fs::read_to_string(folder.join("yaml-dsl.yml")).unwrap();
    match read_definitions(Path::new("yaml-dsl.yml"), &text) {
        Ok(declared) => {
            let mut reading = json!({
                "dsls": declared.dsls.iter().map(|dsl| dsl.definition.id.clone()).collect::<Vec<_>>()
            });
            if !declared.templates.is_empty() {
                reading["templates"] = json!(
                    declared
                        .templates
                        .iter()
                        .map(|template| template.definition.id.clone())
                        .collect::<Vec<_>>()
                );
            }
            reading
        }
        Err(problems) => json!({
            "problems": problems.iter().map(problem_json).collect::<Vec<_>>()
        }),
    }
}

fn position_json(position: &Position) -> Value {
    json!({ "line": position.line, "column": position.column })
}

fn template_blocks_json(blocks: &[TemplateBlock]) -> Value {
    Value::Array(
        blocks
            .iter()
            .map(|block| match block {
                TemplateBlock::Conditional(conditional) => json!({
                    "conditional": {
                        "branches": conditional.branches.iter().map(|branch| json!({
                            "line": branch.opening.line,
                            "column": branch.opening.column,
                            "blocks": template_blocks_json(&branch.blocks),
                        })).collect::<Vec<_>>(),
                        "closing": conditional.closing.as_ref().map(position_json),
                    }
                }),
                TemplateBlock::Loop(loop_block) => json!({
                    "loop": {
                        "line": loop_block.opening.line,
                        "column": loop_block.opening.column,
                        "variables": loop_block.variables,
                        "blocks": template_blocks_json(&loop_block.blocks),
                        "closing": loop_block.closing.as_ref().map(position_json),
                    }
                }),
            })
            .collect(),
    )
}

/// The template language of the case's own `yaml-dsl.yml` where it has one, else
/// the category's.
fn template_definition(folder: &Path) -> TemplateDefinition {
    let own = folder.join("yaml-dsl.yml");
    let config = if own.is_file() {
        own
    } else {
        conformance_folder().join("templates/yaml-dsl.yml")
    };
    let text = fs::read_to_string(config).unwrap();
    let mut declared = read_definitions(Path::new("yaml-dsl.yml"), &text).unwrap();
    declared.templates.remove(0).definition
}

fn template_reading(folder: &Path) -> Value {
    let text = fs::read_to_string(folder.join("input.yml")).unwrap();
    let reading = read_template(Path::new("input.yml"), &text, &template_definition(folder));
    json!({
        "masked": reading.masked_text,
        "actions": reading.actions.iter().map(|action| json!({
            "line": action.position.line,
            "column": action.position.column,
            "text": action.text,
            "directive": action.directive,
        })).collect::<Vec<_>>(),
        "blocks": template_blocks_json(&reading.blocks),
        "variables": reading.loop_variables.iter().map(|variable| json!({
            "line": variable.position.line,
            "column": variable.position.column,
            "name": variable.name,
            "loop": variable.bound_by.as_ref().map(position_json),
        })).collect::<Vec<_>>(),
        "template_variables": reading.template_variables.iter().map(|variable| json!({
            "line": variable.position.line,
            "column": variable.position.column,
            "name": variable.name,
        })).collect::<Vec<_>>(),
        "problems": reading.problems.iter().map(problem_json).collect::<Vec<_>>(),
    })
}

fn yaml_reading(folder: &Path) -> Value {
    let text = fs::read_to_string(folder.join("input.yml")).unwrap();
    let tag_keys: Vec<TagKey> = optional_json(&folder.join("tag-keys.json"))
        .map(|tag_keys| serde_json::from_value(tag_keys).unwrap())
        .unwrap_or_default();
    match yaml_reader::parse(&Arc::from("input.yml"), &text, &tag_keys) {
        Ok(node) => json!({ "node": node_json(&node) }),
        Err(problem) => json!({ "problem": problem_json(&problem) }),
    }
}

fn schema_reading(folder: &Path) -> Value {
    let schema = fs::read_to_string(folder.join("schema.json")).unwrap();
    let document = fs::read_to_string(folder.join("document.yml")).unwrap();
    let validator: Option<Validator> = optional_json(&folder.join("validator.json"))
        .map(|validator| serde_json::from_value(validator).unwrap());
    let rules = ValidationRules::from_validator(validator.as_ref()).unwrap();
    let root = yaml_reader::parse(&Arc::from("document.yml"), &document, &[]).unwrap();
    let loaded = match SchemaCache::default().load("schema.json", &schema) {
        Ok(loaded) => loaded,
        Err(message) => return json!({ "error": message }),
    };
    let unknown_values = UnknownValues {
        pointers: optional_json(&folder.join("unknown-values.json"))
            .map(|pointers| serde_json::from_value(pointers).unwrap())
            .unwrap_or_default(),
        deferred_keys: optional_json(&folder.join("deferred-keys.json"))
            .map(|pointers| serde_json::from_value(pointers).unwrap())
            .unwrap_or_default(),
        merge_calls: optional_json(&folder.join("merge-calls.json"))
            .map(|merge_calls| serde_json::from_value(merge_calls).unwrap())
            .unwrap_or_default(),
    };
    let document = with_unknown_values(ResolvedValue::from_node(&root), "", &unknown_values);
    let fragment_pointer = optional_json(&folder.join("fragment.json"))
        .map(|fragment| fragment["pointer"].as_str().unwrap().to_owned());
    let problems = match &fragment_pointer {
        Some(pointer) => loaded.fragment_problems(pointer, &document, &rules),
        None => loaded.problems(&document, &rules),
    };
    if let Some(expected_subjects) = optional_json(&folder.join("subjects.json")) {
        let subjects: Vec<&str> = problems
            .iter()
            .map(|problem| problem.subject.as_str())
            .collect();
        assert_eq!(json!(subjects), expected_subjects, "{}", folder.display());
    }
    let problems: Vec<Value> = problems
        .iter()
        .map(|problem| problem_json(&problem.diagnostic))
        .collect();
    json!({ "problems": problems })
}

/// The values of a case not known when its document compiles: a reference to a
/// declaration at each pointer, a deferred key reading a reference as the whole
/// key at each entry pointer of `deferred_keys`, and a call of the named `merge`
/// macro at each pointer of `merge_calls`, its arguments a reference and the map
/// as written.
struct UnknownValues {
    pointers: Vec<String>,
    deferred_keys: Vec<String>,
    merge_calls: BTreeMap<String, String>,
}

fn declaration_reference(value: &ResolvedValue) -> ResolvedValue {
    let reference = Reference {
        scope: "mock".to_owned(),
        scope_key: None,
        delimiter_mapped_scope_key: None,
        name: "mock".to_owned(),
        path: String::new(),
        text: value.scalar_text().unwrap_or_default(),
        target: Target::Declaration {
            position: value.position.clone(),
        },
    };
    ResolvedValue::new(ValueKind::Reference(reference), value.position.clone())
}

fn with_unknown_values(
    value: ResolvedValue,
    pointer: &str,
    unknown_values: &UnknownValues,
) -> ResolvedValue {
    if unknown_values
        .pointers
        .iter()
        .any(|unknown| unknown == pointer)
    {
        return declaration_reference(&value);
    }
    let value = with_unknown_values_below(value, pointer, unknown_values);
    match unknown_values.merge_calls.get(pointer) {
        Some(macro_name) => {
            let position = value.position.clone();
            let call = Call::new(macro_name, vec![declaration_reference(&value), value]);
            ResolvedValue::new(ValueKind::Call(call), position)
        }
        None => value,
    }
}

fn with_unknown_values_below(
    value: ResolvedValue,
    pointer: &str,
    unknown_values: &UnknownValues,
) -> ResolvedValue {
    let position = value.position.clone();
    let kind = match value.kind {
        ValueKind::Map(entries) => ValueKind::Map(
            entries
                .into_iter()
                .map(|entry| {
                    let child = format!(
                        "{pointer}/{}",
                        entry.key.replace('~', "~0").replace('/', "~1")
                    );
                    let deferred_key = unknown_values.deferred_keys.contains(&child).then(|| {
                        let written_key =
                            ResolvedValue::string(&entry.key, entry.key_position.clone());
                        declaration_reference(&written_key)
                    });
                    MapEntry {
                        deferred_key,
                        value: with_unknown_values(entry.value, &child, unknown_values),
                        ..entry
                    }
                })
                .collect(),
        ),
        ValueKind::List(items) => ValueKind::List(
            items
                .into_iter()
                .enumerate()
                .map(|(index, item)| {
                    with_unknown_values(item, &format!("{pointer}/{index}"), unknown_values)
                })
                .collect(),
        ),
        other => other,
    };
    ResolvedValue::new(kind, position)
}

fn pattern_reading(case: &Value) -> Value {
    let pattern = case["pattern"].as_str().unwrap();
    let Ok(compiled) = Regex::new(pattern) else {
        return json!({ "pattern": pattern, "compiles": false });
    };
    let groups: Vec<&str> = compiled.capture_names().flatten().collect();
    let texts: Vec<Value> = case["texts"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|text| {
            let text = text.as_str().unwrap();
            let captures = compiled.captures(text).unwrap().map(|captures| {
                let mut named = Map::new();
                named.insert(
                    "match".to_owned(),
                    json!(captures.get(0).map(|whole| whole.as_str())),
                );
                for group in &groups {
                    named.insert(
                        (*group).to_owned(),
                        json!(captures.name(group).map(|found| found.as_str())),
                    );
                }
                Value::Object(named)
            });
            json!({ "text": text, "captures": captures })
        })
        .collect();
    json!({ "pattern": pattern, "compiles": true, "groups": groups, "texts": texts })
}

#[test]
fn every_definitions_case_reads_as_expected() {
    let mismatches = mismatches_of("definitions", "yaml-dsl.yml", definitions_reading);
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

#[test]
fn every_template_case_reads_as_expected() {
    let mismatches = mismatches_of("templates", "input.yml", template_reading);
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

#[test]
fn every_yaml_case_reads_as_expected() {
    let mismatches = mismatches_of("yaml", "input.yml", yaml_reading);
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

#[test]
fn every_schema_case_validates_as_expected() {
    let mismatches = mismatches_of("schema", "schema.json", schema_reading);
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

fn date_format_reading(date_format: DateFormat) -> Value {
    let parts: Vec<Value> = date_format
        .parts
        .into_iter()
        .map(|part| match part {
            DateFormatPart::Text(text) => json!({ "text": text }),
            DateFormatPart::DateVerb(date_verb) => json!({
                "date_verb": date_verb.letter.to_string(),
                "left_aligned": date_verb.left_aligned,
                "zero_padded": date_verb.zero_padded,
                "width": date_verb.width,
            }),
        })
        .collect();
    json!({ "parts": parts, "offset": date_format.offset })
}

fn layout_reading(layout: &Value) -> Value {
    let layout = layout.as_str().unwrap();
    let parts = match parse_layout(layout) {
        Ok(parts) => parts,
        Err(problem) => return json!({ "layout": layout, "problem": problem }),
    };
    let parts: Vec<Value> = parts
        .into_iter()
        .map(|part| match part {
            LayoutPart::Text(text) => json!({ "text": text }),
            LayoutPart::Verb(verb) => json!({
                "verb": verb.letter.to_string(),
                "left_aligned": verb.left_aligned,
                "plus_signed": verb.plus_signed,
                "zero_padded": verb.zero_padded,
                "width": verb.width,
                "precision": verb.precision,
                "date_format": verb.date_format.map(date_format_reading),
            }),
        })
        .collect();
    json!({ "layout": layout, "parts": parts })
}

#[test]
fn every_layout_case_reads_as_expected() {
    let file = conformance_folder().join("layouts/cases.json");
    let Some(cases) = optional_json(&file) else {
        assert!(!conformance_folder().is_dir(), "no layout cases");
        return;
    };
    let actual: Vec<Value> = cases["layouts"]
        .as_array()
        .unwrap()
        .iter()
        .map(layout_reading)
        .collect();
    let expected = optional_json(&conformance_folder().join("layouts/expected.json"));
    let actual = json!({ "cases": actual });
    assert_eq!(
        expected.as_ref(),
        Some(&actual),
        "{}",
        serde_json::to_string_pretty(&actual).unwrap()
    );
}

fn format_reading(case: &Value) -> Value {
    let layout = case["layout"].as_str().unwrap();
    let operands = case["operands"].as_array().unwrap();
    match format_layout(layout, operands) {
        Ok(text) => json!({ "layout": layout, "text": text }),
        Err(problem) => json!({ "layout": layout, "problem": problem }),
    }
}

#[test]
fn every_format_case_writes_as_expected() {
    let file = conformance_folder().join("format/cases.json");
    let Some(cases) = optional_json(&file) else {
        assert!(!conformance_folder().is_dir(), "no format cases");
        return;
    };
    let actual: Vec<Value> = cases["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(format_reading)
        .collect();
    let expected = optional_json(&conformance_folder().join("format/expected.json"));
    let actual = json!({ "cases": actual });
    assert_eq!(
        expected.as_ref(),
        Some(&actual),
        "{}",
        serde_json::to_string_pretty(&actual).unwrap()
    );
}

#[test]
fn every_pattern_case_compiles_and_matches_as_expected() {
    let file = conformance_folder().join("patterns/cases.json");
    let Some(cases) = optional_json(&file) else {
        assert!(!conformance_folder().is_dir(), "no pattern cases");
        return;
    };
    let actual: Vec<Value> = cases["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(pattern_reading)
        .collect();
    let expected = optional_json(&conformance_folder().join("patterns/expected.json"));
    let actual = json!({ "cases": actual });
    assert_eq!(
        expected.as_ref(),
        Some(&actual),
        "{}",
        serde_json::to_string_pretty(&actual).unwrap()
    );
}

/// A server answering each path a case serves with its status and body, and 404
/// to any other. Dropping it, as a failing test does too, stops and joins its thread.
struct ServedPaths {
    address: String,
    server: Arc<tiny_http::Server>,
    serving: Option<std::thread::JoinHandle<()>>,
}

impl ServedPaths {
    fn start(served: &Map<String, Value>) -> Self {
        let server = Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
        let address = format!("http://{}", server.server_addr());
        let answers: BTreeMap<String, (u16, String)> = served
            .iter()
            .map(|(path, answer)| {
                let status = answer["status"].as_u64().unwrap() as u16;
                let body = answer["body"].as_str().unwrap_or_default().to_owned();
                (path.clone(), (status, body))
            })
            .collect();
        let listening = Arc::clone(&server);
        let serving = std::thread::spawn(move || {
            for request in listening.incoming_requests() {
                let path = request
                    .url()
                    .split('?')
                    .next()
                    .unwrap_or_default()
                    .to_owned();
                let (status, body) = answers.get(&path).cloned().unwrap_or((404, String::new()));
                let _ = request
                    .respond(tiny_http::Response::from_string(body).with_status_code(status));
            }
        });
        Self {
            address,
            server,
            serving: Some(serving),
        }
    }
}

impl Drop for ServedPaths {
    fn drop(&mut self) {
        self.server.unblock();
        if let Some(serving) = self.serving.take() {
            let _ = serving.join();
        }
    }
}

fn schema_resolution_reading(folder: &Path) -> Value {
    let folder = &fs::canonicalize(folder).unwrap();
    let case: Value =
        serde_json::from_str(&fs::read_to_string(folder.join("case.json")).unwrap()).unwrap();
    let served = case["served"].as_object().map(ServedPaths::start);
    let case_url = format!("file://{}", folder.display());
    let server_address = served
        .as_ref()
        .map(|served| served.address.clone())
        .unwrap_or_default();
    let filled = |text: &str| {
        text.replace("{case}", &case_url)
            .replace("{server}", &server_address)
    };
    let unfilled = |text: &str| {
        let text = text.replace(&case_url, "{case}");
        if server_address.is_empty() {
            text
        } else {
            text.replace(&server_address, "{server}")
        }
    };
    let search_paths_file: Arc<str> = Arc::from("mock-yaml-dsl.yml");
    let search_paths: Vec<SchemaSearchPath> = case["search_paths"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|entry| SchemaSearchPath {
            path_text: filled(entry["path_text"].as_str().unwrap()),
            written_at: entry["line"].as_u64().map(|line| {
                Position::new(
                    &search_paths_file,
                    line as usize,
                    entry["column"].as_u64().unwrap() as usize,
                )
            }),
        })
        .collect();
    let document = folder.join(case["document"].as_str().unwrap());
    let text = filled(&fs::read_to_string(&document).unwrap());
    let config_root = folder.join(case["config_root"].as_str().unwrap());
    let finding =
        SchemaCache::default().document_schema(&document, &text, &search_paths, &config_root);
    finding_json(&finding, folder, &unfilled)
}

fn finding_json(
    finding: &SchemaFinding,
    folder: &Path,
    unfilled: &dyn Fn(&str) -> String,
) -> Value {
    let case_prefix = format!("{}/", folder.display());
    let candidates: Vec<Value> = finding
        .tried_candidates
        .iter()
        .map(|candidate| {
            let named_by = match &candidate.named_by {
                CandidateNamer::Modeline { position } => {
                    json!({ "modeline": { "line": position.line, "column": position.column } })
                }
                CandidateNamer::SearchPath { index } => json!({ "search_path": index }),
                CandidateNamer::Caller => json!("caller"),
            };
            json!({ "schema_location": unfilled(&candidate.schema_location), "named_by": named_by })
        })
        .collect();
    let found = finding.found_schema.as_ref().map(|found| {
        let index = finding
            .tried_candidates
            .iter()
            .position(|candidate| *candidate == found.found_candidate);
        json!({
            "schema_name": unfilled(&found.schema_name),
            "schema_text": found.schema_text.trim_end(),
            "schema_fragment": found.schema_fragment,
            "found_candidate": index,
        })
    });
    let problems: Vec<Value> = finding
        .finding_problems
        .iter()
        .map(|problem| {
            let mut fields = Map::new();
            let severity = match problem.severity {
                Severity::Error => "error",
                Severity::Warning => "warning",
            };
            fields.insert("severity".to_owned(), json!(severity));
            if let Some(position) = &problem.position {
                let file = position
                    .file
                    .strip_prefix(&case_prefix)
                    .unwrap_or(&position.file);
                fields.insert("file".to_owned(), json!(file));
            }
            if let Value::Object(rest) = problem_json(problem) {
                for (name, value) in rest {
                    let value = match value {
                        Value::String(text) => json!(unfilled(&text)),
                        other => other,
                    };
                    fields.insert(name, value);
                }
            }
            Value::Object(fields)
        })
        .collect();
    json!({
        "tried_candidates": candidates,
        "found_schema": found,
        "finding_problems": problems,
    })
}

#[test]
fn every_schema_resolution_case_finds_as_expected() {
    let mismatches = mismatches_of("schema-resolution", "case.json", schema_resolution_reading);
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
