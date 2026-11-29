use serde_json::Value;
use yaml_dsl_spec::definition::{CommonLayerDiscovery, NameSpelling};
use yaml_dsl_spec::{
    DslDefinition, FUNCTION_TABLE_VERSIONS, TemplateDefinition, YAML_DSL_VERSIONS, code_span,
    function_table_schema, yaml_dsl_schema,
};

const MOCK_DSL_CONFIG: &str = include_str!("fixtures/mock-dsl.json");
const MOCK_FUNCTION_TABLE: &str = include_str!("fixtures/mock-functions.json");

fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

fn errors(schema: &str, instance: &Value) -> Vec<String> {
    let validator = jsonschema::draft202012::new(&json(schema)).unwrap();
    validator
        .iter_errors(instance)
        .map(|error| format!("{error} at {}", error.instance_path()))
        .collect()
}

#[test]
fn a_major_stands_for_its_newest_minor() {
    assert_eq!(
        YAML_DSL_VERSIONS,
        ["1", "1.0", "1.1", "1.2", "1.3", "1.4", "1.5"]
    );
    assert_eq!(FUNCTION_TABLE_VERSIONS, ["1", "1.0", "1.1"]);
    assert_eq!(yaml_dsl_schema("1"), yaml_dsl_schema("1.5"));
    assert_ne!(yaml_dsl_schema("1.4"), yaml_dsl_schema("1.5"));
    for minor in ["1.0", "1.1", "1.2", "1.3", "1.4", "1.5"] {
        let title = format!("\"title\": \"yaml-dsl.yml v{minor}\"");
        assert!(yaml_dsl_schema(minor).unwrap().contains(&title));
    }
    assert_eq!(yaml_dsl_schema("2"), None);
    assert_eq!(function_table_schema("1"), function_table_schema("1.1"));
    assert_ne!(function_table_schema("1.0"), function_table_schema("1.1"));
}

#[test]
fn a_minor_schema_takes_a_file_stating_its_minor_or_its_major() {
    let mut config = json(MOCK_DSL_CONFIG);
    let schema = yaml_dsl_schema("1.0").unwrap();
    for version in ["1", "1.0"] {
        config["version"] = Value::from(version);
        assert_eq!(errors(schema, &config), Vec::<String>::new());
    }
    config["version"] = Value::from("1.5");
    assert!(!errors(schema, &config).is_empty());
    let newest = yaml_dsl_schema("1.5").unwrap();
    for version in ["1", "1.5"] {
        config["version"] = Value::from(version);
        assert_eq!(errors(newest, &config), Vec::<String>::new());
    }
}

#[test]
fn a_qualified_name_delimiter_mapping_maps_single_characters_to_text() {
    let schema = yaml_dsl_schema("1.5").unwrap();
    let with_mapping = |delimiter_mapping: Value| {
        let mut config = json(MOCK_DSL_CONFIG);
        config["version"] = Value::from("1.5");
        config["dsls"][0]["declarations"][1]["qualified_name_delimiter_mapping"] =
            delimiter_mapping;
        errors(schema, &config)
    };
    let slash_and_dash = serde_json::json!({ "/": "_", "-": "_" });
    assert_eq!(with_mapping(slash_and_dash), Vec::<String>::new());
    assert_eq!(with_mapping(serde_json::json!({})), Vec::<String>::new());
    assert!(!with_mapping(serde_json::json!({ "//": "_" })).is_empty());
    assert!(!with_mapping(serde_json::json!({ "/": 1 })).is_empty());
    assert!(!with_mapping(serde_json::json!(["/"])).is_empty());
}

#[test]
fn a_qualified_name_delimiter_mapping_reads_into_its_rule_and_reads_as_empty_when_absent() {
    let mut config = json(MOCK_DSL_CONFIG);
    config["dsls"][0]["declarations"][1]["qualified_name_delimiter_mapping"] =
        serde_json::json!({ "/": "_" });
    let definition = DslDefinition::from_json(&config["dsls"][0]).unwrap();
    let mapped = &definition.declarations[1].qualified_name_delimiter_mapping;
    assert_eq!(mapped.get("/").map(String::as_str), Some("_"));
    assert!(
        definition.declarations[0]
            .qualified_name_delimiter_mapping
            .is_empty()
    );
}

#[test]
fn performance_takes_the_schema_store_or_the_deprecated_field_it_replaces_never_both() {
    let schema = yaml_dsl_schema("1.3").unwrap();
    let with_performance = |performance: Value| {
        let mut config = json(MOCK_DSL_CONFIG);
        config["version"] = Value::from("1.3");
        config["dsls"][0]["performance"] = performance;
        errors(schema, &config)
    };
    let schema_store = serde_json::json!({ "schema_store": true });
    assert_eq!(with_performance(schema_store), Vec::<String>::new());
    let deprecated = serde_json::json!({ "compiled_schema_cache": true });
    assert_eq!(with_performance(deprecated), Vec::<String>::new());
    let both = serde_json::json!({ "schema_store": true, "compiled_schema_cache": true });
    assert!(!with_performance(both).is_empty());
    assert!(!with_performance(serde_json::json!({})).is_empty());
}

#[test]
fn a_config_the_schema_accepts_reads_into_its_definitions() {
    let config = json(MOCK_DSL_CONFIG);
    let version = config["version"].as_str().unwrap();
    assert_eq!(
        errors(yaml_dsl_schema(version).unwrap(), &config),
        Vec::<String>::new()
    );
    let blocks = config["dsls"].as_array().unwrap();
    let definition = DslDefinition::from_json(&blocks[0]).unwrap();
    assert_eq!(definition.id, "mock-dsl");
    let layers = definition.layers.unwrap();
    assert_eq!(
        layers.common_layer_discovery,
        CommonLayerDiscovery::Ancestor
    );
    assert_eq!(
        definition.declarations[1].name_spelling,
        NameSpelling::DashesAsUnderscores
    );
}

#[test]
fn the_schema_reports_a_misspelt_field_the_types_would_ignore() {
    let mut config = json(MOCK_DSL_CONFIG);
    let block = config["dsls"][0].as_object_mut().unwrap();
    let excludes = block.remove("file_excludes").unwrap();
    block.insert("file_exclude".to_owned(), excludes);
    let reported = errors(yaml_dsl_schema("1").unwrap(), &config);
    assert!(
        reported.iter().any(|error| error.contains("file_exclude")),
        "{reported:?}"
    );
    assert!(DslDefinition::from_json(&config["dsls"][0]).is_ok());
}

#[test]
fn a_template_block_reads_with_its_patterns_compiled_or_says_why_it_is_none() {
    let block = serde_json::json!({
        "id": "mock-template",
        "dsl": "mock-dsl",
        "file_includes": ["{config_root}/mock-templates/**"],
        "delimiters": { "left": "[[", "right": "]]" },
        "conditional": { "if": "if", "else_if": "else if", "else": "else", "end": "end" },
        "loop": { "start": "^for (?<variables>\\$[a-z]+) in ", "end": "end", "variable": "\\$[a-z]+" },
        "variable": "\\.[a-z]+"
    });
    let definition = TemplateDefinition::from_json(&block).unwrap();
    assert_eq!(definition.conditional.else_if_word, "else if");
    assert!(definition.loop_syntax.variable.is_match("$mock").unwrap());
    assert!(definition.template_variable.is_match(".mock").unwrap());
    let mut unclosed_group = block.clone();
    unclosed_group["loop"]["start"] = Value::from("(?<variables>");
    assert!(TemplateDefinition::from_json(&unclosed_group).is_err());
    let mut no_dsl = block;
    no_dsl.as_object_mut().unwrap().remove("dsl");
    assert!(TemplateDefinition::from_json(&no_dsl).is_err());
}

#[test]
fn a_function_table_the_schema_accepts() {
    assert_eq!(
        errors(
            function_table_schema("1").unwrap(),
            &json(MOCK_FUNCTION_TABLE)
        ),
        Vec::<String>::new()
    );
}

#[test]
fn a_value_is_fenced_in_more_backticks_than_it_holds_in_a_row() {
    assert_eq!(code_span("on"), "`on`");
    assert_eq!(code_span("a`b"), "``a`b``");
    assert_eq!(code_span("a``b`c"), "```a``b`c```");
    assert_eq!(code_span("`on"), "`` `on ``");
    assert_eq!(code_span("on`"), "`` on` ``");
}
