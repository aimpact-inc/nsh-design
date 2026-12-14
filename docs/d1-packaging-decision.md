# D1 Packaging Evidence & Option A vs Option B Decision

**Issue:** `aimpact-inc/nsh-design#13` (tracker: `#11`)  
**Baseline:** [`docs/baseline-0.3.2.md`](./baseline-0.3.2.md) (`0.3.2` pure TSX `nshm` at `d764f8d`/`7d0ea39`)  
**Scope evaluated:** D1 hybrid `#[native_module("nsh-design/native")]` vertical slice (`Card`, `Badge`, `StatusIcon`, `Button`, `Icon`, `Spinner`, font-aware `Text`, `DesignRuntime`) on `nsh-core = "0.9"` and `nsh-base = { version = "0.9", default-features = false }`.

---

## 1. Environment and measurement method

Measured on the same host environment and NSH 0.9.0 toolchain as `docs/baseline-0.3.2.md`:

| Tool / Target | Version / Value |
| --- | --- |
| Host platform | Linux `x86_64-unknown-linux-gnu` (Ubuntu 24.04, 2 vCPU) |
| `nsh` CLI | `nsh 0.9.0 (24aaed6)` |
| `rustc` / `cargo` | `1.100.0` (`x86_64-unknown-linux-gnu` + `wasm32-unknown-unknown`) |
| `clang` / `llvm-ar` | Ubuntu `clang` + `llvm-18` (`18.1.3`) *(newly required on Linux for hybrid `nsh package --target web`; see §4)* |
| `node` / `npm` | `v22.23.5` / `12.2.2` |

Consumer fixtures match `docs/baseline-0.3.2.md` §4 (`text-only`, `ordinary-controls`, `liquid`) across both install modes:

1. **Path install:** `nsh add --path /home/antigravity/aimpact-inc/nsh-design`
2. **Packaged crate install:** `cargo package` -> unpack `nsh-design-0.3.2.crate` (`93` files, `743.0 KiB` uncompressed / `326,409 B` (`318.8 KiB`) compressed; vs `0.3.2`: `67` files, `327.4 KiB` / `154,757 B`) -> `nsh add --path <unpacked-dir>`
3. **Pure-Rust consumer:** standalone Cargo crate depending on `nsh-design`, `nsh-core = "0.9"`, and `nsh-base = { version = "0.9", default-features = false }`, rendering all 7 D1 controls plus a host-owned view styled with `apply_card_style` (`gen-ui #64` / `fin-ui #88`).

---

## 2. Measured deltas against `0.3.2` baseline

### 2.1 TSX consumer build times, JS/bytecode bundles, and web/`wasm32` sizes

*(Warm `nsh build` / `nsh check` and shared-target web builds reuse the compiled Cargo dependency cache; cold first-time compile timings are reported separately in §2.3.)*

| Consumer (mode) | `0.3.2` Rel `bundle.js` / `.nshc` | D1 Rel `bundle.js` / `.nshc` | JS / Bytecode Delta | `0.3.2` `nsh.*.wasm` raw / `.br` / `.gz` | D1 `nsh.*.wasm` raw / `.br` / `.gz` | `.wasm` Raw / `.br` Delta | Web Site Total (`0.3.2` -> D1) | Warm Web Pkg (`0.3.2` -> D1) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `text-only` (path) | 120,362 B / 121,430 B | 122,429 B / 123,898 B | +1.7% / +2.0% | 4,144,868 / 1,041,273 / 1,402,610 B | 4,342,756 / 1,279,771 / 1,702,331 B | +197.9 KB / +238.5 KB | 5.7 MB -> 5.9 MB | 15.5 s -> 18.0 s |
| `ordinary-controls` (path) | 49,821 B / 57,471 B | **15,868 B / 20,870 B** | **-68.2% / -63.7%** | 4,720,145 / 1,145,871 / 1,555,858 B | **4,441,201** / 1,302,575 / 1,731,561 B | **-278.9 KB (-5.9%)** / +156.7 KB | 6.1 MB -> **5.8 MB** | 17.7 s -> **17.7 s** |
| `ordinary-controls` (`.crate`) | 49,821 B / 57,471 B | **15,870 B / 20,872 B** | **-68.2% / -63.7%** | 4,720,145 / 1,145,871 / 1,555,858 B | **4,441,377** / 1,302,618 / 1,731,640 B | **-278.8 KB (-5.9%)** / +156.7 KB | 6.1 MB -> **5.8 MB** | 28.7 s -> **17.8 s** |
| `liquid` (path) | 45,579 B / 50,989 B | **11,935 B / 14,896 B** | **-73.8% / -70.8%** | 5,667,759 / 1,370,738 / 1,857,688 B | **5,305,037** / 1,528,526 / 2,026,618 B | **-362.7 KB (-6.4%)** / +157.8 KB | 7.0 MB -> **6.7 MB** | 20.6 s -> **21.0 s** |

Additional measured bundle details:
- **`app.*.js` in web packages**:
  - `text-only`: `122,525 B` raw / `90,578 B` `.br` (still carries JS base64 `Inter`/`JetBrainsMono` fallback for `loadFonts()` + `nsh-woff.wasm` `256,851 B` raw / `74,642 B` `.br`; `D2/D5` can drop duplicate JS base64 fonts once `loadFonts()` reads from Rust).
  - `ordinary-controls`: **`15,988 B` raw / `4,965 B` `.br`** (down from `49,917 B` / `12,980 B` at `0.3.2`, **-68.0% raw / -61.7% `.br`**).
  - `liquid`: **`12,055 B` raw / `4,311 B` `.br`** (down from `45,675 B` / `12,387 B` at `0.3.2`, **-73.6% raw / -65.2% `.br`**).
- **`examples/gallery`**:
  - `nsh build` (dev): `232.8 KB js, 421.8 KB bytecode` (down from `235.0 KB js, 429.5 KB bytecode` at `0.3.2`), warm `63 ms` JS + `309 ms` Rust crate check.
  - `nsh test`: **42 / 42 tests passed** (`brand`, `contrast`, `controls`, `gallery`, `material`, `overlays`, `theme-parity`), warm **`12.6 s`** total (`829 ms` crate + `1.3 s` runner + `8.9–9.8 s` test execution, vs `8.2 s` at `0.3.2`).
- **Per-component web tree-shaking verified**: `text-only` (`4,342,756 B`) vs `ordinary-controls` (`4,441,201 B`) adds `+98.4 KB` raw (`+22.8 KB` `.br`), confirming flat top-level `registry.register::<...>()` registration splits unused D1 Rust controls (`Card`, `Badge`, `StatusIcon`, `Button`, `Icon`, `Spinner`) out of `text-only` web bundles (`__nsh_native_module_split()` asserts all 7 split parts in `tests/d1_controls.rs`).

### 2.2 Pure-Rust consumer (Desktop + `wasm32-unknown-unknown` Zero-QuickJS)

| Check | Result | Measurement |
| --- | --- | --- |
| Desktop headless test (`nsh_testing::Headless`) | PASS | `0.07 s` (renders `Card`, `Badge`, `StatusIcon`, `Button`, `Icon`, `Spinner`, `Text` + host-owned `apply_card_style`) |
| `cargo tree -e features -i nsh-base` | PASS | `nsh-base v0.9.0` with **zero** optional features (`editor`, `rich-editor`, `plot`, `term`, `highlight`, `math`, `shader` all absent) |
| `cargo tree --target wasm32-unknown-unknown -e no-dev` | PASS | **Zero** `quickjs`, `rquickjs`, `nsh-js`, `naga`, `wgpu`, `syntect`, `ropey`, `vte`, `ratex` |
| `cargo build --target wasm32-unknown-unknown --release` | PASS | `1,457,461 B` (`1.39 MiB` unstripped non-DCE `.wasm` exporting root creation); binary scan confirms `quickjs=False`, `rquickjs=False`, `JS_NewRuntime=False`, `nsh_js=False`, `naga=False`, `wgpu=False`, `sample_backdrop=False` |

### 2.3 Clean (cold) vs warm build times (2-vCPU Linux VM)

| Operation | `0.3.2` (Pure TSX) | D1 Cold (Empty Cargo Cache) | D1 Warm (Cached Cargo Target) |
| --- | --- | --- | --- |
| `nsh check` | `0.18–0.41 s` | `~2m 27s` (builds `nsh-design` + describe binary) | `0.3–1.6 s` |
| `nsh build` (dev / release) | `0.08–0.24 s` | Included in first `describe` build | `~1.0–1.1 s` (`~315 ms` crate + `15–45 ms` JS) |
| `nsh test` (`examples/gallery`) | `8.2 s` (prebuilt runner) | `~31 min` (`~10m` describe + `~21m` test runner at `opt-level = 3`) | **`12.6 s`** (`~1.3 s` runner + `8.9 s` tests) |
| `nsh package --target web` | `15.0–36.3 s` | `7m 57s` first web runtime (`2m 45s` with warm deps) | **`17.7–21.0 s`** |

---

## 3. Feature pruning & path vs unpacked `.crate` scanner hygiene

From `nsh package --target linux -v` and binary inspection of packaged `nsh.*.wasm`:

| Consumer (mode) | Kept NSH features | `shader` decision | `editor` / `rich-editor` / `plot` / `term` / `highlight` / `math` | `naga` / `wgpu` / `sample_backdrop` in `.wasm` |
| --- | --- | --- | --- | --- |
| `text-only` (path & `.crate`) | `js`, `net`, `svg`, `webp` | `leave out 'shader'` | all left out | `false` / `false` / `false` |
| `ordinary-controls` (path & `.crate`) | `js`, `net`, `svg`, `webp` | `leave out 'shader'` | all left out | `false` / `false` / `false` |
| `liquid` (path & `.crate`) | `js`, `net`, `svg`, `webp`, **`shader`** | `keep 'shader': the app links 'nsh_feature_shader'` | all left out | `true` / `true` / `true` |

Key scanner finding:
- Even though `src/generated/themes.rs`, `src/generated/assets.rs`, and `src/theme.rs` contain legitimate string literals mentioning `"chart-1..5"`, `"terminal"` (Lucide icon / idiom), NSH 0.9.0's feature pruning **left out** `plot`, `term`, `editor`, `rich-editor`, `highlight`, `math`, and `shader` identically in **both** local path installs and unpacked `.crate` installs!
- All new D1 control modules (`src/{style_helpers,runtime,icon,spinner,typography,card,badge,button}.rs`) contain **zero** occurrences of those scanner substrings, and `.github/workflows/ci.yml` enforces both `cargo tree -e features -i nsh-base` and `cargo tree --target wasm32-unknown-unknown -e no-dev`.
- Path and unpacked `.crate` builds are functionally identical (`+176 B` raw `.wasm` difference solely from package path metadata; `+2 B` release `bundle.js`).

---

## 4. Toolchain, CI, semver, and OTA impact

1. **Consumer toolchain change:** As soon as `nsh-design` registers `#[native_module("nsh-design/native")]`, NSH 0.9.0 prints:
   > `Note nsh-design has Rust, so this app now builds with the Rust toolchain (https://rustup.rs)`
   Every TSX consumer depending on `nsh-design` (including apps importing only `nsh-design/themes` or `cardVariants`) now requires:
   - Rust (`rustup`, stable toolchain + `wasm32-unknown-unknown` target for web packaging).
   - On Linux hosts running `nsh package --target web`: **`clang` + `llvm-ar`** (installed via `llvm`), because NSH 0.9.0's linkable `nsh-platform-web` runtime compiles `zstd-sys` via `cc-rs` before `wasm-ld` trims unused features.
2. **CI caching is mandatory:** Because NSH 0.9.0's generated `.nsh/rust/Cargo.toml` compiles third-party crates at `[profile.dev.package."*"] opt-level = 3`, a cold `nsh test` build takes ~15–20 min on 4-vCPU GitHub Actions (`~31 min` on 2 vCPU) vs `~13 s` warm. `.github/workflows/ci.yml` therefore adds `actions/cache@v4` for `~/.cargo` + `examples/gallery/target` and sets `timeout-minutes: 35` for cold cache misses.
3. **OTA delivery change:** Migrated controls (`Card`, `Badge`, `StatusIcon`, `Button`, `Icon`, `Spinner`, `Text`) execute natively from compiled Rust and ship in native/web host binaries rather than JS-only `.nshpkg` OTA updates. Thin TSX composition wrappers, theme tokens, layout classes, and application logic remain OTA-updatable via JS bundles.
4. **Semver `0.4.0` boundary:** Because adding a `#[native_module]` introduces Rust toolchain requirements and changes OTA boundaries for all downstream consumers (including `nsh-dev-ui` pinning `^0.3.0`), the Rust-backed release **must** ship as **`0.4.0`** (never `0.3.x`). During D1–D4 development branches, `Cargo.toml` and `nsh.json` remain aligned at `0.3.2` and bump together to `0.4.0` at release cut (D5).

---

## 5. Explicit Packaging Decision: Option A vs Option B

| Criterion | **Option A: Single hybrid `nsh-design` `0.4.0` package** *(Recommended)* | **Option B: Split pure-TSX helper package (`nsh-design-tokens`) + hybrid `nsh-design`** |
| --- | --- | --- |
| Public API continuity | Preserves all 6 `nsh.json` exports (`nsh-design`, `/icons`, `/typography`, `/themes`, `/motion`, `/liquid`) with zero import churn across `nsh-dev-ui`, `gen-ui`, `fin-ui`. | Forces downstream apps to choose/split imports across two packages and coordinate lockfile versions. |
| Bundle & `.wasm` efficiency | `-68%` to `-74%` JS/bytecode, `-5.9%` to `-6.4%` raw `.wasm` on controls/liquid, working flat per-component web tree-shaking, zero feature leakage. | Same for apps using controls; avoids Rust toolchain **only** for apps that never render any migrated control. |
| Pure-Rust consumers (`gen-ui #64`, `fin-ui #88`) | Direct Cargo dependency on `nsh-design`, zero QuickJS, typed recipes (`card_style`/`apply_card_style`, `badge_style`, `button_style`) + native builders. | Identical for Rust consumers. |
| TSX-only / JS-OTA theme-only consumers | Requires Rust toolchain (+ `llvm-ar` on Linux web) and Cargo CI cache; native control changes ship in host builds rather than JS OTA. | Theme/recipe-only TSX apps stay pure TSX (no Rust toolchain, 100% JS OTA). |
| Maintenance & drift risk | Single repo, single crate, single `0.4.0` version, single parity suite (`cargo test` + `examples/gallery`). | Two published packages to version, test, and document. |

### Decision (Recorded for `#11` and `#13` before starting D2)

**Choose Option A (Single hybrid `nsh-design` `0.4.0` package with `#[native_module("nsh-design/native")]` and all six preserved `nsh.json` exports) as the shipping architecture for D2–D5**, subject to four guardrails:

1. **Semver `0.4.0` release gate:** Never publish a `#[native_module]` under `0.3.x`. Keep `0.3.2` untouched for legacy TSX-only consumers pinning `^0.3.0`; publish the Rust-first kit as `0.4.0` with explicit Rust toolchain (`rustup`, `wasm32-unknown-unknown`, `llvm-ar`/`clang` on Linux web), CI cache, and OTA migration notes.
2. **Mandatory CI & feature hygiene gates:** Keep `nsh-base = { version = "0.9", default-features = false }`, flat top-level `registry.register::<...>()` split assertions, `cargo tree` feature & zero-QuickJS checks, and Cargo caching in CI.
3. **Eliminate duplicate JS font base64 in D2/D5:** Follow up in D2/D5 so `nsh-design/typography` `loadFonts()` reads from Rust's raw `.woff2` (`~87 KiB`) instead of also bundling base64 fonts (`~116 KiB`) into JS, turning `text-only`'s `+1.7%` JS delta negative as well.
4. **Low-cost Option B escape hatch preserved:** Because D0 already isolated `design/*.json` as a single source of truth generating `src/generated/*.ts`, if a real downstream consumer later requires themes/recipes without a Rust toolchain, a pure-TSX `nsh-design-tokens` package can be published directly from `design/*.json` without changing any Rust control code.
