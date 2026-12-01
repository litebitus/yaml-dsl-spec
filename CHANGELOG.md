# Changelog

## Unreleased

## v0.5.1 — 2026-12-01

- Schemas
  - `yaml-dsl.yml` 1.5: a declaration rule's `qualified_name_delimiter_mapping`, so a reference names a parent key and a name with their delimiters mapped, such as `mock_queue` for `mock/queue`.
- Packages
  - A resolved reference and a declared name carry `delimiter_mapped_scope_key`, the parent key with its delimiters mapped.

## v0.5.0 — 2026-11-27

- Documentation
  - A schema is named by a path, its steps separated by `/` on every operating system, or by a `file`, `http`, `https` or `s3` URL; a missing schema moves the search on to the next.
  - A schema URL's parameters other than the `yaml_dsl_` ones are its protocol's, and a reader may read a host's links its host's own way.
- Packages
  - Schema resolution: a document's schema found and read through the schema cache, each URL by the reader of its prefix, a remote schema kept as a copy in the cache's store.
  - The folder store, reporting each entry it fails to save or drop to its caller.
  - `json_pointer_steps`, `netrc_login` and `document_modeline`.
  - The S3 and GitHub schema readers, extra packages; the S3 reader reads an object by its path where the machine's AWS configuration names an endpoint.

## v0.4.1 — 2026-11-26

- Documentation
  - A reference stands in a key as in a value; a key is a deferred key or a resolved key, and a check a deferred key decides reports nothing.
- Packages
  - The map entry carries its deferred key, and schema validation reads an entry with one as unknown.
  - A diagnostic carries its severity, an error or a warning, and a warning is made at a position; every problem the packages report is an error.
  - The diagnostic renderer reads the diagnostic's own severity, and takes no severity argument.

## v0.4.0 — 2026-11-25

- Documentation
  - A placeholder reading a local inside longer text splices the local's value only when it is a constant, and otherwise stays a reference to the local.
  - A reference's name resolves a local placeholder to the local's value.
  - Templates: a DSL's documents with conditionals, loops and template variables in them, declared under `templates`.
- Schemas
  - `yaml-dsl.yml` 1.4 adds `templates`.
- Packages
  - `read_definitions` gives the template languages beside the DSLs, and the template reader reads a template: its masked text, actions, conditionals, loops, loop variables, template variables and problems.

## v0.3.4 — 2026-11-19

- Documentation
  - A loop whose collection references anything but a local is left to when the document is used.
- Packages
  - The resolved value holds a loop left for the target, its loop variables read as references to themselves.

## v0.3.3 — 2026-11-12

- Documentation
  - The format function's layout is defined by a grammar.
  - `%C` writes a time by its required date format, such as `%{%Y-%02m-%02dT%02H:%02M:%02S%z|+08:00}C`: date verbs padded as verbs are, an optional time offset, in the years `0000` to `9999`.
  - `%C`'s precision states the digits of a second its operand counts in, such as `.3` for milliseconds.
- Packages
  - Formatting writes `%C` by its date format, time offset and precision.
  - Reading a layout reads a date format's parts, each date verb with its flags and width, and its time offset.
- Conformance
  - `format/` and `layouts/` cover date formats, time offsets and `%C`'s precision.

## v0.3.2 — 2026-11-12

- Documentation
  - The specification defines the format function: a layout's verbs written from its operands.
- Packages
  - Formatting writes the format function's text.
  - Reading a layout reads it into its literal text and verbs.
- Conformance
  - `format/`: layouts with their operands, and the text or the problem each writes.
  - `layouts/`: layouts, and the parts or the problem each reads to.

## v0.3.1 — 2026-11-12

- Packages
  - An `anyOf` or `oneOf` whose every alternative states a `const` reads `` `tier` must be one of `"a"`, `"b"` ``, as an `enum` of those constants does.

## v0.3.0 — 2026-11-10

- Schemas
  - `yaml-dsl.yml` 1.3, and a schema changelog, `schemas/CHANGELOG.md`.
- Packages
  - The diagnostic renderer draws a warning's carets and label in yellow, the warning's color, and an error's in red.
  - An unknown field reads `` `name` is not defined in the schema ``, with no label.
  - The schema cache takes a capacity, the least recently asked for schema dropped first, and a store the caller supplies, where it keeps the information it prepares from each schema across runs.
  - `problems` gives each problem with its subject, the JSON pointer of the value it is about, and `fragment_problems` validates a document against a fragment of its schema.
  - A merge base key's content requires no key, as a fragment requires none.
  - A `merge` macro call with a content not known is validated as its known maps, requiring no key.
  - An `anyOf` or `oneOf` is reported when each form fails a check that reads no unknown value.
  - A dependency message names what every `allOf` part and reference of the value's schema needs for the key.
  - A schema note is the description verbatim, its requiredness marker included.
  - A `$ref` naming no node and a pattern that does not compile are worded by the package; no name of the package's own reaches a message.

## v0.2.1 — 2026-11-08

- Packages
  - The `[required]`, `[optional]` and `[~required]` a description opens with are requiredness markers, in the package design and the code; the JavaScript module is `lib/requiredness-markers.js`.

## v0.2.0 — 2026-11-08

- Specification
  - A schema URL is read without credentials; `yaml_dsl_machine_credentials=true` opts in to the machine's credentials, tried only when the read without them is refused.
  - A GitHub link under `<owner>/<repo>/releases/`, `latest` included, is read through GitHub's API with a token, and a link no credential reads is reported by what is known.
  - An overlay directory holding no documents is an overlay of its stack, folding to the common layer alone; a common layer with no overlay files is a stack of its own.
- Packages
  - A problem's notes gain `schema`: the schema's own words it reports, as written.
  - Schema validation fences every key and value a message names, and a schema's description moves from the message to the schema note.
  - An unknown field or item of a map or list holding a reference, a call or a template is reported, unless the schema could read it through a branch that reads that value.
  - A misspelt field's help also names a field the schema accepts through `if`, `then`, `else` or `dependentSchemas`.
  - A wrong value under an `unevaluatedProperties` or `unevaluatedItems` schema is reported as the value's own problem, as under `additionalProperties`.
  - The Go package, `github.com/litebitus/yaml-dsl-spec/go`: the whole core, passing every conformance case.
  - The fence a message puts around a value is public.
  - The diagnostic renderer, `yaml-dsl-spec-diagnostic-renderer` and `github.com/litebitus/yaml-dsl-spec/go/diagnostic_renderer`: a diagnostic written as a compiler writes an error, alike in both for the subset of text the package design defines it for, by the cases of `conformance/diagnostic-rendering/`.
- Conformance
  - A problem is compared with its schema note too; a case of `not` with and without a described schema.

## v0.1.4 — 2026-11-01

- Packages
  - A `yaml-dsl.yml` without a `version` reads "`version` is required", worded as every missing field is.

## v0.1.3 — 2026-11-01

- Packages
  - A function table's deprecated forms are read until the next major: an entry written as its argument list, and `loop_variable`.
  - A path is read only in the subset the schema states, so `$abc`, `$*` and `$.a.['b']` are refused.
  - Schema validation reads a document as the package design states: `merge_base_keys`, `allow_quoted_values` and requiredness markers, and each problem worded as the YAML DSL editor words it.
  - `ValidationRules`, a DSL's `validator` block, is what a document is validated by.
  - Formats are not validated, in any draft.
- Documentation
  - The package design: the core every language implements, its API, and what schema validation reads and reports.
- Conformance
  - A schema case reads its DSL `validator` block from `validator.json`; cases of requiredness markers, merge base keys, quoted values, described alternatives and `contains` bounds.

## v0.1.2 — 2026-11-01

- Schemas
  - `yaml-dsl.yml` v1.2: `merge_base_keys` is a DSL's feature again, no longer deprecated.
  - A deprecated field's description says what replaces it, without a "Deprecated:" prefix: `yaml-dsl.yml` v1.2 and the function table's v1.1.

## v0.1.1 — 2026-11-01

- Schemas
  - `yaml-dsl.yml` v1.1: a path takes the `['name']`, `..name` and `..['name']` steps the specification's Paths list; `version: "1"` reads it, and `version: "1.0"` keeps reading v1.0.
- Conformance
  - Cases of descendant-name paths under v1.1 and under v1.0.

## v0.1.0 — 2026-11-01

- Packages
  - The JavaScript package reads as the Rust crate does: `readDslDefinitions`, the YAML reader, diagnostics, the JSONPath subset, the function table and schema validation.
  - A document schema is read in the draft its `$schema` names: draft-07 where it names none or an older one, and an unread draft refused, naming the drafts read.
  - A schema's problems are reported in the document's order.
  - A verbatim `!<tag:yaml.org,2002:str>` tag reads its value as a string.
  - A `version` that is not a string is shown as written, such as `` `1` ``.
- Conformance
  - Cases of YAML reading, of schema validation and of patterns, and more cases of `yaml-dsl.yml`.

## v0.0.1 — 2026-11-01

- Specification
  - What a `yaml-dsl.yml` means, moved from the YAML DSL editor's design doc.
- Schemas
  - The JSON Schemas of `yaml-dsl.yml` and of a DSL's function table at v1.0, moved from the YAML DSL editor; a major floats to its newest minor.
- Examples
  - Mini DSLs, each a definition, a document schema and documents: layers, macros and YAML tags.
- Packages
  - The Rust crate: `read_dsl_definitions`, a `yaml-dsl.yml`'s definitions validated with every problem at its field; the definition's types, YAML reading, diagnostics, the function table and schema validation, moved from yaml-dsl-compiler; the schemas.
- Conformance
  - Cases of valid and invalid `yaml-dsl.yml` files and what each reads to, run by every package.
  - The JavaScript package: the schemas.
