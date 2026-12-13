# Supported Cards (`mcnp-input-parser`)

This document lists the MCNP input syntax, cards, and parameters supported by `mcnp-input-parser`.

---

## Preprocessing & Basic Syntax

| Feature | Description |
| :--- | :--- |
| **Message Block** | From a leading `MESSAGE:` line up to the first blank line |
| **Title Card** | Title string on the first line |
| **3-Block Structure** | Splitting into `Cell Cards` / `Surface Cards` / `Data Cards` by blank lines |
| **Comments** | Full-line comments starting with `c` / `C` in columns 1–5, and inline comments starting with `$` |
| **Continuation Lines** | Joining logical cards via 5+ leading spaces or trailing `&` |
| **Numeric Notation** | Standard floating-point and exponential notation, plus Fortran scientific notation without `e` (e.g., `1.5-3`, `-2.+4`, `.5-2`) |
| **Input Shortcuts** | Expansion of `nR`/`R` (repeat), `nI`/`I` (linear interpolation), `nILOG`/`ILOG` (logarithmic interpolation), `xM` (multiply), and `nJ`/`J` (jump) |

---

## Block 1: Cell Cards

| Syntax / Card | Description & Supported Parameters |
| :--- | :--- |
| **Standard Cell Definition** | `cell_id` + `material_id` (`0` for void) + `density` (negative: mass density, positive: atomic density) + `geometry boolean expression` |
| **`LIKE n BUT`** | Cell inheritance syntax (`LIKE n BUT MAT=... RHO=...`) |
| **Geometry Boolean Expressions** | - Signed surfaces (`-10`, `+10`)<br>- Macrobody facets (`-10.1`)<br>- Cell complement (`#20`)<br>- Compound complement (`#(10 -20)`)<br>- Implicit intersection (space-separated)<br>- Union (`:`-separated)<br>- Nested parentheses `( ... )` |
| **Cell Parameters** | `IMP:<p>=<val>` (importance), `VOL=<val>` (volume), `U=<val>` (universe), `LAT=<val>` (lattice), `FILL=[*]<val>` (fill), `TMP=<vals>` (temperature), `RHO=<val>`, `MAT=<val>`, `TRCL=[*](...)` (cell coordinate transform), and any other parameters (`CellParam::Other`) |

---

## Block 2: Surface Cards

| Boundary / Surface Type | Mnemonics |
| :--- | :--- |
| **Boundary Conditions** | `*` (reflective), `+` (white), none (transmissive) |
| **Coordinate Transform** | Optional transform ID or periodic boundary surface ID (`transform_id`) |
| **Planes** | `P`, `PX`, `PY`, `PZ` |
| **Spheres** | `SO`, `S`, `SX`, `SY`, `SZ` |
| **Cylinders** | `C/X`, `C/Y`, `C/Z`, `CX`, `CY`, `CZ` |
| **Cones** | `K/X`, `K/Y`, `K/Z`, `KX`, `KY`, `KZ` |
| **Quadrics & Tori** | `SQ`, `GQ`, `TX`, `TY`, `TZ` |
| **Axisymmetric Point-Defined Surfaces** | `X`, `Y`, `Z` |
| **Macrobodies** | `BOX`, `RPP`, `SPH`, `RCC`, `RHP`, `HEX`, `REC`, `TRC`, `ELL`, `WED`, `ARB` |
| **Undefined / Custom** | `SurfaceKind::Custom(String)` |

---

## Block 3: Data Cards

### 1. Materials & Transport Mode

| Card | Description |
| :--- | :--- |
| **`m<n>`** | Material card (nuclide ZAID/fraction pairs, plus keyword options such as `gas=`, `nlib=`, etc.) |
| **`mt<n>`** | Thermal neutron scattering card ($S(\alpha, \beta)$ table identifier list) |
| **`mode`** | Particle transport mode (e.g., `mode n p e`) |

### 2. Source Definition & Distributions (Fixed-Source / Shielding)

| Card | Description |
| :--- | :--- |
| **`sdef`** | General source definition card<br>- Supported variables: `pos`, `axs`, `vec`, `rad`, `ext`, `erg`, `dir`, `tme`, `par`, `cel`, `sur`, `wgt`, `tr`, `nrm`, `eff`, `x`, `y`, `z`, `ccc`, `ara`, `dat`, `loc`, `bem`, `bap`<br>- Supported value forms: scalars, 3D vectors (`POS=0 0 0`), distribution references (`ERG=D1`), dependent variable functions (`ERG=FPOS D2`), lists, and symbols/cell paths |
| **`si<n>`** | Source information card (options: `H` [histogram], `L` [discrete], `A` [PDF], `S` [distribution number list]) |
| **`sp<n>` / `sb<n>`** | Source probability / bias card<br>- Discrete / cumulative / volume probability arrays (`D`, `C`, `V` options)<br>- Built-in analytic functions (`-2` Maxwell, `-3` Watt, `-21` power law $r^a$, `-31`, `-41`, etc.) |
| **`ds<n>`** | Dependent source distribution card (`H`, `L`, `S`, `T` [value pairs], `Q` [interval pairs] options) |
| **`sc<n>`** | Source comment card |

### 3. Tallies, Dose Conversion & Mesh Tallies

| Card | Description |
| :--- | :--- |
| **`f<n>:<p>`** | Standard tally (type auto-detected from trailing digit: `F1` current, `F2` surface flux, `F4` cell flux, `F6` energy deposition, `F7` fission energy deposition, `F8` pulse height)<br>- Single region, summed group `(1 2 3)`, lattice expressions, total bin `T`, `ND` |
| **`f5<n>:<p>`** | Point detector tally (list of `(x, y, z, r0)`, `ND` option) |
| **`fx5` / `fy5` / `fz5`** | Ring detector tally (list of `(axis_coord, radius, r0)`, `ND` option) |
| **`de<n>` / `df<n>`** | Dose energy / dose function cards (`LOG` / `LIN` interpolation, options such as `IC=99`, `IU=2`, `FAC=-3`, etc.) |
| **`fm<n>`** | Tally multiplier card (constant multiplier, nested `(C m (rx1 rx2) (attenuator))` structures) |
| **`fs<n>`** | Tally segment card (surface number list, `T`) |
| **`sd<n>`** | Segment divisor card (volume / area / mass list) |
| **`e<n>`** | Energy bin card (`NT`, `C`) |
| **`t<n>`** | Time bin card (`NT`, `C`) |
| **`c<n>`** | Cosine / angle bin card (`T`, `C`) |
| **`fc<n>`** | Tally comment card |
| **`fmesh<n>:<p>`** | Superimposed mesh tally card (`geom`, `origin`, `axs`, `vec`, `imesh`/`iints`, `jmesh`/`jints`, `kmesh`/`kints`, `emesh`/`eints`, `tmesh`/`tints`, `factor`, `out`, etc.) |

### 4. Variance Reduction (Weight Window / Importance)

| Card | Description |
| :--- | :--- |
| **`imp:<p>`** | Cell importance card (per particle, supports shortcut expansion) |
| **`wwe:<p>`** | Weight Window energy / time boundaries |
| **`wwn<g>:<p>`** | Weight Window cell lower bounds (group number, `-1` kill, `0` skip, etc.) |
| **`wwp:<p>`** | Weight Window parameters (`wupn`, `wsurvn`, `mxspln`, `mwhere`, `switchn`, `mtime`, `vn`, `etsplit`, `wu`) |
| **`wwg`** | Weight Window generator card (`itally`, `icell`, `wlower`) |
| **`wwge:<p>`** | Weight Window generator energy boundaries |
| **`mesh`** | Weight Window superimposed mesh definition card |

### 5. Physics, Cutoffs, Control & Criticality

| Card | Description |
| :--- | :--- |
| **`phys:<p>`** | Physics model parameter card |
| **`cut:<p>`** | Cutoff card (time `tco`, energy `elpt`, weight `wc1`, `wc2`, `swtm`) |
| **`tr<n>` / `*tr<n>`** | Coordinate transformation card (supports `*` for degree units) |
| **`nps`** | Number of particle histories |
| **`kcode`** | Criticality calculation card (`nsrck`, `rkk`, `ikz`, `kct`, `msrk`, `knrm`, `mrkp`, `kc8`) |
| **`ksrc`** | Initial fission source point list (triples $(x, y, z)$) |
| **`Generic`** | Fallback for any other undefined card (preserves card name, particle designators, and token list) |
