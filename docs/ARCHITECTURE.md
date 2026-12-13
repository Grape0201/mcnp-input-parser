# Architecture & Module Structure (`mcnp-input-parser`)

This document provides an overview of the `mcnp-input-parser` crate design, the responsibilities of each file under `src/`, and the key public types and functions.

Related documentation:
- [SUPPORTED_CARDS.md](./SUPPORTED_CARDS.md) — List of supported MCNP syntax, Block 1–3 cards, and parameters
- [VALIDATION_ERRORS.md](./VALIDATION_ERRORS.md) — Reference of detectable syntax and semantic error/warning codes

---

## 1. Processing Pipeline

MCNP input text is processed from preprocessing through parsing, validation, analysis, and LSP/CLI output via the following unidirectional data flow:

```text
MCNP input text (&str)
  │
  ▼  preprocess.rs
PreprocessedInput (message / title / cell_cards / surface_cards / data_cards / blank line info)
  │
  ▼  parser/*  (+ lexer.rs, shortcut.rs)
McnpInput (AST: ast.rs) + CardLineSpans (line number map: parse.rs)
  │
  ├─▶ validate/*   ──▶ Vec<ValidationError> (semantic validation & cross-references)
  │
  └─▶ analysis/*   ──▶ ValidationReport / SymbolsReport / InspectReport / ResolvedCursorTarget
         │
         ├─▶ main.rs        (CLI: --validate, --symbols, --inspect, --template, --lsp, etc.)
         └─▶ lsp.rs         (LSP server: diagnostics, hover, goto-definition, references, symbols, completion)
```

---

## 2. Core & Shared Infrastructure (`src/*.rs`)

| File | Role | Key Public Types & Functions |
| :--- | :--- | :--- |
| [`src/lib.rs`](../src/lib.rs) | Library crate root. Exposes submodules and re-exports top-level parsing, validation, analysis, and template APIs. | Re-exports from `parse`, `validate`, `analysis`, and `templates` |
| [`src/parse.rs`](../src/parse.rs) | Parsing orchestrator. Connects preprocessing with Block 1–3 parsers and provides both strict and lossy parsing. | `ParseError`, `CardLineSpans`, `LossyParseResult`, `parse_mcnp_input`, `parse_mcnp_input_lossy` |
| [`src/ast.rs`](../src/ast.rs) | AST type definitions representing the full MCNP input and all Block 1–3 cards (with `Serialize` / `Deserialize`). | `McnpInput`, `Entry`, `Particle`, `CellCard`, `CellDefinition`, `GeometryExpr`, `CellParam`, `SurfaceCard`, `SurfaceKind`, `BoundaryCondition`, `SdefParam`, `SiCard`, `SpSbCard`, `DsCard`, `DoseCard`, `FmCard`, `FmeshCard`, `DataCard` |
| [`src/preprocess.rs`](../src/preprocess.rs) | Line-oriented preprocessing. Splits into 3 blocks on blank lines, strips `c` comment lines and `$` inline comments, joins 5-space / `&` continuations, and detects extra blank lines or ignored cards after the 3rd blank line. | `LogicalCard`, `PreprocessedInput`, `is_comment_line`, `is_indented_continuation`, `strip_inline_comment`, `preprocess_mcnp` |
| [`src/lexer.rs`](../src/lexer.rs) | `nom`-based token and numeric primitive parsers. Parses Fortran scientific notation without `e`/`E` (e.g., `1.5-3`) and particle designators (`:n,p`). | `ws0`, `ws1`, `sep0`, `sep1`, `is_token_boundary`, `mcnp_u32`, `mcnp_i32`, `mcnp_float`, `particle_designators`, `raw_token`, `kw` |
| [`src/shortcut.rs`](../src/shortcut.rs) | Parsing and expansion of MCNP input shortcuts (`nR`/`R`, `nI`/`I`, `nILOG`/`ILOG`, `xM`, `nJ`/`J`). | `ShortcutItem`, `shortcut_item`, `expand_shortcut_items`, `parse_expanded_entries`, `parse_expanded_floats` |
| [`src/templates.rs`](../src/templates.rs) | Holds minimal working skeletons (`skeleton-sdef`, `skeleton-kcode`) and card-specific syntax snippets for CLI `--template` and AI agents. | `TemplateTopic`, `list_templates`, `get_template` |

---

## 3. Parsing (`src/parser/`)

Converts logical card strings from Blocks 1–3 into AST nodes using `nom` combinators.

| File | Role | Key Functions |
| :--- | :--- | :--- |
| [`src/parser/mod.rs`](../src/parser/mod.rs) | Exports the `parser` submodules. | `cell`, `data`, `source`, `surface`, `tally` |
| [`src/parser/cell.rs`](../src/parser/cell.rs) | Block 1 (Cell card) parser. Parses boolean geometry expressions with operator precedence (`#` complement > space intersection > `:` union), `LIKE n BUT`, macrobody facets (`-10.1`), and cell parameters. | `parse_union_expr`, `parse_cell_card`, `parse_cell_card_complete` |
| [`src/parser/surface.rs`](../src/parser/surface.rs) | Block 2 (Surface card) parser. Parses `*`/`+` boundary conditions, transform / periodic boundary IDs, planes, spheres, cylinders, cones, tori, macrobodies, and `Custom` mnemonics. | `parse_surface_card`, `parse_surface_card_complete` |
| [`src/parser/data.rs`](../src/parser/data.rs) | Block 3 (Data card) dispatcher and parsers for materials, variance reduction, physics, control, and criticality cards. Falls back to `DataCard::Generic` for unsupported cards. | `parse_data_card`, `parse_data_card_complete` (internally calls `parse_material_body`, `parse_wwg_body`, `parse_ww_mesh_body`, `parse_cut_body`, `parse_kcode_body`, `parse_ksrc_body`, `parse_nps_body`, etc.) |
| [`src/parser/source.rs`](../src/parser/source.rs) | Parsers for fixed-source and distribution cards. | `parse_sdef_body`, `parse_si_body`, `parse_sp_sb_body`, `parse_ds_body`, `parse_sc_body` |
| [`src/parser/tally.rs`](../src/parser/tally.rs) | Parsers for standard tallies, detector tallies, dose conversion, tally modifiers, and mesh tallies. | `parse_standard_tally_body`, `parse_detector_tally_body`, `parse_dose_body`, `parse_fm_body`, `parse_fs_body`, `parse_sd_body`, `parse_tally_energy_body`, `parse_tally_time_body`, `parse_tally_cosine_body`, `parse_fc_body`, `parse_fmesh_body` |

---

## 4. Semantic Validation (`src/validate/`)

Takes a parsed `McnpInput` and `CardLineSpans`, runs 6 validation phases in sequence, and returns `Vec<ValidationError>`. Shared state is centralized in `ValidationContext`.

| File | Role | Key Types & Functions |
| :--- | :--- | :--- |
| [`src/validate/mod.rs`](../src/validate/mod.rs) | Validation orchestrator. Runs the 6 phases in order and contains unit tests (`validate::tests`). | `validate_mcnp_input`, `ErrorCode`, `Severity`, `ValidationCategory`, `ValidationError` (re-exported) |
| [`src/validate/types.rs`](../src/validate/types.rs) | Defines diagnostic severities, categories, error codes (`E0xx`–`W9xx`), and MCNP reserved keyword constants. | `Severity`, `ValidationCategory`, `ErrorCode`, `ValidationError`, `MAX_MCNP_ID`, `KNOWN_MCNP_DATA_PREFIXES`, `KNOWN_MCNP_CELL_PARAMETERS` |
| [`src/validate/context.rs`](../src/validate/context.rs) | Provides lookup maps, used-ID sets, diagnostic accumulation, and shared helpers such as line resolution and particle mode checks across phases. | `ValidationContext`, `CellFillRecord`, `cell_line`, `surf_line`, `data_line`, `check_particle_in_mode`, `is_strictly_increasing` |
| [`src/validate/structure.rs`](../src/validate/structure.rs) | **Phase 1 & 2**: Checks 3-block structure and extra blank lines (`E001`–`E004`), validates ID ranges and duplicates across all cards, and builds lookup maps and the active `MODE` particle set. | `check_block_structure`, `build_lookup_maps` |
| [`src/validate/surface.rs`](../src/validate/surface.rs) | **Phase 3**: Validates surface transform references, periodic boundary constraints, and parameter counts/geometric conditions per surface/macrobody kind. | `validate_surfaces`, `validate_surface_kind_and_params`, `macrobody_max_facets` |
| [`src/validate/cell.rs`](../src/validate/cell.rs) | **Phase 4**: Validates cell material/density consistency (void, non-void, `LIKE n BUT`), geometry references (surfaces, facets, `#n` complements), cell parameter values, and DFS cycle checks (`#n` / `U`-`FILL`). | `validate_cells`, `validate_geometry_expr`, `check_complement_cell_cycles`, `extract_fill_universes`, `check_universe_cycles` |
| [`src/validate/data.rs`](../src/validate/data.rs) | **Phase 5**: Per-card validation for materials (ZAID, mixed mass/atom fraction signs), thermal scattering `MT`, `SI`/`SP`/`SB`/`DS`, tallies, `IMP`/`WW*`, `TR`/`NPS`/`KCODE`, and `Generic` cards (delegates `FMESH`/`SDEF` to dedicated modules). | `validate_data_cards`, `is_valid_zaid` |
| [`src/validate/fmesh.rs`](../src/validate/fmesh.rs) | Dedicated `FMESH` mesh tally validation (trailing digit `4`, single particle, unrecognized keywords, spatial/energy/time mesh monotonicity and interval counts, `OUT`/`TYPE`/`TALLY`/`TR`, etc.). | `validate_fmesh` |
| [`src/validate/sdef.rs`](../src/validate/sdef.rs) | Dedicated `SDEF` general source validation (duplicate/unknown/out-of-range keywords, `CCC` cell refs, special `PAR` rules, `FPOS`/1-level dependency/no duplicate `Dn`, `PAR=BG`+`LOC`, `TR=Dm`+`SIm L`, etc.). | `validate_sdef` |
| [`src/validate/cross_ref.rs`](../src/validate/cross_ref.rs) | **Phase 6**: Cross-card consistency checks (`SDEF`/`KCODE`/`SSR` presence, `SI`/`SP`/`SB` pairing and lengths including 3D vector distribution propagation, `DE`/`DF` pairing, `IMP` coverage for all cells, unused Surface/Material warnings). | `validate_cross_references` |

---

## 5. Static Analysis, Diagnostics & LSP Support (`src/analysis/`)

Provides the shared backend for the CLI (`--validate` / `--symbols` / `--inspect`) and the LSP server. [`src/analysis/mod.rs`](../src/analysis/mod.rs) re-exports all public symbols.

| File | Role | Key Types & Functions |
| :--- | :--- | :--- |
| [`src/analysis/mod.rs`](../src/analysis/mod.rs) | Exposes and re-exports submodules, provides internal AST traversal helpers, and holds integration tests (`analysis::tests`). | `extract_fill_universes`, `collect_geometry_refs` (both `pub(super)`) |
| [`src/analysis/diagnostics.rs`](../src/analysis/diagnostics.rs) | Combines syntax and semantic validation errors, generates reports with fix hints, and formats text output. Suppresses cascading false positives when extra blank lines (`E004`) exist and reports `E004` with top priority. | `DiagnosticItem`, `ValidationReport`, `hint_for_validation_error`, `analyze_diagnostics`, `format_validation_report` |
| [`src/analysis/symbols.rs`](../src/analysis/symbols.rs) | Extracts all defined symbols (Cell / Surface / Material / Universe / Transform / Tally / Distribution), aggregates reference counts, and computes conflict-free `NextAvailableIds`. | `SymbolsReport`, `CellSymbol`, `SurfaceSymbol`, `MaterialSymbol`, `UniverseSymbol`, `TransformSymbol`, `TallySymbol`, `DistributionSymbol`, `NextAvailableIds`, `analyze_symbols`, `build_symbols_report`, `format_symbols_report` |
| [`src/analysis/inspect.rs`](../src/analysis/inspect.rs) | Builds the input-wide cross-reference index (`ReferenceIndex`) and resolves/formats definitions and all references for a specific target (e.g., `c1`, `s10`, `m1`, `u1`, `tr1`, `f4`, `d1`). | `DefinitionLocation`, `ReferenceLocation`, `InspectReport`, `InspectTarget`, `parse_inspect_target`, `inspect_target`, `inspect_target_entity`, `format_inspect_report`, `collect_all_references` (`pub(super)`) |
| [`src/analysis/cursor.rs`](../src/analysis/cursor.rs) | Resolves block type and token context from a 0-based editor line/column position, returning the corresponding `InspectTarget`, MCNP surface documentation, or keyword reference. | `McnpBlockKind`, `ResolvedCursorTarget`, `detect_block_at_line`, `resolve_symbol_at_position` |

---

## 6. CLI / LSP Server (`src/lsp.rs`, `src/main.rs`)

| File | Role | Key Public Types & Functions |
| :--- | :--- | :--- |
| [`src/lsp.rs`](../src/lsp.rs) | Language Server implementation using `tower-lsp`. Translates `analysis` and `templates` results into LSP Diagnostics, Hover, Go-to-Definition, Find References, Document Symbols, and Completion over stdio. | `run_lsp_stdio` |
| [`src/main.rs`](../src/main.rs) | CLI entry point for the `mcnp-input-parser` binary. Handles `--validate`, `--symbols`, `--inspect`, `--template`, `--summary`, `--json`, and `--lsp`. | `main` |
