# Qualified names

`mock-resources`, a DSL of resources whose types are parent keys holding a slash, `mock/key` and `mock/queue`, and whose names may hold one too. `resources.yml` is the document.

| Where | What it shows | Specification |
|---|---|---|
| `mock/key` and `mock/queue` | parent keys of `ENTRY`, a scope named by its parent key | Scopes |
| `team/orders` | a name holding a slash | Declaration rules |
| `qualified_name_delimiter_mapping` in `yaml-dsl.yml` | a `/` in a parent key or a name is written `_` in a reference | Declaration rules |
| `ref mock_key.team_orders.arn` | names the declaration `team/orders` under `mock/key`, with text after the name, `.arn` | Reference rules, Resolution |
