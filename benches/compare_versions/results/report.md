# sscanf Version Comparison Benchmark

Generated: 2026-12-06 19:28:39
Rustc: rustc 1.100.1 (20ddd0171 2026-11-25)

All numeric benchmarks override regexes to `[0-9]+` (and `[0-9]+(?:\.[0-9]+)?` for floats) so `0.4.4`, `0.5.0`, and `1.0.0` compile and match identical regexes.

## Runtime Performance (Median)

- **Compile + Parse (1x)**: Cold first call in-process (`Instant::now()`), excluding OS process startup.
- **Compile + 1000x Parse**: Cold start + 1000 parses in a loop.
- **Parse only (1x)**: Steady-state single parse latency (after static cache / `Parser` creation).
- **Parse only (1000x)**: Steady-state 1000 parses in a loop.

| Case | Version | API | Compile + Parse (1x) | Compile + 1000x Parse | Parse only (1x) | Parse only (1000x) |
| ---- | ------- | --- | -------------------: | ------------------------: | --------------: | --------------------: |
| simple_str | 0.4.4 | `sscanf!` | 481.00 us | 1.153 ms | 636.5 ns | 636.50 us |
| simple_str | 0.5.0 | `sscanf!` | 498.05 us | 174.940 ms | 77.53 us | 77.530 ms |
| simple_str | 0.5.0 | `sscanf_parser!` | 465.50 us | 1.049 ms | 581.0 ns | 580.95 us |
| simple_str | 1.0.0 (dev) | `sscanf!` | 423.65 us | 1.297 ms | 747.5 ns | 747.45 us |
| simple_str | 1.0.0 (dev) | `sscanf_parser!` | 421.35 us | 1.153 ms | 724.9 ns | 724.85 us |
| simple_num | 0.4.4 | `sscanf!` | 273.45 us | 444.80 us | 175.2 ns | 175.15 us |
| simple_num | 0.5.0 | `sscanf!` | 372.40 us | 62.274 ms | 56.54 us | 56.542 ms |
| simple_num | 0.5.0 | `sscanf_parser!` | 366.55 us | 491.20 us | 124.0 ns | 124.00 us |
| simple_num | 1.0.0 (dev) | `sscanf!` | 366.40 us | 671.20 us | 234.0 ns | 234.00 us |
| simple_num | 1.0.0 (dev) | `sscanf_parser!` | 363.60 us | 555.70 us | 193.6 ns | 193.60 us |
| complex_no_num | 0.4.4 | `sscanf!` | 1.485 ms | 10.619 ms | 9.22 us | 9.218 ms |
| complex_no_num | 0.5.0 | `sscanf!` | 1.646 ms | 981.870 ms | 852.61 us | 852.610 ms |
| complex_no_num | 0.5.0 | `sscanf_parser!` | 1.498 ms | 10.983 ms | 9.43 us | 9.428 ms |
| complex_no_num | 1.0.0 (dev) | `sscanf!` | 1.500 ms | 14.036 ms | 11.75 us | 11.745 ms |
| complex_no_num | 1.0.0 (dev) | `sscanf_parser!` | 1.481 ms | 11.688 ms | 10.04 us | 10.042 ms |
| complex_num | 0.4.4 | `sscanf!` | 1.256 ms | 8.868 ms | 7.99 us | 7.993 ms |
| complex_num | 0.5.0 | `sscanf!` | 1.477 ms | 751.388 ms | 652.65 us | 652.647 ms |
| complex_num | 0.5.0 | `sscanf_parser!` | 1.359 ms | 9.338 ms | 7.92 us | 7.923 ms |
| complex_num | 1.0.0 (dev) | `sscanf!` | 1.333 ms | 12.366 ms | 10.19 us | 10.195 ms |
| complex_num | 1.0.0 (dev) | `sscanf_parser!` | 1.301 ms | 10.130 ms | 8.54 us | 8.537 ms |

### Relative Comparison vs `0.4.4` (`sscanf!`)

| Case | Version | API | Compile + Parse (1x) | Compile + 1000x Parse | Parse only (1x) |
| ---- | ------- | --- | -------------------: | --------------------: | --------------: |
| simple_str | 0.5.0 | `sscanf!` | 1.04x slower (+3.5%) | 151.69x slower (+15068.7%) | 121.81x slower (+12080.7%) |
| simple_str | 0.5.0 | `sscanf_parser!` | 1.03x faster (-3.2%) | 1.10x faster (-9.1%) | 1.10x faster (-8.7%) |
| simple_str | 1.0.0 (dev) | `sscanf!` | 1.14x faster (-11.9%) | 1.12x slower (+12.5%) | 1.17x slower (+17.4%) |
| simple_str | 1.0.0 (dev) | `sscanf_parser!` | 1.14x faster (-12.4%) | 1.00x faster (-0.1%) | 1.14x slower (+13.9%) |
| simple_num | 0.5.0 | `sscanf!` | 1.36x slower (+36.2%) | 140.00x slower (+13900.4%) | 322.82x slower (+32182.0%) |
| simple_num | 0.5.0 | `sscanf_parser!` | 1.34x slower (+34.0%) | 1.10x slower (+10.4%) | 1.41x faster (-29.2%) |
| simple_num | 1.0.0 (dev) | `sscanf!` | 1.34x slower (+34.0%) | 1.51x slower (+50.9%) | 1.34x slower (+33.6%) |
| simple_num | 1.0.0 (dev) | `sscanf_parser!` | 1.33x slower (+33.0%) | 1.25x slower (+24.9%) | 1.11x slower (+10.5%) |
| complex_no_num | 0.5.0 | `sscanf!` | 1.11x slower (+10.9%) | 92.47x slower (+9146.5%) | 92.50x slower (+9149.7%) |
| complex_no_num | 0.5.0 | `sscanf_parser!` | 1.01x slower (+0.9%) | 1.03x slower (+3.4%) | 1.02x slower (+2.3%) |
| complex_no_num | 1.0.0 (dev) | `sscanf!` | 1.01x slower (+1.0%) | 1.32x slower (+32.2%) | 1.27x slower (+27.4%) |
| complex_no_num | 1.0.0 (dev) | `sscanf_parser!` | 1.00x faster (-0.3%) | 1.10x slower (+10.1%) | 1.09x slower (+8.9%) |
| complex_num | 0.5.0 | `sscanf!` | 1.18x slower (+17.6%) | 84.73x slower (+8373.4%) | 81.65x slower (+8065.0%) |
| complex_num | 0.5.0 | `sscanf_parser!` | 1.08x slower (+8.1%) | 1.05x slower (+5.3%) | 1.01x faster (-0.9%) |
| complex_num | 1.0.0 (dev) | `sscanf!` | 1.06x slower (+6.1%) | 1.39x slower (+39.5%) | 1.28x slower (+27.5%) |
| complex_num | 1.0.0 (dev) | `sscanf_parser!` | 1.04x slower (+3.5%) | 1.14x slower (+14.2%) | 1.07x slower (+6.8%) |

## Compilation & Proc-Macro Time (Median)

Dependencies are pre-built; only the benchmark binary crate is cleaned (`cargo clean -p`) and recompiled.
`Delta` columns subtract `compile_baseline` for that version to isolate the overhead added by `sscanf`.

| Version | Target | `cargo check` | Delta check | `cargo build --release` | Delta release | `expand_crate` (nightly) | Delta expand | `type_check_crate` (nightly) |
| ------- | ------ | ------------: | ----------: | ----------------------: | ------------: | -----------------------: | -----------: | ---------------------------: |
| 0.4.4 | `compile_baseline` | 222.8 ms | - | 350.8 ms | - | 10.0 ms | - | 2.0 ms |
| 0.4.4 | `compile_simple` | 880.3 ms | +657.5 ms | 2,714.0 ms | +2363.2 ms | 82.0 ms | +72.0 ms | 230.0 ms |
| 0.4.4 | `compile_complex` | 399.8 ms | +177.0 ms | 1,109.9 ms | +759.1 ms | 39.0 ms | +29.0 ms | 80.0 ms |
| 0.5.0 | `compile_baseline` | 223.9 ms | - | 348.9 ms | - | 10.0 ms | - | 3.0 ms |
| 0.5.0 | `compile_simple` | 393.6 ms | +169.7 ms | 1,840.6 ms | +1491.7 ms | 37.0 ms | +27.0 ms | 65.0 ms |
| 0.5.0 | `compile_complex` | 297.3 ms | +73.4 ms | 905.8 ms | +556.9 ms | 26.0 ms | +16.0 ms | 17.0 ms |
| 1.0.0 (dev) | `compile_baseline` | 234.5 ms | - | 340.9 ms | - | 10.0 ms | - | 3.0 ms |
| 1.0.0 (dev) | `compile_simple` | 462.9 ms | +228.4 ms | 1,683.9 ms | +1343.0 ms | 45.0 ms | +35.0 ms | 76.0 ms |
| 1.0.0 (dev) | `compile_complex` | 298.5 ms | +64.0 ms | 1,020.3 ms | +679.4 ms | 27.0 ms | +17.0 ms | 21.0 ms |

