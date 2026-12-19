# features - Prodio feature record library

One job: store one canonical record per Prodio feature domain (`01` through `10`), each stamped from `../_templates/feature-record.md`.

## Record Lifecycle
- `planned` -> `designing` -> `in-progress` -> `verified`

## Index
Never hand-edit `_index.md`. Rebuild it after adding or changing any feature record:
`python3 -I _tools/index.py features`

## Check
Every record carries YAML frontmatter (`type`, `id`, `title`, `description`, `status`, `priority`, `crates`) and resolves cleanly under `python3 -I _tools/links.py`.
