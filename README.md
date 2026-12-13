# mcnp-input-parser

> [!NOTE]
> This is an **unofficial, third-party tool** and is **not** an official product of Los Alamos National Laboratory (LANL) or the Radiation Safety Information Computational Center (RSICC).

A type-safe parser, semantic validator CLI tool, and Language Server for **MCNP (Monte Carlo N-Particle)** input files, built with the Rust parser combinator library [`nom`](https://github.com/rust-bakery/nom).

It supports a wide range of MCNP features, from criticality calculation setups to fixed-source and shielding inputs, including source definitions/distributions, tallies, dose conversion functions, and variance reduction cards such as Weight Windows.

---

## Features

- **Multi-Stage Parsing Architecture**:
  - Preprocessing handles line-oriented rules (3-block splitting on blank lines, `c` comment lines, `$` inline comment stripping, and continuation joining via 5+ leading spaces or `&`) to form logical cards.
  - Cards, expressions, and tokens within each block are parsed into a type-safe AST using `nom`.
- **MCNP Syntax & Input Shortcuts**:
  - Fortran scientific notation without `e` / `E` (e.g., `1.5-3` -> `1.5e-3`, `-2.+4` -> `-2.0e4`).
  - Parsing and expansion of input shortcuts (`nR`/`R` repeat, `nI`/`I` linear interpolation, `nILOG`/`ILOG` logarithmic interpolation, `xM` multiply, `nJ`/`J` jump).
- **Flexible Boolean Geometry Expressions**:
  - Supports cell geometry operator precedence (unary `#` complement > space-separated intersection > `:`-separated union), nested parentheses, and macrobody facets (e.g., `-10.1`).
- **JSON Export via Serde**:
  - All AST structs implement `Serialize` / `Deserialize`, making it easy to export parse results to JSON or other formats.
- **Fallback for Unsupported Cards**:
  - Cards without a dedicated AST type are preserved as `DataCard::Generic` with their tokens intact, allowing robust parsing without failing on unrecognized cards.

---

## Installation & Build

Requires a Rust toolchain (1.70 or later recommended).

```bash
cargo build --release
```

Run tests:

```bash
cargo test
```

---

## CLI Usage

Pass an input file path as an argument or pipe an MCNP input file via standard input.

```bash
# Output the AST as JSON
cargo run -- /path/to/mcnp_input.inp

# Pipe from stdin
cat /path/to/mcnp_input.inp | cargo run

# Show only card counts per block
cargo run -- --summary /path/to/mcnp_input.inp

# Run syntax & semantic validation (with line numbers, error codes, and fix hints)
cargo run -- --validate /path/to/mcnp_input.inp

# List defined symbols (Cell / Surface / Material / Universe / Tally, etc.) and next available IDs
cargo run -- --symbols /path/to/mcnp_input.inp

# Inspect a target's definition and all references (c<id>, s<id>, m<id>, u<id>, f<id>, tr<id>, d<id>)
cargo run -- --inspect s10 /path/to/mcnp_input.inp

# List and print card syntax or 3-block skeleton templates
cargo run -- --template
cargo run -- --template skeleton-sdef
cargo run -- --template macrobodies

# Output query results as JSON (for AI agents and external tooling)
cargo run -- --validate --json /path/to/mcnp_input.inp
cargo run -- --symbols --json /path/to/mcnp_input.inp

# Start the Language Server (LSP) over stdio
cargo run -- --lsp
```

---

## Language Server (`--lsp`)

Start the MCNP Language Server built with `tower-lsp` using `--lsp`. Editors such as VS Code, Neovim, and Helix can connect to `mcnp-input-parser --lsp` over standard input/output (stdio).

- **Diagnostics (`textDocument/publishDiagnostics`)**:
  - Detects syntax and semantic errors/warnings in real time (undefined Surface / Material / Cell / Universe / Transform, non-monotonic bin boundaries, `SI`/`SP` length mismatches, missing `IMP`, etc.) with actionable fix hints (`Hint: ...`).
- **Hover (`textDocument/hover`)**:
  - Automatically resolves the symbol under the cursor from block context—Cell, Surface, Material (`m1`, `mt1`, or the second token of a cell definition), Universe (`u=`, `fill=`), Transform (`tr1`, `trcl=`), Tally (`f4`, `fmesh14`, `e4`, `fm4`, etc.), or Distribution (`d1`, `si1`, `sp1`, etc.)—and displays a definition summary and reference list.
  - Displays parameter specifications and facet numbering references when hovering over surface/macrobody mnemonics (`so`, `px`, `rpp`, `rcc`, etc.) or major data cards (`mode`, `sdef`, `kcode`, `wwg`, etc.).
- **Go to Definition (`textDocument/definition`) & Find References (`textDocument/references`)**:
  - Jump to definitions and find all references from surface numbers in cell geometry expressions (`-10`, `10.1`), material IDs, `#cell`, `u=` / `fill=`, `erg=d1` on `sdef`, tally targets, and more.
- **Document Symbols (`textDocument/documentSymbol`)**:
  - Provides a hierarchical outline of `Block 1: Cells`, `Block 2: Surfaces`, `Materials`, `Tallies`, and `Distributions`, along with next available IDs.
- **Completion (`textDocument/completion`)**:
  - Suggests new card snippets with conflict-free next available IDs (`next_available_ids`), defined surface references, surface mnemonics, and skeleton templates depending on the cursor's block.

---

## AI Harness Skill (`mcnp-input-helper`)

This repository includes an AI harness skill at [`.agents/skills/mcnp-input-helper/`](.agents/skills/mcnp-input-helper/SKILL.md) that provides **LSP-equivalent assistance for MCNP input files** in tools such as Antigravity and Claude Code.

- **Symbol Discovery & ID Collision Avoidance (`--symbols`)**: Inspect existing Cell / Surface / Material / Universe / Tally definitions and conflict-free `Next Available IDs` before editing.
- **Impact Analysis & Reverse Lookup (`--inspect`)**: Identify every card and line referencing a surface, material, or cell before modifying or deleting it.
- **Syntax Template Reference (`--template`)**: Look up macrobody facet numbers (`.1`–`.8`), `SDEF`/`SI`/`SP`, and tally argument orders accurately.
- **Automated Validation & Self-Correction Loop (`--validate`)**: Run syntax and semantic checks after generating or editing files and iteratively fix issues using `Hint` messages until 0 errors remain.

---

## Documentation

- [Supported Cards](docs/SUPPORTED_CARDS.md) — List of supported MCNP syntax, Block 1–3 cards, and parameters
- [Architecture](docs/ARCHITECTURE.md) — Crate design, processing pipeline, and module responsibilities
- [Validation Errors](docs/VALIDATION_ERRORS.md) — Reference of all detectable syntax and semantic error/warning codes

---

## Disclaimer

This project is provided **"as is"**, without warranty of any kind, express or implied. Parsing and validation diagnostics are intended for editing assistance only and do **not** guarantee the physical correctness, numerical accuracy, or safety of MCNP input decks or simulation results. Always verify inputs and outputs independently using MCNP and appropriate engineering/safety review processes.

---

## License

Licensed under either of:

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

at your option.
