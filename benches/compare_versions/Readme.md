# Version Comparison Benchmark (`0.4.4` vs `0.5.0` vs `1.0.0`)

This benchmark suite compares `sscanf` `0.4.4`, `0.5.0`, and the local `1.0.0` (`dev` branch) across runtime parsing speed and compile-time / proc-macro overhead.

## Design

1. **Separate Cargo crates (`crates/v0_4_4`, `crates/v0_5_0`, `crates/v1_0_0`)**:
   - Avoids dependency-tree conflicts between different versions of `sscanf`.
   - Keeps each version's `Cargo.lock` and `target/` isolated so dependencies stay cached.
   - All three crates compile the exact same shared source files in `src/`.
2. **Cold vs. Warm measurements (in-process `Instant::now()`)**:
   - **Compile + Parse (1x)**: Spawns a fresh process per sample and times *only* the single `sscanf!` (or `sscanf_parser!` + `parse`) call inside the process. This guarantees a cold `static` / `OnceLock` cache on every sample while excluding OS process-startup overhead.
   - **Compile + 1000x Parse**: Spawns a fresh process per sample and times a cold start followed by 1,000 parses in a loop.
   - **Parse only (1x / 1000x)**: Warms up the static cache / constructs `Parser` outside the timer, then measures steady-state parsing across batches of 1,000 iterations.
3. **Comparable number regexes**:
   - `simple_str` and `complex_no_num` avoid numeric types completely.
   - `simple_num` and `complex_num` explicitly override every numeric placeholder's regex to `/[0-9]+/` (and `/[0-9]+(?:\.[0-9]+)?/` for `f64`) so `0.4.4` (`\d`) and `0.5.0+` (`[0-9]`) compile and match identical regexes.
4. **Proc-macro & compilation time**:
   - Dependencies are pre-built; only the benchmark crate is cleaned (`cargo clean -p`) before each run.
   - Measures `cargo check`, `cargo build --release`, and (when `nightly` is installed) `rustc -Z time-passes` (`expand_crate`, `type_check_crate`).
   - `compile_baseline` provides the zero-`sscanf` baseline so `Delta` columns isolate the compilation cost added by `sscanf`.

## Usage

```powershell
# Full benchmark suite (writes results/report.md, results/runtime.csv, results/compile.csv)
.\benches\compare_versions\run_benches.ps1

# Faster run with fewer samples
.\benches\compare_versions\run_benches.ps1 -Quick

# Run only compile-time or only runtime benchmarks
.\benches\compare_versions\run_benches.ps1 -SkipCompile
.\benches\compare_versions\run_benches.ps1 -SkipRuntime
```
