# Detectable Errors & Warnings Reference (`mcnp-input-parser`)

This document lists all syntax errors and semantic validation errors/warnings detected by `mcnp-input-parser` during parsing ([`parse_mcnp_input`](../src/parse.rs) / [`parse_mcnp_input_lossy`](../src/parse.rs)) and semantic validation ([`validate_mcnp_input`](../src/validate/mod.rs)).

---

## 1. Usage

From Rust library consumers:

```rust
use mcnp_input_parser::{parse_mcnp_input_lossy, validate_mcnp_input, Severity};

let res = parse_mcnp_input_lossy(mcnp_text);

// 1. Card-level syntax errors (ParseError)
for syntax_err in &res.errors {
    eprintln!("[SYNTAX] {}", syntax_err);
}

// 2. AST-wide semantic & cross-reference diagnostics (ValidationError)
let diagnostics = validate_mcnp_input(&res.input, &res.spans);
for diag in &diagnostics {
    match diag.severity {
        Severity::Error => eprintln!("{}", diag),
        Severity::Warning => println!("{}", diag),
    }
}
```

Run validation from the CLI with `--validate` (and `--json` for structured JSON output):

```bash
cargo run -- --validate path/to/input.i
cargo run -- --validate --json path/to/input.i
```

---

## 2. Syntax Parse Errors (`ParseError`)

Card-level syntax errors detected by [`parse_mcnp_input`](../src/parse.rs) and [`parse_mcnp_input_lossy`](../src/parse.rs).

| Variant | Location | Detected Conditions & Examples |
| :--- | :--- | :--- |
| `ParseError::CellError` | Block 1 (Cell) | - Cell ID or material ID is not an integer (e.g., `bad_id 1 -1.0 -10`)<br>- Non-void cell (`mat > 0`) is missing density or density is not a number<br>- Unclosed parentheses `(` `)` or invalid token in geometry boolean expression<br>- `LIKE n BUT` syntax missing `BUT` or trailing parameters<br>- Shortcut expansion error (`R`/`M` without preceding value, `ILOG` on non-positive values, etc.) |
| `ParseError::SurfaceError` | Block 2 (Surface) | - Surface ID is not a positive integer<br>- Missing surface mnemonic<br>- Parameter contains a non-numeric / non-shortcut token (e.g., `20 px not_a_float`)<br>- `J` (jump default) used inside a surface card |
| `ParseError::DataError` | Block 3 (Data) | - Unrecognized card header (mnemonic) format<br>- `KSRC` coordinate count is not a multiple of 3<br>- `F5` point detector parameter count is not a multiple of 4, or ring detector (`FX5`/`FY5`/`FZ5`) count is not a multiple of 3<br>- `WWG` missing its 3 required parameters, or `NPS` missing history count<br>- Shortcut expansion error in a data card (invalid `R`, `I`, `ILOG`, `M` context) |

---

## 3. Semantic Validation Errors & Warnings (`ValidationError` / `ErrorCode`)

Diagnostics ([`ValidationError`](../src/validate/types.rs)) returned by [`validate_mcnp_input(&input, &spans)`](../src/validate/mod.rs).

### 3.1 Block Structure (`ValidationCategory::Structure`)

| Code | `ErrorCode` Variant | Severity | Condition | Examples / Notes |
| :--- | :--- | :---: | :--- | :--- |
| **`E001`** | `EmptyCellsBlock` | `Error` | Block 1 (Cell cards) is empty | Empty file or misplaced block-delimiter blank line |
| **`E002`** | `EmptySurfacesBlock` | `Error` | Block 2 (Surface cards) is empty | Missing surface block after cell block |
| **`E003`** | `EmptyDataBlock` | `Error` | Block 3 (Data cards) is empty | Missing data block after surface block |

---

### 3.2 ID Range & Duplicate Definitions (`ValidationCategory::IdRange` / `DuplicateId`)

| Code | `ErrorCode` Variant | Severity | Condition | Examples / Notes |
| :--- | :--- | :---: | :--- | :--- |
| **`E101`** | `CellIdOutOfRange` | `Error` | Cell ID is outside `1..=99,999,999` | `100000000 0 -1` |
| **`E102`** | `SurfaceIdOutOfRange` | `Error` | Surface ID is outside `1..=99,999,999` | `100000000 so 5.0` |
| **`E103`** | `DataCardIdOutOfRange` | `Error` | Data card number exceeds MCNP limits | `TRn` / `SIn` / `SPn` / `SBn` / `DSn` outside `1..=999`, or `Mm` / `Fn` exceeding `99,999,999` |
| **`E104`** | `DuplicateCellId` | `Error` | Same Cell ID defined multiple times | Reports both the initial definition line and the duplicate line |
| **`E105`** | `DuplicateSurfaceId` | `Error` | Same Surface ID defined multiple times | Reports both the initial definition line and the duplicate line |
| **`E106`** | `DuplicateDataCard` | `Error` | Duplicate numbered data card or singleton card | Duplicates of `M1`, `MT1`, `TR1`, `F4`, `FMESH4` (including `F4`/`FMESH4` ID collision), `SI1`, `SP1`, `SB1`, `DS1`, `SC1`, `DE4`, `DF4`, `FM4`, `FS4`, `SD4`, `E4`, `T4`, `C4`, `FC4`, or multiple `MODE`, `SDEF`, `KCODE`, `KSRC`, `NPS` |

---

### 3.3 Surface & Macrobody Validation (`ValidationCategory::Surface`)

| Code | `ErrorCode` Variant | Severity | Condition | Examples / Notes |
| :--- | :--- | :---: | :--- | :--- |
| **`E201`** | `UnknownSurfaceMnemonic` | `Error` | Unknown surface type mnemonic (`SurfaceKind::Custom`) | `10 sph_typo 0 0 0 5` |
| **`E202`** | `InvalidSurfaceParamCount` | `Error` | Parameter count does not match the surface type | - `PX`/`PY`/`PZ`/`SO`/`CX`/`CY`/`CZ`: 1<br>- `SX`/`SY`/`SZ`: 2; `C/X`/`C/Y`/`C/Z`: 3; `S`/`SPH`: 4<br>- `KX`/`KY`/`KZ`: 2 or 3; `K/X`/`K/Y`/`K/Z`: 4 or 5<br>- `P`: 4 or 9; `TX`/`TY`/`TZ`/`RPP`: 6<br>- `RCC`/`ELL`: 7; `TRC`: 8; `RHP`/`HEX`: 9 or 15<br>- `SQ`/`GQ`: 10; `REC`: 10 or 12; `BOX`/`WED`: 12; `ARB`: 30<br>- `X`/`Y`/`Z`: 2, 4, or 6 |
| **`E203`** | `InvalidSurfaceGeometry` | `Error` | Geometrically invalid parameter values | - Radius $R \le 0$ for spheres/cylinders/cones/tori, or cone slope squared $t^2 \le 0$<br>- `RPP` with $x_{\min} \ge x_{\max}$, $y_{\min} \ge y_{\max}$, or $z_{\min} \ge z_{\max}$<br>- Plane `P` with normal vector $(A, B, C) = (0, 0, 0)$<br>- `RCC`, `TRC`, `REC`, `RHP`, `HEX` with height vector $\mathbf{h} = \mathbf{0}$<br>- `BOX`, `WED` with zero edge vectors<br>- `ELL` with axis length $R_m = 0$<br>- Axisymmetric `X`/`Y`/`Z` with radial coordinate $r < 0$ |
| **`E204`** | `InvalidPeriodicBoundary` | `Error` | Invalid periodic boundary condition specification | - Combining periodic boundary (`transform_id < 0`) with reflective (`*`) or white (`+`) boundary<br>- Specifying a periodic boundary on a non-plane surface (anything other than `P`, `PX`, `PY`, `PZ`) |

---

### 3.4 Cross-References & Cycles (`ValidationCategory::Reference`)

| Code | `ErrorCode` Variant | Severity | Condition | Examples / Notes |
| :--- | :--- | :---: | :--- | :--- |
| **`E301`** | `UndefinedSurface` | `Error` | Reference to an undefined Surface ID | - Cell geometry expressions (`-99`, `+99.1`, etc.)<br>- Periodic boundary partner surface<br>- Surface tallies (`F1`, `F2`), segments (`FSn`), source (`SDEF SUR=n`) |
| **`E302`** | `InvalidMacrobodyFacet` | `Error` | Invalid macrobody facet reference (`±s.f`) | - `.f` specified on a standard surface (`SO`, `PX`, etc.)<br>- Facet index exceeds macrobody limit (`RPP`/`BOX`/`ARB`: `1..=6`, `RCC`/`REC`/`TRC`: `1..=3`, `SPH`/`ELL`: `1`, `RHP`/`HEX`: `1..=8`, `WED`: `1..=5`) |
| **`E303`** | `UndefinedCell` | `Error` | Reference to an undefined Cell ID | - Cell complement `#n`<br>- Base cell `n` in `LIKE n BUT`<br>- Cell tallies (`F4`, `F6`, `F7`, `F8`), source (`SDEF CEL=n`), Weight Window Generator (`WWG`) |
| **`E304`** | `CircularCellReference` | `Error` | Self-referencing or circular cell reference | - Complement cycles such as `#1 -> #2 -> #1`<br>- Self-referential `LIKE n BUT`, or chained `LIKE` referencing another `LIKE` cell |
| **`E305`** | `UndefinedMaterial` | `Error` | Reference to an undefined material ID `Mm` | - Cell `material_id > 0` or `MAT=m`<br>- Thermal scattering card `MTm`<br>- Material ID inside tally multiplier card `FMn` |
| **`E306`** | `UndefinedTransform` | `Error` | Reference to an undefined coordinate transform card `TRn` | - Surface `transform_id > 0`<br>- Cell `TRCL=n` (when referencing a transform ID)<br>- Source `SDEF TR=n`<br>- Mesh tally `FMESHn TR=n` |
| **`E307`** | `UndefinedUniverse` | `Error` | No cell with `U=u` exists for a `FILL=u` reference | `1 0 -1 fill=10` when no cell has `u=10` |
| **`E308`** | `CircularUniverseFill` | `Error` | Cycle in the Universe / `FILL` hierarchy | Cell with `U=1` has `FILL=2`, and cell with `U=2` has `FILL=1` |
| **`W309`** | `UnusedSurface` | `Warning` | Surface is defined but never referenced | Unused by any cell, tally, `SDEF`, or periodic boundary |
| **`W310`** | `UnusedMaterial` | `Warning` | Material `Mm` is defined but never referenced | Unused by any cell or `FMn` card |

---

### 3.5 Cell Definitions & Parameters (`ValidationCategory::Cell`)

| Code | `ErrorCode` Variant | Severity | Condition | Examples / Notes |
| :--- | :--- | :---: | :--- | :--- |
| **`E401`** | `ZeroDensityNonVoidCell` | `Error` | Non-void cell (`material_id > 0`) has density `0.0` or is missing density | `1 1 0.0 -10`, `RHO=0`, or `LIKE n BUT MAT=1` without specifying density |
| **`E402`** | `DuplicateCellParameter` | `Error` | Same parameter specified multiple times on a single cell | `1 0 -10 vol=5.0 vol=10.0` or `imp:n=1 imp:n=2` for the same particle |
| **`E403`** | `InvalidCellParameterValue` | `Error` | Cell parameter value is out of valid bounds | - `LAT` other than `1` or `2`, `U < 0`, `FILL=0`<br>- `VOL <= 0`, `TMP <= 0`, `IMP < 0`, `PWT < 0`, `WWN < 0`, `ELPT < 0`<br>- `NONU` not in `{0, 1, 2}`, `PD`/`DXC` outside `[0.0, 1.0]`, `FCL` outside `[-1.0, 1.0]`<br>- Inline `TRCL=(...)` length not in `{1, 3, 5, 6, 9, 12, 13}`<br>- Cell parameter missing a value |
| **`E404`** | `MissingCellImportance` | `Error` | Missing cell `IMP` for a transported particle, or all cells have `IMP=0` | Some cells omit `IMP:n`, or every cell has `IMP:n=0` |
| **`E405`** | `ImportanceCardLengthMismatch` | `Error` | Block 3 `IMP` or `WWNn` card entry count does not match total cell count | 5 cells exist, but `imp:n 1 1 0` only has 3 entries |
| **`E406`** | `UnrecognizedCellParameter` | `Error` | Unknown parameter keyword not in the standard MCNP cell parameter list | `99 0 90 imp:n=0 Exterior graveyard` (missing `$` for inline comment or typo) |
| **`E407`** | `VoidCellWithDensity` | `Error` | Void cell (`material_id == 0`) specifies a density (`RHO=...`) | `1 0 -10 rho=-1.0 imp:n=1` |
| **`E408`** | `FilledCellWithMaterial` | `Error` | Cell with `FILL` specifies a non-void material (`material_id > 0`) | `1 1 -1.0 -10 fill=1` (a filled cell must be void with material `0`) |
| **`E409`** | `LatticeCellMissingFill` | `Error` | Lattice cell (`LAT=1` or `LAT=2`) is missing its required `FILL` parameter | `1 0 -10 lat=1 imp:n=1` (fill array undefined) |
| **`E410`** | `InvalidCellComplement` | `Error` | Cell with `FILL` is referenced via complement (`#n`) | `2 0 #1 imp:n=1` (cell 1 has `FILL` and cannot be complemented) |

---

### 3.6 Source Definition Validation (`ValidationCategory::Source`)

| Code | `ErrorCode` Variant | Severity | Condition | Examples / Notes |
| :--- | :--- | :---: | :--- | :--- |
| **`E501`** | `MissingSourceDefinition` | `Error` | No source definition card (`SDEF`, `KCODE`, or `SSR`) is present | Neither fixed source nor criticality source defined |
| **`E502`** | `ConflictingSourceDefinitions` | `Error` | Both `SDEF` (fixed source) and `KCODE` (criticality) are present | Mutually exclusive source modes |
| **`W503`** | `MissingKsrcForKcode` | `Warning` | `KCODE` is present without an initial `KSRC` card | Warns because omitting `KSRC` fails unless an `SRCTP` file is provided |
| **`E504`** | `UndefinedSourceDistribution` | `Error` | `SDEF`, `SIn`, or `DSn` references an undefined distribution `Dn` | `sdef erg=d5` when `SI5`/`SP5`/`DS5` is undefined |
| **`E505`** | `IncompleteSourceDistribution` | `Error` | Missing pair among `SIn`, `SPn`, and `SBn` | - `SIn` present without `SPn`<br>- Non-analytic `SPn` present without `SIn`<br>- `SBn` present without `SPn` |
| **`E506`** | `SourceDistributionLengthMismatch` | `Error` | `SIn` and `SPn`/`SBn` lengths do not match (or `3:1` for 3D vector distributions), or histogram first probability is not `0.0` | - `SI1 H` has 4 entries while `SP1` has 3<br>- `SI2` for `POS`/`AXS`/`VEC`/`LOC` is not 3x the length of `SP2`<br>- First entry of `SP1 D` for `SI1 H` is not `0.0` |
| **`E507`** | `NonMonotonicSourceBins` | `Error` | 1D scalar `SIn` (`H` or `A` option) bin boundaries are not strictly increasing | `si1 h 0.0 5.0 2.0 10.0` (does not apply to 3D vector coordinate lists) |
| **`E508`** | `InvalidSourceProbability` | `Error` | `SPn` / `SBn` contains negative probabilities or has no positive probability | `sp1 d 0.0 -0.5 0.5` or all zeros |
| **`E509`** | `InvalidSdefParameter` | `Error` / `Warning` | Duplicate/unknown `SDEF` keyword, explicit scalar constraint violation, or out-of-range/wrong-arity value (§5.8.1) | - Duplicate keyword on the same `SDEF` card (`erg=1 erg=2`)<br>- Distribution `Dn` or function `Fvar Dn` assigned to `WGT`/`EFF`/`NRM`<br>- `ERG < 0`, `DIR` outside `[-1, 1]`, `RAD < 0`, `ARA <= 0`, `WGT <= 0`, `EFF` outside `(0, 1]`, `NRM` not `±1`<br>- `DAT` (month `1..=12`, day `1..=31`, 4-digit year) or `LOC` (lat `[-90, 90]`, lon `[-180, 180]`) arity/range error<br>- Negative `CEL`/`SUR`/`TR`, or `CCC <= 0` (undefined `CCC` is `E303`) |
| **`E510`** | `InvalidSdefDependency` | `Error` | Violation of `SDEF` variable dependency or distribution reference rules (§5.8.1) | - Reusing the same `Dn` across multiple `SDEF` variables (`erg=d1 rad=d1`)<br>- Self-dependency (`erg=ferg d1`)<br>- Position-related variables (`CEL`, `SUR`, `RAD`, `AXS`, `EXT`, `X`, `Y`, `Z`, `CCC`) depending on `POS` (`cel=fpos d1`)<br>- Multi-level dependent distribution chain (`erg=frad d1 rad=fcel d2`) |
| **`W511`** | `InconsistentSdefOptions` | `Warning` | Inconsistent combination of `SDEF` options (§5.8.1) | - `PAR=BG`/`BN`/`BP` without `LOC`<br>- `DAT`/`LOC` used with non-cosmic-ray (`PAR=CR/CH/CA`) and non-background (`PAR=BG/BN/BP`) sources<br>- `TR=Dm` whose `SIm` card does not use the `L` (Discrete) option |

---

### 3.7 Tally & Mesh Tally Validation (`ValidationCategory::Tally`)

| Code | `ErrorCode` Variant | Severity | Condition | Examples / Notes |
| :--- | :--- | :---: | :--- | :--- |
| **`E601`** | `OrphanTallyModifierCard` | `Error` | Modifier card (`En`, `Tn`, `Cn`, `FMn`, `FSn`, `SDn`, `DEn`, `DFn`, `FCn`) or `WWG` references an undefined tally `Fn` | `e14` or `de14` present when only `f4:n` is defined (excluding global `n=0` defaults) |
| **`E602`** | `TallyTargetKindMismatch` | `Error` | Trailing digit of tally ID is not a valid tally type (`1, 2, 4, 5, 6, 7, 8`) | `f3:n` or `f9:n` |
| **`E603`** | `IncompleteDoseCards` | `Error` | Missing either `DEn` or `DFn`, or mismatched element counts | `de4` has 5 entries while `df4` has 4 (except when `DFn` uses `IC=` built-in functions) |
| **`E604`** | `NonMonotonicTallyBins` | `Error` | Bin boundaries on `En`, `Tn`, `Cn`, or `DEn` are not strictly increasing | `e4 10.0 1.0 20.0` |
| **`E605`** | `InvalidCosineBinRange` | `Error` | Cosine value in `Cn` is outside $[-1.0, 1.0]$ | `c1 -1.5 0.0 1.0` |
| **`E606`** | `InvalidDetectorRadius` | `Error` | Exclusion sphere radius $R_0 < 0$ on `F5` point/ring detector | `f5:n 0 0 10 -0.5` |
| **`E607`** | `InvalidFmeshConfiguration` | `Error` | Invalid `FMESH` configuration (§5.11.2) | - Tally ID does not end in `4` (`id % 10 != 4`), or multiple/missing particle designators<br>- Missing required `IMESH`/`JMESH`/`KMESH` (unless `out`-only restart)<br>- `IMESH`/`IINTS` (and `J`, `K`, `E`, `T`) length mismatch (`len != len`), or `0` in interval counts<br>- Non-monotonic mesh coordinates; Cartesian first coordinate $\le$ `ORIGIN`; cylindrical coordinate $\le 0$, final `KMESH` $\ne 1.0$, or first `EMESH` $\le 0$<br>- `ORIGIN`, `AXS`, `VEC` not 3 elements, zero vector, or parallel `AXS` and `VEC`<br>- Invalid `GEOM`, `ENORM`, `TNORM`, `OUT`, `TYPE`, `TALLY`, `INC`, `FACTOR`, unknown keywords, or float parse failures<br>- Mixing `OUT=xdmf` with non-`none`/`xdmf` outputs, combining `SSR` with `TALLY=batch`/`rma_batch`, or applying `En`/`Tn` cards to `FMESH` |

---

### 3.8 Materials, Particle Mode & Other Data Cards (`Material` / `Mode` / `DataCard`)

| Code | `ErrorCode` Variant | Severity | Condition | Examples / Notes |
| :--- | :--- | :---: | :--- | :--- |
| **`E701`** | `EmptyMaterialCard` | `Error` | `Mm` has no nuclides, or `MTm` has no table identifiers | `m1 gas=0` (empty nuclide list) |
| **`E702`** | `MixedMaterialFractionSigns` | `Error` | Same `Mm` card mixes atom fractions (positive) and weight fractions (negative), or has a `0.0` fraction | `m1 1001.80c 0.5 8016.80c -0.5` |
| **`E703`** | `InvalidZaidFormat` | `Error` | Nuclide ZAID string does not start with digits (`ZZZAAA[.nnX]`) | `m1 h1.80c 1.0` |
| **`E801`** | `EmptyModeCard` | `Error` | `MODE` card has no particle designators | `mode` |
| **`W802`** | `ParticleNotInMode` | `Warning` | Particle `:p` on a card is not included in the `MODE` card | `f4:p` or `imp:p` when only `mode n` is specified |
| **`E901`** | `InvalidTransformCardLength` | `Error` | `TRn` card element count is not one of `3, 5, 6, 9, 12, 13` | `tr1 0 0 10 1` (4 elements) |
| **`E902`** | `InvalidNpsCount` | `Error` | `NPS` history count is `0` | `nps 0` |
| **`E903`** | `InvalidKcodeParameters` | `Error` | `KCODE` particles per cycle `nsrck == 0`, or skip cycles `ikz >= kct` | `kcode 1000 1.0 50 50` (0 or fewer active cycles) |
| **`W904`** | `UnrecognizedDataCard` | `Warning` | Card name is not in the standard MCNP data card list (possible typo) | `mde n` or `sdeff pos=0 0 0` |
