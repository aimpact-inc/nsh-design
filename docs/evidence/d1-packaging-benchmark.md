# NSH Design D1 (`feat/d1-controls`) vs `0.3.2` (`d764f8d`) — Packaging & Build Cost Report (#13)

Apples-to-apples comparison of the D1 hybrid Rust+TSX candidate ([Issue #13](https://github.com/aimpact-inc/nsh-design/issues/13), `feat/d1-controls` snapshot `d16f6a2`) against the verified `0.3.2` (`d764f8d`) pure-TSX baseline ([`d0-baseline-0.3.2.md`](./d0-baseline-0.3.2.md)), conducted on the same machine, OS, NSH CLI binary, and Rust/Node toolchains for the [D1 packaging decision (`docs/rust-first-controls.md`, PR #18)](https://github.com/aimpact-inc/nsh-design/pull/18).

> **Revision note:** All measurements were run against a clean `git archive d16f6a2` snapshot in an isolated scratch directory without modifying the working tree. The follow-up parity fix commit `d16f6a2..47b3234` touched only 5 files (`src/button.tsx`, `src/native/button.rs`, `src/runtime.rs`, `src/typography.tsx`, `tests/d1_controls.rs`) with zero changes to `Cargo.toml`, `nsh.json`, `src/lib.rs`, `src/generated/*`, `data/*`, or `examples/gallery/nsh.lock`.

---

## 1. Executive Summary & Side-by-Side Delta

### 1.1 Headline Packaging & Toolchain Delta

| Dimension | `0.3.2` Baseline (`d764f8d`) | D1 Candidate (`d16f6a2`) | Delta / Impact |
| --- | --- | --- | --- |
| Package architecture | Pure TSX nshm (`module = None`, empty doc-only `src/lib.rs`) | Hybrid Rust+TSX nshm (`#[native_module("nsh-design/native")]` + all 6 `nsh.json` TSX exports) | Single versioned crate; all 6 public imports preserved |
| `Cargo.toml` normal deps | `0` deps, `0` features | `nsh-core = "0.9"`, `nsh-base = { version = "0.9", default-features = false }` | Zero QuickJS (`nsh-js`/`quickjs*`), zero `naga`/`shader`, zero `resvg`, zero heavy `nsh-base` features (`editor`/`highlight`/`plot`/`rich-editor`/`term`) |
| TSX consumer Rust toolchain required? | **No** (all 4 consumers pass `check`/`build`/`package` with `cargo`/`rustc` removed from `PATH`) | **Yes — mandatory for ALL consumers**, including `text-only` and `helper-only` (`cardVariants` + `designTheme`), on both cold and warm caches | **Breaking prerequisite change** for prebuilt-host TSX consumers (`nsh-dev-ui`, `gen-ui` tests, etc.) |
| `nsh package --target linux` fallback | Falls back cleanly to prebuilt `nsh-linux-app` (`~4.5 s`, no Rust/GTK4 needed) | **Hard error** if Rust or GTK4/glib/WebKitGTK dev headers are missing | Prebuilt runner cannot serve third-party `nsh-design/native` |
| `nsh package --target web` | Prunes prebuilt `nsh-browser.wasm` (`14.7–22.4 s`, no Rust needed) | Compiles custom `nsh-app-nsh-design-web` via `cargo --target wasm32-unknown-unknown --profile web` (`--features browser,linkable`); verified **per-component Web splitting** (`14` `ui_set_part!` gates + `__set`) | Requires `cargo`/`rustc` + `wasm32-unknown-unknown` target (plus `clang` + `llvm-ar` (`llvm`) on Linux for `zstd-sys`) |
| Shared `~/.nsh` disk footprint (consumer) | `~0 B` (no native builds) | **`1.9 GiB`** (`~/.nsh/nshms` + `~/.nsh/builds/<hash>` shared Cargo workspace) | Amortized across all TSX apps pinning the same `nsh-design` |
| Cold first-install TSX `nsh check` (`minimal-root`, Git install) | `0.222 s` | **`424.524 s`** (`7m 05s`, populates `~/.nsh/builds/<hash>`) | One-time per-machine cold Rust compile cost on 2 vCPU |
| Second-app TSX `nsh check` (warm `~/.nsh/builds/<hash>`) | `0.238–0.248 s` | **`1.541–1.562 s`** clean `.nsh` / **`1.332–1.481 s`** warm | Shared build cache eliminates cold compile for subsequent apps |
| `examples/gallery` `nsh check` (`--path` dep) | `0.292 s` clean / `0.327 s` warm | **`560.943 s`** clean (`cargo check` 3m 48s + `describe` 5m 30s) / **`4.503 s`** warm | Path deps build in app-local `target/` rather than `~/.nsh/builds` |
| TSX release `bundle.js` / `bundle.nshc` (`minimal-root`) | `42,947 B` / `49,043 B` | **`6,882 B` (-84.0%)** / **`9,455 B` (-80.7%)** | Lucide SVGs & control recipes moved to Rust |
| TSX release `bundle.js` / `bundle.nshc` (`text-only`) | `120,167 B` / `121,099 B` | **`3,322 B` (-97.2%)** / **`3,995 B` (-96.7%)** | 116 KB base64 WOFF2 fonts moved to Rust |
| TSX release `bundle.js` / `bundle.nshc` (`liquid-glass`) | `45,503 B` / `50,956 B` | **`10,424 B` (-77.1%)** / **`12,738 B` (-75.0%)** | WGSL lens stays opt-in in TSX; Button/Icons in Rust |
| TSX release `bundle.js` / `bundle.nshc` (`helper-only`) | `5,277 B` / `6,142 B` | **`5,919 B` (+12.2%)** / **`6,671 B` (+8.6%)** | Calls `Recipes.cardVariants` from `nsh-design/native` |
| TSX release `bundle.js` / `bundle.nshc` (`examples/gallery`) | `200,063 B` / `217,883 B` | **`45,646 B` (-77.2%)** / **`59,679 B` (-72.6%)** | Dev bundle: `82,624 B` JS (-65.7%) / `266,171 B` `.nshc` (-39.5%) |
| Default / text-only / helper-only `shader` feature | **Excluded** (`js,svg,net,webp`) | **Excluded** (`js,svg,net,webp`) | Strict opt-in shader isolation preserved 100% |
| `cargo package` (`.crate` / files) | `154,757 B` (`67` files) · `0.324 s` clean | **`328,656 B`** (`96` files, `+112.4%`) · `320.331 s` clean / `2.350 s` warm | Note: legacy unused `src/generated/fonts.ts` (`116 KiB`) & SVG bodies in `lucide.ts` (`33 KiB`) still packaged (cleanup tracked in D5 / `#17`) |
| Pure-Rust consumer (`examples/gallery-rs`) | *(not possible in 0.3.2)* | Compiles cleanly for host (`889,460 B` `.rlib`) & `wasm32-unknown-unknown` (`328,824 B` `.rlib`), **zero QuickJS**, **zero `shader`** | Unlocks Rust-only desktop & WASM apps |

---

## 2. Environment & Tool Versions (Identical to 0.3.2 Baseline)

- **Host:** Ubuntu 24.04.5 LTS (`Linux x86_64`), 2 vCPU (`Intel(R) Xeon(R) CPU @ 2.30GHz`), `7.8 GiB` RAM
- **CLI / Compilers:** `nsh 0.9.0 (24aaed6)` (with `nsh-web.tar.gz` installed in an isolated scratch copy for Web tests), `rustc 1.100.0 (0ef1bc386 2026-11-09)` / `cargo 1.100.0` (targets: `x86_64-unknown-linux-gnu`, `wasm32-unknown-unknown`), Node `v22.23.5`, npm `12.2.2`, TypeScript `7.0.2` (cached in `~/.cache/nsh`)
- **Isolation:** TSX consumer Git-install tests ran with `HOME="$BENCH/bench-home"` (keeping `CARGO_HOME`, `RUSTUP_HOME`, and `XDG_CACHE_HOME` pointing at the shared toolchain/cache directories) so `~/.nsh/nshms` and `~/.nsh/builds` started 100% empty.

> **Concurrency caveat:** `cargo package` clean (`320.3 s`) and host `--release` (`~12 min` split across resume) overlapped partially with parallel verification on this 2-vCPU VM; `wasm32-unknown-unknown --release` (`346.2 s`) and `examples/gallery` (`560.9 s`) ran on an otherwise idle VM.

---

## 3. Crate, Offline `.crate`, and Pure-Rust Consumer (`examples/gallery-rs`) Benchmarks

### 3.1 `tools/`, `cargo package`, and Offline Unpacked `.crate`

| Check | `0.3.2` (`d764f8d`) | D1 (`d16f6a2`) | Notes |
| --- | ---: | ---: | --- |
| `nsh.json` == `Cargo.toml` version | `0.3.2` == `0.3.2` | `0.3.2` == `0.3.2` *(snapshot)* → **`0.4.0` == `0.4.0`** | Bumped to `0.4.0` under approved Option A (see §5 & §6) |
| `tools/` `npm ci --ignore-scripts` | `7.965 s` | `6.704 s` | Same 3 pinned devPackages (`lucide-static@1.91.0`, `inter@5.3.2`, `jetbrains-mono@5.3.1`) |
| `tools/` `npm run check` (clean / warm) | `0.278 s` / `0.275 s` | `0.325 s` / `0.300 s` | Verifies all TS, Rust, `.woff2`, and `LICENSE-*.txt` projections |
| `cargo package` (clean / warm) | `0.324 s` / `0.170 s` | `320.331 s` / `2.350 s` | Compiles `nsh-core` + `nsh-base` + `nsh-design` during Cargo verify step |
| Packaged files / unpacked / `.crate` size | `67` files · `327.4 KiB` (`335,244 B`) · `154,757 B` | **`96` files · `767.9 KiB` (`786,319 B`) · `328,656 B`** | +29 files (`data/`, `fixtures/`, `tests/`, `src/generated/*.rs`, `src/generated/fonts/*.woff2`, `src/*.rs`, `src/native/*.rs`) |
| Unpacked `.crate` offline Rust checks (`tools/` absent) | — | Host `cargo check --offline`: `216.902 s` · `wasm32-unknown-unknown` `cargo check --offline`: `173.320 s` (warm `1.112 s`) | Zero `tools/generate.mjs` needed; all `data/`, `fixtures/`, `src/generated/fonts/*.woff2`, and `LICENSE-*.txt` present |
| Unpacked `.crate` offline TSX install (`CARGO_NET_OFFLINE=true`, `tools/` absent) | — | `nsh add --path`: `rc=0` · `nsh check`: `128.047 s` (warm deps) · `nsh build --release`: `1.139 s` (`6.6 KB js`, `8.9 KB bytecode`) | Offline TSX install succeeds cleanly with `cargo`/`rustc` + cached crates |

> **D5 `.crate` size note (`#17`):** In `d16f6a2`, `src/generated/fonts.ts` (`116 KiB` base64 WOFF2) is no longer imported anywhere in `src/` or `examples/`, and `src/generated/lucide.ts` (`33 KiB`) is imported solely via `import type { shapes }` in `src/icon.tsx` for `IconName`. Removing unused `src/generated/fonts.ts`, emitting a type-only `IconName` union, and evaluating optional `fonts` / `icons` Cargo features are tracked for D5 ([Issue #17](https://github.com/aimpact-inc/nsh-design/issues/17)).

### 3.2 Pure-Rust Desktop & `wasm32-unknown-unknown` Builds (Zero QuickJS, Zero Shader)

Commands run against clean `repo-d16f6a2`:

```sh
cargo tree --manifest-path Cargo.toml -e features -e no-dev --depth 2
cargo tree --manifest-path Cargo.toml --target wasm32-unknown-unknown -e no-dev
cargo build --offline --release
cargo build --offline --target wasm32-unknown-unknown --release
CARGO_TARGET_DIR="$SNAP/target" cargo build --offline --manifest-path examples/gallery-rs/Cargo.toml --release
CARGO_TARGET_DIR="$SNAP/target" cargo build --offline --manifest-path examples/gallery-rs/Cargo.toml --target wasm32-unknown-unknown --release
```

| Target & Crate | `0.3.2` Clean / Warm | `0.3.2` `.rlib` Size | D1 Clean / Warm | D1 `.rlib` Size |
| --- | ---: | ---: | ---: | ---: |
| `nsh-design` host (`x86_64-unknown-linux-gnu`) `--release` | `0.096 s` / `0.040 s` | `23,274 B` | `~718 s` *(resumed across 2 runs)* / **`0.684 s`** | **`5,366,162 B`** (`5.12 MiB`) |
| `nsh-design` `wasm32-unknown-unknown` `--release` | `0.113 s` / `0.043 s` | `21,704 B` | **`346.155 s`** *(host proc-macros warm)* / **`0.937 s`** | **`3,834,942 B`** (`3.66 MiB`) |
| `examples/gallery-rs` host `--release` | *(n/a)* | *(n/a)* | **`20.536 s`** *(on warm deps)* / **`0.609 s`** | **`889,460 B`** (`868.6 KiB`) |
| `examples/gallery-rs` `wasm32-unknown-unknown` `--release` | *(n/a)* | *(n/a)* | **`12.524 s`** *(on warm deps)* / **`0.658 s`** | **`328,824 B`** (`321.1 KiB`) |

**Verified `cargo tree -e features -e no-dev` (identical hygiene on host & `wasm32-unknown-unknown`, both root `nsh-design` and `examples/gallery-rs`):**
- Direct dependencies: `nsh-core v0.9.0` (default features only — NO `shader`, NO `svg`) and `nsh-base v0.9.0` (`default-features = false`).
- Forbidden-crate grep (`quickjs|nsh-js|naga|shader|resvg|ropey|syntect|vte|imara-diff`): **0 matches** on host and `wasm32-unknown-unknown` for both `nsh-design` and `examples/gallery-rs`.

---

## 4. Minimal TSX Consumers & `examples/gallery` Comparison (`d16f6a2` vs `d764f8d`)

The exact same 4 minimal `App.tsx` fixtures from `0.3.2` (`minimal-root`, `text-only`, `liquid-glass`, `helper-only`) plus a 5th `all-6-subpaths` consumer were installed via local Git (`nsh add "file://$SNAP" --rev "$REV"`) into clean `BENCH_HOME/.nsh` using a staged benchmark script that captured timings, byte sizes, emitted external imports, and resolved native features.

### 4.1 Toolchain Prerequisite Test (`cargo` / `rustc` Stripped from `PATH`)

| Consumer | `0.3.2` No-Rust `check` / `build --release` | D1 Cold No-Rust `check` / `build --release` | D1 Warm-Cache No-Rust `check` / `build --release` | D1 No-Rust `package --target web` |
| --- | :---: | :---: | :---: | :---: |
| `minimal-root` (`nsh-design`) | **Pass** (`0.251 s` / `0.139 s`) | **FAIL** (`exit 1`) | **FAIL** (`exit 1`) | **FAIL** (`exit 1`) |
| `text-only` (`nsh-design/typography`) | **Pass** (`0.158 s` / `0.074 s`) | **FAIL** (`exit 1`) | **FAIL** (`exit 1`) | **FAIL** (`exit 1`) |
| `liquid-glass` (`nsh-design/liquid`) | **Pass** (`0.216 s` / `0.104 s`) | **FAIL** (`exit 1`) | **FAIL** (`exit 1`) | **FAIL** (`exit 1`) |
| `helper-only` (`cardVariants`, `cn`, `designTheme`) | **Pass** (`0.311 s` / `0.104 s`) | **FAIL** (`exit 1`) | **FAIL** (`exit 1`) | **FAIL** (`exit 1`) |

Exact error across all 4 consumers (cold and warm):
```text
error run cargo metadata: No such file or directory (os error 2)
```
And on `nsh add`, NSH 0.9.0 explicitly prints:
```text
Note nsh-design has Rust, so this app now builds with the Rust toolchain (https://rustup.rs)
→ building the app's nshm in the background for `nsh run` (log: .../.nsh/builds/prebuild.log)
```

**Answer to PR #18 question ("Check whether importing a helper alone changes the toolchain required by that consumer"):** **Yes.** Because `nsh-cli`'s `Manifest::read` discovers `#[native_module("nsh-design/native")]` at the package level (before JS bundling/tree-shaking), **even importing `cardVariants` or `designTheme` alone requires `cargo`/`rustc` on `PATH` for `nsh check`, `nsh build`, `nsh test`, and `nsh package`** — and even when `~/.nsh/builds` is already warm, NSH still invokes `cargo metadata` / `cargo build --profile describe` on every command.

### 4.2 Elapsed Timings: Fresh Cold Cache vs Shared Warm Cache (`0.3.2` vs D1)

| Consumer (Cache State) | `init` + `add` (`0.3.2` → D1) | `nsh check` Clean (`0.3.2` → D1) | `nsh check` Warm (`0.3.2` → D1) | `nsh build` Dev Clean / Warm (D1) | `nsh build --release` Clean (`0.3.2` → D1) | `nsh build --release` Warm (`0.3.2` → D1) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `minimal-root` (**cold** `~/.nsh/builds`) | `0.070 s` → `0.500 s` | `0.222 s` → **`424.524 s`** | `0.239 s` → **`2.954 s`** | `1.142 s` / `1.155 s` | `0.133 s` → **`1.233 s`** | `0.108 s` → **`1.339 s`** |
| `text-only` (**warm** `~/.nsh/builds`) | `0.079 s` → `0.095 s` | `0.238 s` → **`1.562 s`** | `0.181 s` → **`1.332 s`** | `1.129 s` / `1.303 s` | `0.081 s` → **`1.110 s`** | `0.074 s` → **`1.112 s`** |
| `liquid-glass` (**warm** `~/.nsh/builds`) | `0.069 s` → `0.123 s` | `0.225 s` → **`1.557 s`** | `0.238 s` → **`1.481 s`** | `1.153 s` / `1.270 s` | `0.128 s` → **`1.166 s`** | `0.104 s` → **`1.290 s`** |
| `helper-only` (**warm** `~/.nsh/builds`) | `0.073 s` → `0.129 s` | `0.248 s` → **`1.541 s`** | `0.222 s` → **`1.397 s`** | `1.207 s` / `1.061 s` | `0.102 s` → **`1.223 s`** | `0.102 s` → **`1.266 s`** |
| `all-6-subpaths` (**warm** `~/.nsh/builds`) | — | **`1.549 s`** | — | — | **`1.190 s`** | — |
| `examples/gallery` (**cold** `--path` `target/`) | — | `0.292 s` → **`560.943 s`** | `0.327 s` → **`4.503 s`** | `1.870 s` / `1.990 s` | `0.142 s` → **`1.567 s`** | `0.146 s` → **`2.195 s`** |

*Note on `nsh add` background prebuild:* `nsh add` spawns a detached `nsh prebuild` daemon compiling the shared `~/.nsh/builds/<hash>` workspace (contributing to `minimal-root`'s cold `424.5 s` check on 2 vCPUs and growing `~/.nsh` to `1.9 GiB`). For Git-pinned dependencies, all subsequent TSX apps on the same machine reuse `~/.nsh/builds/<hash>` and finish `nsh check` in `~1.5 s` and `nsh build --release` in `~1.1–1.3 s`.

### 4.3 JS & QuickJS Bytecode Artifact Sizes (`0.3.2` vs D1)

| Consumer | Dev `bundle.js` (`0.3.2` → D1) | Dev `bundle.nshc` (`0.3.2` → D1) | Release `bundle.js` (`0.3.2` → D1) | Release `bundle.nshc` (`0.3.2` → D1) |
| --- | ---: | ---: | ---: | ---: |
| `minimal-root` | `53,966` → **`18,319 B`** (-66.1%) | `77,996` → **`28,365 B`** (-63.6%) | `42,947` → **`6,882 B`** (-84.0%) | `49,043` → **`9,455 B`** (-80.7%) |
| `text-only` | `121,636` → **`5,711 B`** (-95.3%) | `124,384` → **`9,553 B`** (-92.3%) | `120,167` → **`3,322 B`** (-97.2%) | `121,099` → **`3,995 B`** (-96.7%) |
| `liquid-glass` | `56,821` → **`22,014 B`** (-61.3%) | `73,473` → **`26,315 B`** (-64.2%) | `45,503` → **`10,424 B`** (-77.1%) | `50,956` → **`12,738 B`** (-75.0%) |
| `helper-only` | `9,745` → **`13,308 B`** (+36.6%) | `10,049` → **`10,472 B`** (+4.2%) | `5,277` → **`5,919 B`** (+12.2%) | `6,142` → **`6,671 B`** (+8.6%) |
| `all-6-subpaths` | — | — | **`13,693 B`** | **`16,871 B`** |
| `examples/gallery` | `240,668` → **`82,624 B`** (-65.7%) | `439,813` → **`266,171 B`** (-39.5%) | `200,063` → **`45,646 B`** (-77.2%) | `217,883` → **`59,679 B`** (-72.6%) |

### 4.4 Resolved External Imports, Native Feature Trees, Web Splitting & Shader Isolation

| Consumer | `"nsh-design/native"` Imports in Release Bundle | `"nsh/base"` Imports | Emitted `element(...)` Tags | Resolved NSH Runner Cargo Features (`--no-default-features --features ...`) | `shader` Decision | WGSL `sample_backdrop` in `.js`/`.nshc` | Base64 WOFF2 / SVG Data URLs in JS |
| --- | --- | --- | --- | --- | --- | :---: | :---: |
| `minimal-root` | `Badge`, `Button`, `Card`, `Icon`, `Recipes` | `Switch` | `text`, `view` | `js,svg,net,webp` | `leave out shader` | **No** | **No** / **No** |
| `text-only` | `Text` | *(none)* | `view` | `js,svg,net,webp` | `leave out shader` | **No** | **No** / **No** |
| `helper-only` | `Recipes` | *(none)* | `text`, `view` | `js,svg,net,webp` | `leave out shader` | **No** | **No** / **No** |
| `liquid-glass` | `Button`, `Recipes` | *(none)* | **`shader`**, `text`, `view` | `js,shader,svg,net,webp` | **`keep shader` (`nsh_feature_shader`)** | **Yes** | **No** / **No** |
| `all-6-subpaths` | `Badge`, `Button`, `Card`, `DesignRuntime`, `Icon`, `Recipes`, `Text` | *(none)* | **`shader`**, `text`, `view` | `js,shader,svg,net,webp` | **`keep shader`** | **Yes** | **No** / **No** |
| `examples/gallery` | `Badge`, `Button`, `Card`, `DesignRuntime`, `Icon`, `IconButton`, `Recipes`, `Text` | `Checkbox`, `Dialog`, `Progress`, `Radio`, `RadioGroup`, `Select`, `Slider`, `Switch`, `Tab`, `Tabs` | `input`, `scroll`, **`shader`**, `text`, `view` | `js,shader,svg,net,webp` | **`keep shader` (`nsh_feature_shader`)** | **Yes** | **No** / **No** |

- **All 14 other optional NSH runner features** (`editor`, `rich-editor`, `plot`, `term`, `emoji-picker`, `highlight`, `math`, `zlib`, `crypto`, `websocket`, `updater`, `webview`, `sound`, `media`) remain `leave out` across every consumer.
- **Generated Declarations (`.nsh/types/nsh-design/native.d.ts`):** `318` lines (`17,506 B`), zero missing-doc-comment warnings (`nsh check` clean across all 5 apps + `examples/gallery`), exact JSDoc comments, `ComponentHostProps` inheritance, and all 6 subpath imports verified working together in `all-6-subpaths`.
- **Verified Per-Component Web Splitting (`~/.nsh/builds/<hash>/web/lib.rs`):** NSH 0.9.0 generated 15 independent `nsh_platform_web::ui_set_part!` gates (`__set` + all 14 individual components: `Card`, `CardHeader`, `CardTitle`, `CardDescription`, `CardAction`, `CardContent`, `CardFooter`, `Badge`, `StatusIcon`, `Button`, `IconButton`, `Icon`, `Spinner`, `Text`), confirming flat `#[native_module]` registration enables per-component WASM pruning when packaging for Web (`cargo build -p nsh-app-nsh-design-web --features browser,linkable --target wasm32-unknown-unknown --profile web`).
- **Native Runner Packaging Caveat:**
  - `nsh package --target linux` now compiles `-p nsh-app-nsh-design-linux-app --no-default-features --features js,svg,net,webp --profile runner` (or `+shader` for `liquid-glass`) and **hard-fails** without GTK4/glib/WebKitGTK dev headers (cannot fall back to the prebuilt `54.7 MB` `nsh-linux-app`).
  - `nsh package --target web` now compiles `-p nsh-app-nsh-design-web --features browser,linkable --target wasm32-unknown-unknown --profile web` (`opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`) instead of pruning the prebuilt `nsh-browser.wasm`, and on Linux also requires `clang` and `llvm-ar` (`llvm`) for `zstd-sys`.

---

## 5. Cached Previous-Version Upgrade Test (`0.3.2` → D1)

Tested in an isolated `HOME="$BENCH/upgrade-home"` against a simulated local Git repo (`repo-upgrade-sim`) with three sequential commits:
1. Commit `4aab08f3c52f`: `0.3.2` baseline (`d764f8d`, pure TSX, no `module`)
2. Commit `d2c4069d1223`: D1 (`d16f6a2`, kept at `version = "0.3.2"`, adds `"module": "nsh-design/native"`)
3. Commit `f4938f4d28d4`: D1 (`d16f6a2` bumped to `version = "0.4.0"` in both `Cargo.toml` and `nsh.json`)

**Observed Results:**
- Direct `--rev` Git installs cache under `~/.nsh/nshms/<repo-path>/<12-char-commit>/`, so switching `--rev` from `4aab08f3c52f` → `d2c4069d1223` → `f4938f4d28d4` created distinct commit-keyed cache directories, updated `nsh.lock` `"commit"`, `"dir"`, and `"module": "nsh-design/native"` cleanly, and coexisted safely with `0.3.2` still cached in `~/.nsh/nshms/`.
- However, `nsh-design` is also distributed via versioned tags/crates.io (`0.3.2` vs `0.4.0`), where NSH's version-keyed install cache & SemVer resolvers (`^0.3.0` in `nsh-dev-ui/nsh.json`!) **MUST NOT** silently pull a Rust-toolchain-requiring release into `0.3.x` consumers. Bumping `Cargo.toml` and `nsh.json` together to **`0.4.0`** (breaking minor under `0.x`) prevents automatic `^0.3.0` breakage for `nsh-dev-ui` and existing `0.3.2` TSX users.

---

## 6. Finalized D1 Packaging Decision & `gen-ui` Convergence (PR #18 / Issue #11)

Evaluating against every gate in `docs/rust-first-controls.md` ("D1 packaging decision"):

| PR #18 Gate | D1 Result | Status |
| --- | --- | :---: |
| Package resolution preserves all 6 existing imports (`nsh-design`, `/icons`, `/typography`, `/themes`, `/motion`, `/liquid`) | Verified in `all-6-subpaths`, `examples/gallery`, and unpacked `.crate` | **PASS** |
| Native Rust build has ZERO QuickJS (`nsh-js`/`quickjs*`) | Verified in `cargo tree -e features -e no-dev` for `nsh-design` and `examples/gallery-rs` (host & `wasm32`) | **PASS** |
| Opt-in `shader` / liquid lens stays unreachable from default, text-only, and helper-only builds | Verified in `bundle.js`, `bundle.nshc`, and NSH `native_features` (`leave out shader`) | **PASS** |
| Native compilation necessity for existing TSX consumers | **Required for ALL TSX consumers** (including `helper-only` and `text-only`), adding `~7 min` cold shared-cache build on 2 vCPUs (`~1.5 s` warm across apps), `1.9 GiB` `~/.nsh` cache, `wasm32-unknown-unknown` + `clang`/`llvm-ar` (`llvm`) on Linux for Web packaging, and OS desktop dev headers for Linux packaging | **APPROVED (`0.4.0`)** |

### Approved Decision: Option A (`0.4.0`)

Option A (single versioned hybrid Rust+TSX `nsh-design` crate on a breaking minor bump to **`0.4.0`**) is **approved and finalized**, aligned with `gen-ui` convergence ([`#11#issuecomment-7694982107`](https://github.com/aimpact-inc/nsh-design/issues/11#issuecomment-7694982107)):

1. **Single versioned hybrid package (`0.4.0`), preserving `0.3.2` for `^0.3` TSX consumers:**
   - All technical gates pass cleanly: zero QuickJS and zero runtime `serde_json` in Rust builds, zero shader/heavy-feature leakage, `77%–97%` smaller TSX JS/bytecode payloads, verified per-component Web splitting (`14` components + `__set`), and `~1.5 s` warm cross-app builds via `~/.nsh/builds/<hash>`.
   - Keeping `0.3.2` untouched on the pure-TSX line and publishing the Rust-first hybrid package as **`0.4.0`** guarantees zero surprise breakage for prebuilt-host `^0.3` TSX consumers (such as `nsh-dev-ui`).
2. **Documented `0.3.2 → 0.4.0` consumer toolchain prerequisites (see `README.md`):**
   - TSX consumers upgrading to `0.4.0` require Rust (`rustup.rs`, edition 2024), `wasm32-unknown-unknown` plus `clang` and `llvm-ar` (`llvm`) on Linux for `nsh package --target web` (`zstd-sys`), and platform native build headers (`gtk4`, `glib`, `webkitgtk`) for `nsh package --target linux`.
   - CI jobs building TSX consumers of `0.4.0` should cache `~/.nsh/builds` (and `$CARGO_HOME`) to amortize the cold compile into `~1.5–4.5 s` warm runs.
3. **`gen-ui` convergence & D5 (`#17`) follow-up:**
   - Per-engine state isolation (zero process-global mutable statics), host custom-token preservation (`ai-narrative`, `ai-narrative-foreground`, `ai-narrative-rule` across `design_theme`, `apply_theme`, and `reset_theme`), strict `from_json_lenient` parity, and uniform typed `.apply(...)` style recipes on host-owned views are locked in.
   - Optional `fonts` and `icons` Cargo feature gates and removing unused legacy `src/generated/fonts.ts` / trimming `src/generated/lucide.ts` are tracked for D5 ([Issue #17](https://github.com/aimpact-inc/nsh-design/issues/17)).

---

## 7. Reproducibility Summary

To reproduce these measurements from any clean checkout:

1. Export clean snapshots of `0.3.2` (`d764f8d`) and the D1 commit via `git archive <rev>` into a temporary directory.
2. Run `cargo tree -e features -e no-dev`, `cargo build --release` (host and `wasm32-unknown-unknown`), and `cargo package --offline` on the root crate and `examples/gallery-rs`.
3. Create the five minimal TSX consumer fixtures (`minimal-root`, `text-only`, `liquid-glass`, `helper-only`, `all-6-subpaths`) in an isolated `HOME` with `nsh add "file://$SNAP" --rev "$REV"`, and compare `nsh check`, `nsh build`, `nsh build --release`, and `nsh package` timings, emitted bundle sizes, and resolved native features with and without `cargo`/`rustc` on `PATH`.
