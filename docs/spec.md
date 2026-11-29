# The YAML DSL standard

A YAML DSL is defined by configuration: a block of a `yaml-dsl.yml` states which files are the DSL's, its layers, scopes, declarations, references, placeholders and calls, and where its documents' schemas are. This document specifies what a `yaml-dsl.yml` means, so every reader of a DSL reads it the same way. A reader is any tool that reads a DSL's documents, such as the [YAML DSL editor](https://github.com/litebitus/vscode-yaml-dsl-editor) or [yaml-dsl-compiler](https://github.com/litebitus/yaml-dsl-compiler).

The fields are described in the JSON Schema of each version, `schemas/yaml-dsl-v<version>.schema.json`, and versions are covered in the README. The standard deprecates only its own forms, never a feature a DSL may choose.

## Generic by config

Any DSL written this way is a block in the workspace config, `yaml-dsl.yml`. Nothing about a particular DSL is compiled into a reader, and the config states every rule: a reader has no defaults, because every DSL is different. A DSL's block states:

- which files belong;
- its scopes;
- where names are declared, and how they are referenced;
- its placeholders and functions;
- when the DSL has layers, which directories are overlays;
- a fallback schema for a document that names none.

Scopes, references, placeholders and calls are generic: a reader reads them the same way in every DSL. Each DSL's block supplies the syntax, and those syntaxes differ.

## Common layer and overlays

A layered DSL's stack is one common layer and its overlays. The engine deep-merges the common layer under the overlay at the common layer's root, and the folded document is what a plan sees.

`layers.common_layer_discovery` states how an overlay and its common layer are paired:

| Value | The pairing | The common layer's root |
|---|---|---|
| `parent` | an overlay directory holds the overlay itself, its parent the common layer | `$` |
| `ancestor` | the overlay may sit deeper, at the same path below the overlay directory in every overlay | `$` |
| `overlay_includes` | an include in the overlay names the common layer | the map holding the include |

For `parent` and `ancestor`:

- Each overlay is a `mock-dsl.yml` under an overlay directory, one `layers.overlay_folders` names, such as `overlay-1` or `overlay-2`, directly below the common layer's directory.
- A file below no overlay directory is a common layer.
- An overlay directory that holds the overlay's place but no overlay file is an overlay holding no documents: its folded document is the common layer alone.
- The overlay's place is where its file would be: the overlay directory itself for `parent`; for `ancestor`, the path below the overlay directory that the stack's other overlays take, or the concern for a `{concern}` common layer.
- An overlay holding no documents finds its schema as a file at its place with no modeline: by the DSL's search paths from there.
- A common layer with no overlay file in any overlay directory is a document with no overlays, read as if no overlay directory existed: a stack of its own.

| Value | The overlay file | Example |
|---|---|---|
| `parent` | is in the overlay directory itself | `concern-1/overlay-1/mock-dsl.yml` |
| `ancestor` | may sit deeper, at the same path below the overlay directory in every overlay | `concern-group/overlay-1/concern-1/mock-dsl.yml` takes `concern-group/mock-dsl.yml`, the nearest ancestor above an overlay directory |

### Concerns

A file's concern is the nearest directory above it that is not an overlay directory:

| File | Concern | Kind |
|---|---|---|
| `concern-1/overlay-1/mock-dsl.yml` | `concern-1` | a concern above its overlays |
| `concern-group/overlay-1/concern-1/mock-dsl.yml` | `concern-1` | a concern below its overlays |

A concern's overlays and the common layer they take are one stack. `layers.common_layer_files` maps an overlay's file name to the names its common layer may take in the overlay directories' parent:

- The names are tried in order, and the first that exists is the common layer.
- A name holding `{concern}` is a concern's own common layer, tried only for a concern below its overlays.
- A file whose name has no entry takes a common layer of its own name.
- A file a `{concern}` name matches belongs to the DSL as a common layer, whatever `file_includes` says.

```yaml
common_layer_files:
  mock-dsl.yml: ["{concern}.mock-dsl.yml", mock-dsl.yml]
```

Under this entry, `concern-group/overlay-1/concern-1/mock-dsl.yml` takes `concern-group/concern-1.mock-dsl.yml`, else the fallback `concern-group/mock-dsl.yml`.

### Folded documents

- Each overlay's folded document is the common layer merged with that overlay.
- An overlay's `{}` or `[]` at a key the common layer holds is an opt-out: the key is deleted from the fold, at any depth. At a key the common layer does not hold, it is content.
- Shared config lives in the common layer, a local that an entry references included.

### Concern above its overlays

```
concern-1/
├── mock-dsl.yml  # common layer of concern-1
├── overlay-1/mock-dsl.yml  # overlay-1 of concern-1
└── overlay-2/mock-dsl.yml  # overlay-2 of concern-1
concern-2/
├── mock-dsl.yml  # common layer of concern-2
├── overlay-1/mock-dsl.yml  # overlay-1 of concern-2
└── overlay-2/mock-dsl.yml  # overlay-2 of concern-2
```

```yaml
layers:
  overlay_folders: [overlay-1, overlay-2]
  common_layer_discovery: parent
```

### Concern below its overlays

```
concern-group/
├── mock-dsl.yml  # fallback common layer, for a concern without its own
├── concern-1.mock-dsl.yml  # common layer of concern-1
├── overlay-1/
│   ├── concern-1/mock-dsl.yml  # overlay-1 of concern-1
│   └── concern-2/mock-dsl.yml  # overlay-1 of concern-2
└── overlay-2/
    ├── concern-1/mock-dsl.yml  # overlay-2 of concern-1
    └── concern-2/mock-dsl.yml  # overlay-2 of concern-2
```

```yaml
layers:
  overlay_folders: [overlay-1, overlay-2]
  common_layer_discovery: ancestor
  common_layer_files:
    mock-dsl.yml: ["{concern}.mock-dsl.yml", mock-dsl.yml]
```

A DSL with both takes this config, since `ancestor` also reaches a concern above its overlays.

### Overlay includes

With `overlay_includes`, an overlay names its common layer in an include, a key whose value holds the common layer's location. `layers.overlay_includes` lists how includes are written:

| Field | Meaning |
|---|---|
| `key_paths` | the keys whose values are includes, such as `$..['Fn::Transform']`; a value that is a list holds one include per map in it |
| `value_conditions` | the key and value pairs an include's value holds, each with `key` and `value`, such as `Name` and `AWS::Include`; `[]` for none |
| `location_path` | where in the include's value its location is written, a path from the value, such as `$.Parameters.Location` |
| `location_mappings` | each a `remote` location prefix and the `local` path it stands for: a location starting with `remote` names the file at `local` followed by the rest of the location; `local` is relative to the overlay, or to the config's folder when it starts with `{config_root}` |

```yaml
layers:
  common_layer_discovery: overlay_includes
  overlay_includes:
    - key_paths: ["$.Transform", "$..['Fn::Transform']"]
      value_conditions:
        - { key: Name, value: "AWS::Include" }
      location_path: "$.Parameters.Location"
      location_mappings:
        - { local: "{config_root}/snippets/", remote: "s3://mock-bucket/snippets/" }
  duplicate_check: { depth: 2, key_depths: {}, skip_keys: [] }
```

- The common layer's root is the map holding the include, and its entries take the include's place there.
- An overlay with several includes takes several common layers, and is an overlay in each of their stacks.
- A fragment, a file its modeline marks as one under "Finding the schema", is a common layer, merged into the overlays that include it. A full document included by an overlay is a common layer too, and read alone it is validated as a full document.
- A location no mapping covers, or whose mapped file does not exist, declares every name, as a `declares_every_name` key does, and is an info problem.
- A common layer's own includes are not followed, and each is a problem.

## Paths

Every path in the config is a JSONPath query (RFC 9535) in this subset:

| Step | Selects |
|---|---|
| `$` | the document root, the map that holds the top-level keys |
| `.name` | the key `name` |
| `['name']` | the key `name`, for a key `.name` cannot spell, such as `Fn::GetAtt` |
| `.*`, `[*]` | every child of a map or a list |
| `..name`, `..['name']` | the key `name` at any depth below the path before it |
| `..*`, final only | every node below the path before it, not that node itself |

- A node and everything below it are two entries, `P` and `P..*`.
- An entry's `skip_keys` lists keys a `.*`, `[*]` or `..*` step does not select or descend into.
- In a list of path entries, the path names the entry and appears once.

## Patterns

Every pattern in a `yaml-dsl.yml` is a regular expression in this subset of PCRE syntax, which is what a DSL's definition needs. A pattern beyond the subset has undefined behavior: a reader may read it, reject it, or read it otherwise than another reader.

| Construct | Written |
|---|---|
| a character, or a character escaped | `a`, `\.`, `\$`, `\{`, `\\` |
| a newline | `\n` |
| any character | `.` |
| a character class, with ranges and negation | `[a-z0-9_]`, `[^}\n]` |
| the start and the end of the text | `^`, `$` |
| a group, a non-capturing group, a named group | `(…)`, `(?:…)`, `(?<name>…)` |
| alternation | `a\|b` |
| repetition | `*`, `+`, `?` |
| lookahead and lookbehind | `(?=…)`, `(?!…)`, `(?<=…)`, `(?<!…)` |

A rule reads its named groups by name: a placeholder's `body`, a child value's `field` and `value`, and a reference's `name_group` and `scope_group`.

## YAML tags

A DSL whose YAML tags stand for keys lists them in `tag_keys`; a DSL without it reads tags as YAML does:

| Field | Meaning |
|---|---|
| `tag` | the tag as written, such as `!Ref` |
| `key` | the key the tagged node stands for, such as `Ref` |

- A node carrying a listed tag reads as a map holding that key, the node its value: `!Ref Bucket` reads as `Ref: Bucket`, and `!If [IsProd, a, b]` as `Fn::If: [IsProd, a, b]`.
- Paths and validation read the expanded form, so a short and a long form of one value read alike.
- A reference is known by its syntax, and a reference rule reads a scalar with its tag as written: `!Ref Bucket` is the text `!Ref Bucket`. A scalar that is the value of a listed key reads with that key's tag, so `Ref: Bucket` is the text `!Ref Bucket` too.
- The text keeps the tag as written.

## Scopes

A DSL is a language, and its names live in scopes. Every scope a rule names is declared under `scopes`:

| Field | Meaning |
|---|---|
| `regions` | where the scope's names may be referenced: each path's region is the subtree under every node it selects, in any file of the fold; `$` is all of it |
| `later_items_of_declaring_list` | a name is also visible in the later items of the list that declares it, at any depth inside them |
| `named_by_parent_key` | the mapping key enclosing a declaration is the scope its name is in |
| `builtin_names` | the names of a logical scope |

- A scope named in capitals is logical: the config lists its `builtin_names`, and the word never appears in a document.
- Any other scope is literal: its name is the DSL's own word, and the document declares its names.
- Builtins valid only in some regions are a logical scope of their own, apart from the true globals.

### Declaration rules

A declaration rule says where names are declared: each node its `path` selects is a declaration.

| Field | Meaning |
|---|---|
| `skip_keys` | keys a step does not descend into |
| `exclude_candidates` | keys at the last step that are not declarations |
| `name_source` | where the name is read: the `key`, the scalar `value`, or the `meta_argument` named by `meta_argument_name` of a key such as `http(id=config)`, one name per listed id |
| `declares_every_name` | the key declares every name of the scope, for a scope whose names are defined in a document a reader does not read, such as one whose path holds a placeholder; each name resolves to the key that names the document |
| `key_token` | the part of the key that is the name: `all_words`, `first_word` or `last_word`; `null` for a name not read from the key |
| `name_spelling` | `as_written` or `dashes_as_underscores` |
| `qualified_name_delimiter_mapping` | each delimiter of a declaration's qualified name mapped to what a reference writes in its place, such as `{"/": "_"}`; `{}` for the qualified name as written |
| `scope_name` | the scope declared under `scopes` |

### Reference rules

A reference rule says how names are used. `pattern` is a regular expression with named groups.

| Field | Meaning |
|---|---|
| `positions` | where a reference may stand, below |
| `text_after_name_allowed` | whether text such as a field path may follow the name |
| `scope_name` | the scope it resolves in |
| `scope_group` | the pattern group holding the scope of a `named_by_parent_key` scope; `null` otherwise |
| `name_group` | the group holding the name |

A reference's qualified name is what its scope group and name group hold, the parts that name the declaration it reaches: for a `named_by_parent_key` scope, the parent key and the name; otherwise the name. Text after the name, such as a field path, is not part of it. A declaration's qualified name is its parent key and its name, spelled by its rule's `name_spelling`.

| Position | A reference is |
|---|---|
| `whole_scalar` | the scalar |
| `whole_placeholder` | a placeholder that is the whole scalar |
| `placeholder_in_text` | a placeholder inside longer text |
| `anywhere_in_scalar` | each match inside a scalar |

A key is a scalar: a reference stands in a key as it does in a value, at the positions its rule lists.

### Resolution

- A reference resolves to a builtin of its target scope whose region holds the reference, else to a symbol of that scope, with that name, visible from the reference.
- When several rules read the same text, each is tried in order, and the first that resolves is the reading.
- A declared name that holds a local placeholder is also known by the local's value, spelled by its declaration rule: a name `${local.thing}` whose local is `mock-thing` is also known as `mock_thing` under a rule whose `name_spelling` is `dashes_as_underscores`.
- A local placeholder in a reference's name resolves to the local's value: a referenced name `${local.prefix}_orders` whose local is `mock` is `mock_orders`.
- A reference writes a declaration's qualified name with each delimiter replaced as the declaration rule's `qualified_name_delimiter_mapping` says. Under `{"/": "_"}`, the declaration `mock/main` under the parent key `mock/queue` is referenced with `mock_queue` as its scope and `mock_main` as its name. Two parent keys of a scope, or two names in one scope, that the mapping writes the same way are an error at each.
- An overlay's own declaration wins over the common layer's, as it does in the merge, and an overlay sees no other overlay's declarations.
- A reference in the common layer resolves in the fold of each overlay whose merge keeps it, and is an error unless it resolves in every one of them. An overlay that replaces or deletes the value or key holding it is not asked. When no overlay keeps it, it resolves in the common layer alone.
- It names the declaration it reaches in each of those folds, in `layers.overlay_folders` order.

### Deferred keys

| Key | Holds |
|---|---|
| resolved key | text known when the document compiles, each placeholder in it spliced with a constant |
| deferred key | a value known only when the document is used: a reference that is the whole key, or text holding a placeholder whose value is not a constant; it is resolved when the document is used |

- A builtin is a constant, so a key whose placeholders read builtins is a resolved key.
- A deferred key's references are resolved and checked as any reference is.
- A check a deferred key decides reports nothing, as for a call's result: its name against the map's property rules, the map's required and additional properties, and its value against the schema its name would select.
- A declaration rule reads no name from a deferred key, except a key that reads a loop variable, which declares every name it can spell. A name declared explicitly elsewhere wins, since the loop's values are not known.
- In the body of a loop left to when the document is used, a key that reads a loop variable is a deferred key.

## Locals

A local is a named value. `locals.scope_name` names the scope whose declarations are the DSL's locals; that scope is declared under `scopes` like any other, a declaration rule reads its names from keys, and a reference rule reads them. A DSL without the `locals` block has no locals.

- A local's value is its declaration's value as written, with every local it references replaced by that local's value, resolved recursively in the file's fold.
- An overlay's local wins over the common layer's.
- A local that reaches itself through its references is a problem on its declaration, and its value stays as written.
- A reference to anything other than a local stays as written inside the value.
- A placeholder reading a local inside longer text splices the local's value when it is a constant; a value known only when the document is used, such as a reference to anything other than a local, a call or text holding one, stays a reference to the local.
- A key holding a local placeholder is also known by the local's value.
- `locals.path_separator`, when set, reads the text after a local's name as a path into its value, each step a map key or, where the value is a list, an index counted from 0. The local's reference rule allows text after the name.
- A path steps through the locals a value references and the maps its merges bring in.
- A step the value lacks is an error on the reference: `` `local.defaults` holds no `queues` ``. A step into a value known only when the document is used is no problem.

## Loop variables

A loop declares its loop variables within its body. `loops.scope_name` names the scope whose reference rules read loop variables; that scope is declared under `scopes` like any other. A DSL without the `loops` block reads no loop variables.

| DSL | Rule | A loop variable reads |
|---|---|---|
| CloudFormation | `^(?<name>[A-Za-z0-9]+)` in placeholders, `^!Ref (?<name>…)$` | `${TopicName}`, `&{TopicName}`, `!Ref TopicName` |
| a DSL with a `~` sigil | `^~(?<name>[a-z_][a-z0-9_]*)` as a whole scalar and in placeholders, text after the name allowed | `~item`, `~item.label`, `${~item}` |

- A reference by a rule of the loop scope resolves to the innermost loop around it that declares the variable, before any builtin or symbol.
- A reference by a rule of any other scope never resolves to a loop variable.

## Finding the schema

| Source | Used |
|---|---|
| a `# yaml-language-server: $schema=` modeline | first; its path is relative to the file |
| `schema_search_paths`, a list, `[]` when empty | when the file has no modeline, or the schema it names is missing; each entry is tried in order, and the first whose schema is there is taken; a path is relative to the file, or to the config's folder when it starts with `{config_root}`, its steps may hold `*`, matching any run of characters within one step, and the first file on disk, in path order, is the schema |

A modeline's schema URI also says what the file is, by its fragment:

| Modeline | The file |
|---|---|
| `$schema=<path or URL>` | a full document, validated against the schema |
| `$schema=<path or URL>#` | a fragment whose root is the schema's root |
| `$schema=<path or URL>#<JSON Pointer>` | a fragment whose root is the schema node a JSON Pointer (RFC 6901) names, such as `#/properties/Resources` |

- A fragment is validated against its root node with no key required at any depth. Every other check holds.
- A file whose schema comes from `schema_search_paths` is a full document.
- A pointer naming no node of the schema is a problem on the modeline's line.

- A modeline points at the schema shipped with the grammar version the stack has initialized: an overlay names `.schema/sample.schema.json`, and a common layer names it through the overlay directory that initialized the stack, such as `one/.schema/sample.schema.json`.
- A schema is named by a path or by a URL. A path's steps are separated by `/` on every operating system, and it names a file on the machine, as a `file://` URL does.
- A schema is missing when its source answers that it is not there: a path naming no file, a `*` no file matches, or a URL its source has nothing at. The search does not override a modeline whose schema is there.
- A schema that is there and does not read is a problem where it is named, the modeline's line or the search path's entry, and the search ends.
- When every schema named is missing, the file's modeline line gets a problem, or its first line when it has no modeline.

### Schema URLs

A schema URL names how it is read by its scheme:

| Scheme | The schema |
|---|---|
| `file` | a file on the machine |
| `http`, `https` | what a server answers the link with |
| `s3` | an S3 object, `s3://<bucket>/<key>` |

- A reader reads `file`, `http` and `https` URLs, and the other schemes it supports. A URL of a scheme a reader does not support is a problem where the URL is written.

A schema URL, in a modeline or in `schema_search_paths`, may carry the reader's parameters in its query, each named with the `yaml_dsl_` prefix:

| Parameter | Holds |
|---|---|
| `yaml_dsl_max_age_days` | the whole number of days a downloaded copy is used before it is checked with the server; `0`, or no parameter, fetches the URL each time a stack reading it loads |
| `yaml_dsl_machine_credentials` | `true` reads the URL again with the machine's credentials when the read without them is refused; `false`, or no parameter, reads it without credentials only |

- The reader's parameters are removed before the URL is read. Every other parameter is its protocol's, as written, in its order: a server receives it, and an S3 URL takes `assume_role`.
- Any other `yaml_dsl_` parameter, a max age that is not a whole number, a machine credentials value other than `true` or `false`, or a reader's parameter on a `file` URL, whose file is read each time, is a problem where the URL is written.
- A downloaded copy is kept under the URL without the reader's parameters, with the server's `ETag` and `Last-Modified` and the time the server last sent or confirmed it.
- A copy older than its max age is checked with `If-None-Match`, else `If-Modified-Since`, else a full download. A `304` keeps the copy, and either answer restarts its age.
- An S3 object's copy is checked with its `ETag`.
- Files naming one URL with different max ages share its copy, each judging the copy's age by its own max age.
- When the server does not answer, the kept copy is used.
- A schema its source answers is missing is missing, whatever copy is kept.

A schema URL is read without credentials. One carrying `yaml_dsl_machine_credentials=true` is read in this order, stopping at the first answer that is not refused:

| Link | Read with, in order |
|---|---|
| an S3 URL | no credentials; then the machine's AWS credentials: the AWS environment variables, the profile `AWS_PROFILE` names with its SSO login, or a container's or an instance's role |
| an `http` or `https` link | no credentials; then the `.netrc` entry for the link's host, sent as Basic auth |

- A reader may read the links of a host its own way, with that host's own credentials, such as a git host's release assets read through the host's API.
- An answer is refused when it is 401 or 403; and from S3, when access is denied or the credentials are expired, absent or not valid.
- A schema is missing when the answer is 404, or an S3 key or bucket that is not there.
- `assume_role=<role ARN>` on an S3 URL reads the object as that role, assumed with the machine's AWS credentials.
- An S3 object is read in its bucket's own region.
- `.netrc` is the file `NETRC` names, else the one in the user's home folder. A `.netrc` without an entry for the host gives no credentials.
- A refused credential is reported with where it came from and what renews it.
- Once all credentials are refused, they are read again for the next read, so a renewed login takes effect without a restart.

## JSON Schema drafts

A document schema may declare:

- draft-07
- draft 2019-09
- draft 2020-12

A schema's draft:

- is the one its root `$schema` names;
- is draft-07 when it names none or an older draft;
- is not read when it names any other draft: the modeline line gets an info problem naming the URI and the drafts a reader reads.

## Placeholders

A placeholder splices a value into a scalar or a key, whole or as part of a longer string.

| Field | Meaning |
|---|---|
| `pattern` | the placeholder, whose `body` group is what it holds |
| `escape_prefix` | optional; text written right before a placeholder that keeps it as literal text, such as `$` in `$${HOME}`; the compiled value drops the prefix |
| `unscanned_paths` | the paths whose text belongs to another language, such as shell commands or a Dockerfile, where `${…}` is not the DSL's and is not read; each entry has `path` and `skip_keys` |

- A body is read by the reference rules whose `positions` list a placeholder position: `${local.name}` holds `local.name`, read by a `local` rule, and `${env}` holds `env`, read by a rule in a logical scope such as `GLOBAL`.
- A body may hold placeholders, as far as the `pattern` nests them, each read as a placeholder of its own: `${local.buckets.${region}}` holds `local.buckets.${region}`, read by a `local` rule, and `${region}` inside it.
- Every placeholder is validated. A body no rule reads, text after the name where the rule's `text_after_name_allowed` is `false`, and a position the rule does not list are problems.

## Functions

`function` holds what is generic to calls:

| Field | Meaning |
|---|---|
| `call_result_reference_positions` | the positions from which a name a call declares may be referenced |
| `calls_not_allowed_at` | the paths where a call is a problem, each with `path` and `skip_keys` |
| `marker_function` | the one call shape modeled, below |
| `definitions` | the sources of the function table, merged in order |

`marker_function` is a call written in a key, `<name> <call_marker><function>`:

- `splat_operator` follows the function when the value below is a list of arguments rather than the one argument. `null` states a DSL with no operator, and the function table decides: a function with one argument takes the value whole; one with more takes a list value as its arguments, and any other value as its first.
- `calls_without_name_allowed` says whether a key that is the marker alone is a call with no name, the only key of its map.

| `definitions` source | The table |
|---|---|
| `terraform` | the answer of `terraform metadata functions -json`, run by the reader and ignored when Terraform cannot be invoked |
| `schema` | the table the file's schema publishes at `#/x-yaml-dsl-functions`, none when it publishes none; a malformed one is a problem on the modeline line |

- While a source has not answered the vocabulary is open, and an unknown function is a problem only once every source has.
- A common layer's calls are read with each overlay's function table: a call's problem in an overlay's table is the common layer's, naming the overlays it holds in, as `unknown function only_one (two)`. A common layer whose stack has no overlay files reads its own.
- A key that calls a macro is a macro call, never a function call.
- Every call is checked: its function against the vocabulary, its argument count against the function's arity, and each literal argument against its type. A reference or a call standing as an argument is not typed, a reference written as its tag's key included.
- A call annotation is not part of its key: a document's schema validates the key's field, `message` for `message fn.format*`, and a value a call computes is not checked against the field's type. A macro is expanded before its document is validated. A DSL's schema so describes the document's fields alone, never where a call may stand.

## The function table

A schema publishes a DSL's functions as a mapping of function name to its description, its arguments and what it returns. Its JSON Schema is `schemas/x-yaml-dsl-functions-v<version>.schema.json`.

| Function field | Meaning |
|---|---|
| `description` | what the function does, in markdown |
| `arguments` | its arguments in call order |
| `return` | what it returns: `type`, one of the argument types, and `description`, in markdown; left out, the function returns `void` |
| `macro` | present only on a macro, under Macros; an entry with `macro` takes no `return` |

| Argument field | Meaning |
|---|---|
| `name` | the argument's name |
| `type` | `text`, `number`, `whole_number`, `boolean`, `list`, `map`, `function`, `macro` or `any`; `function` and `macro` hold the name of a table entry of that kind |
| `required` | whether it is required; optional arguments follow the required ones |
| `default` | on an optional argument, the value it takes when a call leaves it out; left out, none |
| `repeated` | whether it takes every remaining value; a repeated argument is last |
| `description` | what the argument holds, in markdown |

Every field but `default`, `return` and `macro` is required.

```json
"x-yaml-dsl-functions": {
  "format": {
    "description": "Makes text from a layout and the operands that fill its verbs, in order.",
    "arguments": [
      { "name": "layout", "type": "text", "required": true, "repeated": false, "description": "The text holding the verbs." },
      { "name": "operands", "type": "any", "required": false, "repeated": true, "description": "The values the verbs write, in order." }
    ],
    "return": { "type": "text", "description": "The layout with each verb written." }
  }
}
```

Terraform's signatures are read into the same table:

| Terraform | Table |
|---|---|
| `string` | `text` |
| `bool` | `boolean` |
| a list, set or tuple | `list` |
| a map or object | `map` |
| `dynamic` | `any` |
| a variadic parameter | a repeated optional argument |
| a function's or parameter's `description` | its `description` |
| a function's `return_type` | its `return.type`, with no `description` |

## The format function

`format` is the one function the standard defines: text made from a layout and the operands that fill its verbs, in order. A tool that computes `format` computes it as stated here; its table entry is the one above.

### Grammar

The grammar is written in EBNF: juxtaposition is sequence, `|` alternation, `[ ]` option, `{ }` repetition, `…` a range of characters, and `.` ends a production. A lowercase production is a single character.

```ebnf
Layout     = { Text | Percent | Verb } .
Text       = textCharacter { textCharacter } .
Percent    = "%" "%" .
Verb       = "%" { Flag } [ Width ] [ DateFormat ] [ Precision ] Letter .
Flag       = "-" | "+" | "0" .
Width      = nonZeroDigit { digit } .
Precision  = "." { digit } .
Letter     = "s" | "q" | "v" | "d" | "x" | "X" | "f" | "u" | "l" | "A" | "B" | "C" .

DateFormat     = "{" { dateText | Percent | DateVerb } [ "|" TimeOffset ] "}" .
DateVerb       = "%" { Flag } [ Width ] [ Precision ] DateLetter .
DateLetter     = "Y" | "y" | "m" | "d" | "H" | "M" | "S" | "L" | "z" .
TimeOffset     = "Z" | TimeNumOffset .
TimeNumOffset  = ( "+" | "-" ) digit digit ":" digit digit .

nonZeroDigit = "1" … "9" .
digit        = "0" … "9" .
```

| Character | Is |
|---|---|
| `textCharacter` | any character but `%` |
| `dateText` | any character but `%`, `\|` and `}` |

The verb's parts:

| Part | Holds |
|---|---|
| `Flag` | `-` pads on the right; `+` always writes a number's sign; `0` pads with leading zeros, after the sign |
| `Width` | the fewest characters written, padded with spaces on the left; at most 1000 |
| `Precision` | for a text verb, the most characters of the operand read; for `%f`, the digits after the decimal point, 6 where left out; for `%B`, as it states; for `%C`, the digits of a second its operand counts in, `0` to `9`: `.3` for milliseconds, `.6` for microseconds, `.9` for nanoseconds, seconds where left out; `.` alone is 0; at most 1000 |
| `DateFormat` | the time's parts, each written by its `DateVerb`, the text between them, and the offset from UTC the time is written at |
| `TimeOffset` | `Z` for UTC, or a `TimeNumOffset`; UTC where left out |
| `TimeNumOffset` | a sign, the hours `00` to `23`, `:` and the minutes `00` to `59`, such as `+08:00`; `+00:00` is UTC, and `-00:00` is UTC with the local offset unknown |

Width and precision count Unicode code points.

### Verbs

Each `Verb` takes the next operand, and a `Percent` writes a percent sign and takes none. An operand is text, a whole number, a number or a boolean. A number with no fraction from -2^63 up to 2^63 is a whole number, wherever a whole number is read; a whole number is also a number.

Each verb, the operand it takes, what it writes, and the parts it reads; a part it does not read is a problem:

| Verb | Operand | Writes | `Flag` | `Width` | `Precision` | `DateFormat` |
|---|---|---|---|---|---|---|
| `%s` | text | the text | `-` | read | read | none |
| `%q` | text | the text in double quotes: `"` and `\` after a backslash; U+0007, U+0008, U+000C, U+000A, U+000D, U+0009 and U+000B as `\a`, `\b`, `\f`, `\n`, `\r`, `\t` and `\v`; the other control characters below U+0080 as `\x` and two digits; those from U+0080 to U+009F as `\u` and four | `-` | read | read | none |
| `%v` | text, a whole number or a boolean | text as `%s`, a whole number as `%d`, a boolean as `true` or `false` | `-` | read | none | none |
| `%d` | a whole number | base 10 | `-`, `+`, `0` | read | none | none |
| `%x` | a whole number or text | base 16, with lower-case letters; text as its UTF-8 bytes, two digits each | `-`, `0` | read | none | none |
| `%X` | a whole number or text | base 16, with upper-case letters; text as its UTF-8 bytes, two digits each | `-`, `0` | read | none | none |
| `%f` | a number | a decimal point and no exponent, its exact binary value rounded half to even | `-`, `+`, `0` | read | read | none |
| `%u` | text | the text upper-cased | `-` | read | read | none |
| `%l` | text | the text lower-cased | `-` | read | read | none |
| `%A` | text | the text with each `/` as `_` | `-` | read | read | none |
| `%B` | text | the text whole where it fits the precision, else `-` and its last characters, one fewer than the precision | `-` | read | required, at least 1 | none |
| `%C` | a number, a time since the Unix epoch in seconds, or in the digits of a second its precision states | the time at its date format's offset, as its date format writes it, in the years `0000` to `9999` of the proleptic Gregorian calendar | `-` | read | read, `0` to `9` | required |

- Upper and lower case are Unicode's simple case mappings, one character to one, in the Unicode version the language's runtime carries.
- A verb added to the format function takes the next capital letter no verb holds.

### Date verbs

Each date verb in a `%C` date format, what it writes, and the parts it reads; a part it does not read is a problem:

| `DateVerb` | Writes | `Flag` | `Width` | `Precision` |
|---|---|---|---|---|
| `%Y` | the year, `0` to `9999` | `-`, `0` | read | none |
| `%y` | the year's last two digits as a number, `0` to `99` | `-`, `0` | read | none |
| `%m` | the month, `1` to `12` | `-`, `0` | read | none |
| `%d` | the day of the month, `1` to `31` | `-`, `0` | read | none |
| `%H` | the hour, `0` to `23` | `-`, `0` | read | none |
| `%M` | the minute, `0` to `59` | `-`, `0` | read | none |
| `%S` | the second, `0` to `59` | `-`, `0` | read | none |
| `%L` | the millisecond, `0` to `999`: the whole milliseconds of the second's fraction, never rounded up | `-`, `0` | read | none |
| `%z` | the offset: `Z` for `Z` and `+00:00`, `-00:00` for `-00:00`, else the `TimeNumOffset`, such as `+08:00` | `-` | read | none |

A date verb's parts mean what a verb's do: `%m` writes `1`, `%2m` writes ` 1`, and `%02m` writes `01`.

### Problems

The layout's problems are read before the operands', and the first one is reported:

- a layout the grammar does not read, such as one that ends inside a verb;
- a part a verb or a date verb does not read, a required part left out or below its least, and a `%C` precision over `9`;
- a width or a precision over 1000;
- a `TimeNumOffset` whose hours are over `23` or minutes over `59`;
- an operand of a kind its verb does not write, a number that is not finite among them;
- a `%C` time outside its years;
- more verbs than operands, and more operands than verbs.

### Examples

| Layout | Operands | Text |
|---|---|---|
| `deploying to %s` | `mock-env` | `deploying to mock-env` |
| `%u-%03d` | `mock`, `7` | `MOCK-007` |
| `mock_%A` | `services/mock-api` | `mock_services_mock-api` |
| `%.12B` | `mock-session-name` | `-ession-name` |
| `checked %{%Y-%02m-%02d}C` | `1794471964` | `checked 2026-11-12` |
| `%{%Y-%02m-%02d %02H:%02M:%02S}C` | `1794471964` | `2026-11-12 08:26:04` |
| `%{%Y-%02m-%02d %02H:%02M %z\|+08:00}C` | `1794471964` | `2026-11-12 16:26 +08:00` |
| `%{%02H:%02M\|-05:00}C` | `1794471964` | `03:26` |
| `%{%Y-%02m-%02dT%02H:%02M:%02S%z}C` | `1794471964` | `2026-11-12T08:26:04Z` |
| `%{%m/%d/%Y %H:%02M}C` | `1767225600` | `1/1/2026 0:00` |
| `%{%02H:%02M:%02S.%03L}C` | `1794471964.25` | `08:26:04.250` |
| `%{%02H:%02M:%02S.%03L}.3C` | `1794471964250` | `08:26:04.250` |

## Macros

A function computes a value when the document is used. A macro is expanded by the DSL's preprocessor before then, as a C macro is, and its expansion is what is read: validated, declared, referenced. A macro is an entry of the function table with a `macro` object, documented and called as a function is.

A reader follows the preprocessing, so it reads the document as it will be: an expansion's entries are validated where they land, the names they spell are declared there, and a reference to such a name resolves to the source that spells it. A `merge` and a `loop` are the kinds whose arguments may be left to when the document is used: a merge's content that references anything but a local is merged then, so a reader merges the locals' values and reads the rest as unknown; a loop whose collection does so is repeated then.

| `macro` field | Holds |
|---|---|
| `kind` | what the preprocessor does with a call, below |
| `name_suffix_pattern` | the regular expression of the text after the macro's name that keeps sibling calls distinct; left out, nothing follows the name |
| `unmarked_key_paths` | the keys that call the macro without the call marker; left out, none |
| `merge_behavior` | on a `merge` macro, and required there: `shallow` replaces a key's value whole, `deep` merges nested maps key by key, `join` takes each key once, so a key that both the holding map and a content set is a problem |
| a role, below | the name of the entry's argument that plays the role |

| `kind` | Roles | Expands to |
|---|---|---|
| `function_call` | `callee`, a `text`, `function` or `macro`; `callee_arguments`, a `map`, left out when the callee takes none | a call of the macro or function the callee names, the callee arguments its arguments by name |
| `merge` | `content`, a `text` location or a `map`, repeated for contents merged in order | the map holding the call, combined with the contents by `merge_behavior` |
| `loop` | `loop_variables`, a `text` or a `list` of one or two loop variables; `collection`, a `list` or a `map`; `body`, a `map` or a `list` | the body once per item of the collection, its loop variables bound: one variable to the item, two to the item's key or index and its value |
| `transform` | none | the map holding the call, rewritten by the macro |

- A role names one of the entry's arguments, so arguments sit in whatever order the DSL writes them. An argument no role names is one a reader does not read.
- A call binds its arguments by name when its value is a map holding argument names, by position when it is a list, and otherwise as the first argument, and its arguments are checked as they bind.
- An entry whose roles are missing, name no argument, or name an argument of the wrong type is a problem on the modeline line. Only a `merge` macro's content may be repeated.

### Calls

- A macro is called as a function is, through `marker_function` or its tag through `tag_keys`, and also by a key at one of its `unmarked_key_paths`.
- A function yields a value, so its call stands where a value does. A macro yields entries, so its call may stand as a whole key among siblings. YAML refuses two equal keys in one map, so the text `name_suffix_pattern` matches keeps sibling calls distinct; a reader reads nothing from it.
- A loop's result lands where its call stands:

  | Call | A map body | A list body |
  |---|---|---|
  | with a name, `<name> <call_marker><function>` | a map under the name | a list under the name |
  | with no name | its entries among the holding map's | the holding map's value, the call its only key |

- A map body yields its entries once per item. A list body holds one element and yields it once per item.
- A map collection's items are its values in key order, and two loop variables bind its keys to the first.
- A call that leaves out an optional argument binds the argument's `default`, so a loop with no loop variables argument binds the default loop variables.
- A `function_call`'s value binds its arguments by name, or is the callee's name alone, or is a list holding one call per item.
- A call whose name only a function or only a macro holds calls that one.
- A function and a macro of one name, from two of a DSL's `definitions`, are both kept, and a call tells them apart by syntax: written in its macro kind's usage pattern, it calls the macro, and otherwise the function. A `merge` macro's pattern is a whole key.
- A callee the table does not hold is one the DSL's users define, such as a CloudFormation macro registered by `AWS::CloudFormation::Macro`, and is not a problem.

### Evaluation

A macro is expanded when every input resolves to a constant: a literal, or a local holding one. An input with no value in the files, such as a CloudFormation parameter, leaves the expansion unknown:

| `kind` | Input unknown |
|---|---|
| `function_call` | the call is checked against the macro's own entry alone |
| `merge` | a location no `location_mappings` entry covers, or whose file does not exist, declares every name, as a `declares_every_name` key does, and is an info problem; a content left to when the document is used supplies every field the holding map requires |
| `loop` | the body is checked once, each loop variable bound to its own name; a key in it that names a loop variable declares every name it can spell, so `Topic${TopicName}` declares `TopicA`, and a reference to such a name is not a problem |
| `transform` | always: the map holding the call is checked as written |

### What an expansion gives

- The holding map validates with the expansion in place.
- A loop's body is read at the position its entries land: their schema is the holding map's.
- A problem in one item's expansion is reported at the body's source, naming the item; one every item shares is reported once.
- A loop variable is a name the loop declares within its body, read by the reference rules of the loop scope (see Loop variables); an inner loop's variable hides an outer one of the same name.
- The names an expansion declares are declared where they land.
- A merge whose content is at a location is an include, its location mapped by `layers.overlay_includes`.
- A merge's contents are merged in order, and the holding map's own keys over them. A content that is a local, or a path into one, is read as that value in the fold, whichever layer declares it, and a name it declares resolves to the key the local writes.
- A problem in what a content supplies is reported at the call's key.
- A key in a local a merge reads is read at the position it lands: its schema is that of the maps it lands in, at the same path under each.
- One fold merging a local into maps whose schemas differ is an error at each of those merge calls, the targets listed by schema: `` `local.defaults` is merged into maps with different schemas: `queue.{orders,payments}` and `topic.alerts` ``. The common layer is checked in each overlay's fold, its targets read as `dev:queue.orders`. The local itself is no problem.
- A loop's collection may be a list a local holds, or a path into a local that holds one.
- A loop whose collection references anything but a local is left to when the document is used, its body as written with each loop variable read as itself. A call of it with no name is the only key of its map.
- Each key of a map body reads a loop variable. A key that reads none is a warning at the key, since every pass writes the same key, and declares no name: `` the loop body's key `mock_queue` reads no loop variable, so every pass writes the same key ``.

## Templates

A template is a DSL's document with actions in it, which a rendering tool fills in. Until it is rendered, a template need not be valid YAML. `yaml-dsl.yml` declares template languages beside its DSLs, under `templates`, each one a template language of one DSL.

| Field | Meaning |
|---|---|
| `id` | the template language's id |
| `dsl` | the id of the DSL whose documents it templates; a template reads that DSL's scopes, declarations, references, placeholders, functions, locals and layers |
| `file_includes`, `file_excludes` | which files are templates, as for a DSL; a file that both a DSL and a template language claim is a template |
| `delimiters` | `left` and `right`, the text an action starts and ends with |
| `conditional` | `if`, `else_if`, `else` and `end`, the word each part of a conditional starts with |
| `loop` | `start`, the pattern a loop's opening action matches, its `variables` group the loop variables the loop binds, separated by `, `; `end`, the word its closing action starts with; `variable`, the pattern of a loop variable inside an action |
| `variable` | the pattern of a template variable inside an action: a value the rendering tool supplies |
| `schema_search_paths` | where a template's schema is, as for a DSL; a template's modeline is not read, since it names the schema of the rendered document |

```yaml
templates:
  - id: sample-template
    dsl: sample
    file_includes: ["{config_root}/templates/**"]
    file_excludes: []
    delimiters: {left: "[[", right: "]]"}
    conditional: {if: "if", else_if: "else if", else: "else", end: "end"}
    loop:
      start: "^for (?<variables>\\$[a-z_]+(, \\$[a-z_]+)?) in "
      end: "end"
      variable: "\\$[a-z_]+"
    variable: "\\.[a-z_][a-z0-9_.]*"
    schema_search_paths: ["{config_root}/schemas/sample.schema.json"]
```

### Reading a template

- An action is the text from a `left` delimiter to the first `right` delimiter after it. Its body is the text between them, the spaces around it left out.
- An action is a directive when its body is a conditional's word or the loop's `end`, or starts with one of them followed by a space, or matches the loop's `start` from its first character. The longest word that fits is read, so `else if` is never read as `else`.
- Before the YAML is parsed, each character of an action but a line break is replaced by `_`, which is valid in YAML wherever the action stands, so every line and column keeps its place. A directive's characters are replaced by spaces instead, so a directive alone on its line leaves it blank.
- An action standing as a whole value is a value known only when the template is rendered; an action inside text or a key makes that text known only then. A check that such a value would decide reports nothing, as for a call's result.
- The YAML structure is written in the template: an action fills a value, a key or text, never indentation or a list's `-`.
- A template variable is text inside an action that `variable` matches, a match of no text being none, where the loop's `variable` does not match the same text. The rendering tool supplies its value, so it binds nothing and is never a problem.
- What an action holds beyond a conditional's word, a loop's `start`, a loop variable and a template variable is the rendering tool's, and is not read.
- A closing word closes the innermost conditional or loop left open, when it is that one's `end`. Any other closing word closes nothing, and is a problem at its directive: `` `[[ endif ]]` does not close `[[ for $region in .mock_regions ]]` ``.

### Conditionals

- `if` opens a conditional, any number of `else_if` and at most one `else` divide it into branches, and `end` closes it. Conditionals nest.
- Every branch is read and validated, since a reader does not decide the condition.
- A key repeated across the branches of one conditional is not a duplicate.
- A directive with no conditional or loop to belong to, an `else` before an `else_if`, and a conditional left open are problems at the directive.

### Loops

- A loop's body is read once, and its opening action binds the loop variables its `variables` group names.
- A loop variable is text inside an action that the loop's `variable` matches, a match of no text being none. It resolves to the innermost loop around it that binds the variable, and one no loop around it binds is a problem.
- A loop left open is a problem at its opening directive.

```yaml
[[ if .mock_enabled ]]
mock-queue:
  name: "[[ .mock_id ]]-orders"
  regions:
[[ for $region in .mock_regions ]]
    - "[[ $region ]]"
[[ end ]]
[[ end ]]
```

## What the workspace defines

```yaml
version: "1"
dsls:
  - id: sample
    file_includes: ["**/sample.yml"]
    file_excludes: []
    schema_search_paths:
      - .schema/sample.schema.json
      - dev/.schema/sample.schema.json
    layers:
      overlay_folders: [dev, staging]
      common_layer_discovery: ancestor
      common_layer_files:
        sample.yml: ["{concern}.sample.yml", sample.yml]
      duplicate_check:
        depth: 2
        key_depths: {}
        skip_keys: [schema_version]
    placeholder:
      pattern: "\\$\\{(?<body>[^}\\n]*)\\}"
      unscanned_paths: []
    function:
      definitions: [terraform]
      call_result_reference_positions: [whole_scalar]
      calls_not_allowed_at:
        - { path: "$.*", skip_keys: [] }
        - { path: "$.cloud", skip_keys: [] }
        - { path: "$.cloud..*", skip_keys: [] }
      marker_function:
        call_marker: fn.
        splat_operator: "*"
        calls_without_name_allowed: true
    locals:
      scope_name: local
      path_separator: "."
    loops:
      scope_name: LOOP
    validator:
      child_values_from_parent_key:
        - pattern: '^(?<field>[a-z][a-z0-9_]*) (?<value>[a-z0-9-]+)$'
    formatter:
      indent_spaces: 2
      list_items_indented: true
      flow_list_max_items: 2
      flow_map_max_items: 0
      flow_max_line_length: 80
      inline_comment_spaces: 2
      key_sort_orders:
        - path: "$.locals"
          skip_keys: []
          order: alphabetical
          first_keys: []
          last_keys: []
        - path: "$.*.*"
          skip_keys: [cloud, locals, outputs]
          order: significance
          first_keys: [name]
          last_keys: []
        - path: "$..*"
          skip_keys: [locals]
          order: significance
          first_keys: []
          last_keys: []
        - path: "$"
          skip_keys: []
          order: significance
          first_keys:
            - schema_version
            - env
            - cloud
            - locals
          last_keys: [data_source, outputs]
      list_sort_orders:
        - path: "$..*"
          skip_keys: []
          order: alphabetical
      blank_lines_between_entries:
        - path: "$"
          skip_keys: []
          blank_lines: 1
        - path: "$.*"
          skip_keys: [cloud, data_source, locals, outputs]
          blank_lines: 1
        - path: "$..*"
          skip_keys: []
          blank_lines: 0
    scopes:
      GLOBAL:
        regions: ["$"]
        later_items_of_declaring_list: false
        named_by_parent_key: false
        builtin_names: [env, region]
      ENTRY:
        regions: ["$"]
        later_items_of_declaring_list: false
        named_by_parent_key: true
        builtin_names: []
      local:
        regions: ["$"]
        later_items_of_declaring_list: false
        named_by_parent_key: false
        builtin_names: []
      LOOP:
        regions: ["$"]
        later_items_of_declaring_list: false
        named_by_parent_key: false
        builtin_names: []
    declarations:
      - path: "$.locals.*"
        skip_keys: []
        exclude_candidates: []
        name_source: key
        key_token: first_word
        name_spelling: as_written
        qualified_name_delimiter_mapping: {}
        meta_argument_name: null
        declares_every_name: false
        scope_name: local
      - path: "$.*.*"
        skip_keys: [cloud, locals, outputs]
        exclude_candidates: []
        name_source: key
        key_token: last_word
        name_spelling: dashes_as_underscores
        qualified_name_delimiter_mapping: {}
        meta_argument_name: null
        declares_every_name: false
        scope_name: ENTRY
    references:
      - pattern: "^ref (?<type>[a-z0-9_]+)\\.(?<name>[a-z0-9_${}]+)"
        positions: [whole_scalar]
        text_after_name_allowed: true
        scope_name: ENTRY
        scope_group: type
        name_group: name
      - pattern: "^local\\.(?<name>[a-z0-9_]+)"
        positions: [whole_scalar, whole_placeholder, placeholder_in_text]
        text_after_name_allowed: true
        scope_name: local
        scope_group: null
        name_group: name
      - pattern: "^~(?<name>[a-z_][a-z0-9_]*)"
        positions: [whole_scalar, whole_placeholder, placeholder_in_text]
        text_after_name_allowed: true
        scope_name: LOOP
        scope_group: null
        name_group: name
      - pattern: "^(?<name>[a-z_]+)$"
        positions: [whole_placeholder, placeholder_in_text]
        text_after_name_allowed: false
        scope_name: GLOBAL
        scope_group: null
        name_group: name
  - id: pipeline
    file_includes: ["**/pipelines.yml"]
    file_excludes: []
    schema_search_paths:
      - .terraform/modules/pipelines/schema.json
    placeholder:
      pattern: "\\$\\{(?<body>[^}\\n]*)\\}"
      unscanned_paths:
        - { path: "$.build", skip_keys: [] }
        - { path: "$.build..*", skip_keys: [] }
    formatter:
      indent_spaces: 2
      list_items_indented: true
      flow_list_max_items: 2
      flow_map_max_items: 0
      flow_max_line_length: 80
      inline_comment_spaces: 2
      key_sort_orders: []
      list_sort_orders: []
      blank_lines_between_entries: []
    scopes:
      BRANCH:
        regions: ["$.branches.deployment_target_env"]
        later_items_of_declaring_list: false
        named_by_parent_key: false
        builtin_names: [branch]
      ENV_VAR_GLOBAL:
        regions: ["$.container.environment"]
        later_items_of_declaring_list: false
        named_by_parent_key: false
        builtin_names: [ENVIRONMENT, VERSION]
      GLOBAL:
        regions: ["$"]
        later_items_of_declaring_list: false
        named_by_parent_key: false
        builtin_names: [env, region]
    declarations: []
    references:
      - pattern: "^(?<name>[a-z_]+)$"
        positions: [whole_placeholder, placeholder_in_text]
        text_after_name_allowed: false
        scope_name: GLOBAL
        scope_group: null
        name_group: name
      - pattern: "^(?<name>[a-z_]+)$"
        positions: [whole_placeholder, placeholder_in_text]
        text_after_name_allowed: false
        scope_name: BRANCH
        scope_group: null
        name_group: name
      - pattern: "^(?<name>[A-Z_]+)$"
        positions: [whole_placeholder, placeholder_in_text]
        text_after_name_allowed: false
        scope_name: ENV_VAR_GLOBAL
        scope_group: null
        name_group: name
  - id: test
    file_includes: ["**/*.yml"]
    file_excludes: ["**/protocols/**"]
    schema_search_paths: []
    placeholder:
      pattern: "\\$\\{(?<body>[^}\\n]*)\\}"
      unscanned_paths: []
    function:
      definitions: [schema]
      call_result_reference_positions: [whole_placeholder, placeholder_in_text]
      calls_not_allowed_at: []
      marker_function:
        call_marker: fn.
        splat_operator: "*"
        calls_without_name_allowed: false
    locals:
      scope_name: local
    formatter:
      indent_spaces: 2
      list_items_indented: true
      flow_list_max_items: 2
      flow_map_max_items: 0
      flow_max_line_length: 80
      inline_comment_spaces: 2
      key_sort_orders: []
      list_sort_orders: []
      blank_lines_between_entries: []
    scopes:
      GLOBAL:
        regions: ["$"]
        later_items_of_declaring_list: false
        named_by_parent_key: false
        builtin_names: [env, region]
      local:
        regions: ["$"]
        later_items_of_declaring_list: false
        named_by_parent_key: false
        builtin_names: []
      protocol:
        regions: ["$"]
        later_items_of_declaring_list: false
        named_by_parent_key: false
        builtin_names: []
      setup:
        regions: ["$.cases", "$.teardown"]
        later_items_of_declaring_list: false
        named_by_parent_key: false
        builtin_names: []
      step:
        regions: []
        later_items_of_declaring_list: true
        named_by_parent_key: false
        builtin_names: []
    declarations:
      - path: "$.cases[*].steps[*].*"
        skip_keys: []
        exclude_candidates: []
        name_source: meta_argument
        key_token: null
        name_spelling: as_written
        qualified_name_delimiter_mapping: {}
        meta_argument_name: id
        declares_every_name: false
        scope_name: step
      - path: "$.locals.*"
        skip_keys: []
        exclude_candidates: []
        name_source: key
        key_token: first_word
        name_spelling: as_written
        qualified_name_delimiter_mapping: {}
        meta_argument_name: null
        declares_every_name: false
        scope_name: local
      - path: "$.protocols.*.messages"
        skip_keys: []
        exclude_candidates: []
        name_source: key
        key_token: all_words
        name_spelling: as_written
        qualified_name_delimiter_mapping: {}
        meta_argument_name: null
        declares_every_name: true
        scope_name: protocol
      - path: "$.setup[*].id"
        skip_keys: []
        exclude_candidates: []
        name_source: value
        key_token: null
        name_spelling: as_written
        qualified_name_delimiter_mapping: {}
        meta_argument_name: null
        declares_every_name: false
        scope_name: setup
    references:
      - pattern: "^(?<name>[a-z_]+)$"
        positions: [whole_placeholder, placeholder_in_text]
        text_after_name_allowed: false
        scope_name: GLOBAL
        scope_group: null
        name_group: name
      - pattern: "^local\\.(?<name>[a-z0-9_]+)$"
        positions: [whole_placeholder, placeholder_in_text]
        text_after_name_allowed: false
        scope_name: local
        scope_group: null
        name_group: name
      - pattern: "(?<![A-Za-z0-9_./])protocol\\.(?<name>[a-z0-9_]+)"
        positions: [anywhere_in_scalar]
        text_after_name_allowed: true
        scope_name: protocol
        scope_group: null
        name_group: name
      - pattern: "^setup\\.(?<name>[a-z0-9_]+)"
        positions: [whole_placeholder, placeholder_in_text]
        text_after_name_allowed: true
        scope_name: setup
        scope_group: null
        name_group: name
      - pattern: "^step\\.(?<name>[a-z0-9_]+)"
        positions: [whole_placeholder, placeholder_in_text]
        text_after_name_allowed: true
        scope_name: step
        scope_group: null
        name_group: name
templates:
  - id: sample-template
    dsl: sample
    file_includes: ["{config_root}/templates/**"]
    file_excludes: []
    delimiters: {left: "[[", right: "]]"}
    conditional: {if: "if", else_if: "else if", else: "else", end: "end"}
    loop:
      start: "^for (?<variables>\\$[a-z_]+(, \\$[a-z_]+)?) in "
      end: "end"
      variable: "\\$[a-z_]+"
    variable: "\\.[a-z_][a-z0-9_.]*"
    schema_search_paths: ["{config_root}/schemas/sample.schema.json"]
```

- `version` is the config format, read by the reader of that version.
- A block left out is a feature the DSL does not have: `layers` is a DSL's composition of a common layer and its overlays.
- A file matching two DSLs is reported and claimed by neither. Other YAML is untouched.

- A file belongs to the config of the deepest folder holding it, and only that config's DSLs are matched against it. A file none of them claims stays YAML; a shallower config is not consulted.
- A path or glob in a config may start with `{config_root}`, the config's folder. Every other one keeps its meaning: a glob matches a file's path, and a file path is relative to the file being read.
- `{config_root}` anchors a glob at the config's folder, `{config_root}/*.yaml` a YAML file directly in it and `{config_root}/**/*.yaml` one at any depth, and a file path at the same folder, `{config_root}/schemas/sample.schema.json` one file from every depth.
- A config in a folder of its own makes that folder one language: `file_includes` of `{config_root}/**/*.yaml` and `{config_root}/**/*.yml` claims every YAML file under it, whatever its name.
- A `yaml-dsl.yml` is a config, never a DSL file, whatever globs match it.
