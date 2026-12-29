# rosu-pp

Rust port of osu!'s difficulty & performance calculators, **bit-exact** against C# `osu!` / `osu-tools PerformanceCalculator`.

The two C# repositories can be expected to be at `../osu/` and `../osu-tools/`.

## Test suite

| Test | What |
|------|------|
| `tests/difficulty.rs::basic_osu` | Single map, different mods, trivial fields only (ar, hp, hit windows, object counts) |
| `tests/difficulty.rs::ext_osu` | **n maps × m mods, bit-exact difficulty gate** |
| `tests/performance.rs::ext_osu` | **n maps × m mods, bit-exact performance gate** |
| `tests/performance.rs::ext_acc_osu` | **n maps × m mods, non-SS (non-full-combo) gate** |
| `tests/performance.rs::ext_acc_mania` | **n maps × m mods, non-SS (non-full-combo) mania gate** (pp + pp difficulty) |
| `tests/performance.rs::ext_acc_catch` | **n maps × m mods, non-SS (non-full-combo) catch gate** (pp) |
| `tests/performance.rs::ext_acc_taiko` | **n maps × m mods, non-SS (non-full-combo) taiko gate** (pp, pp difficulty, accuracy, estimated unstable rate) |
| `tests/difficulty.rs::ext_mania` | **n maps × m mods, bit-exact mania difficulty gate** (star rating + max combo) |
| `tests/performance.rs::ext_mania` | **n maps × m mods, bit-exact mania performance gate** (pp + pp difficulty) |
| `tests/difficulty.rs::ext_catch` | **n maps × m mods, bit-exact catch difficulty gate** (star rating + max combo) |
| `tests/performance.rs::ext_catch` | **n maps × m mods, bit-exact catch performance gate** (pp) |
| `tests/difficulty.rs::ext_taiko` | **n maps × m mods, bit-exact taiko difficulty gate** (all skills + factors + star rating + max combo) |
| `tests/performance.rs::ext_taiko` | **n maps × m mods, bit-exact taiko performance gate** (pp, pp difficulty, accuracy, estimated unstable rate) |
| `tests/decode.rs` | Beatmap decoding |
| `src/lib.rs` | Unit tests (decode, performance, etc.) |

All gates use **`to_bits()` equality** (no tolerance). Run: `cargo nextest run`.

Note: the osu!standard and taiko ext gates (`ext_osu`, `ext_acc_osu`, `ext_taiko`,
`ext_acc_taiko` in both `tests/difficulty.rs` and `tests/performance.rs`) are
`#[cfg(windows)]`-gated. C# `Math.Pow` and Rust `f64::powf`
both delegate to the platform libm (CRT on Windows, glibc on Linux) and differ by
up to 1 ULP per call, which compounds through the powf-based strain decay into
1-4 ULP diffs against refs baked on a different platform (proven by a 200k-input
`powf` fuzz: C# and Rust are bit-identical per-platform, but Windows and Linux
differ). The mania/catch gates pass on both platforms and stay un-gated. Refs are
baked on Windows; keep it that way when regenerating.

## Reference gates

- Regenerate C# refs: `python scripts/gen_ext_refs.py <mode> scripts/manifest_<mode>.txt tests/data/ext_refs_<mode>.rs` where `<mode>` is `osu` (manifest `scripts/manifest_osu.txt`), `mania` (`scripts/manifest_mania.txt`), `catch` (`scripts/manifest_catch.txt`) or `taiko` (`scripts/manifest_taiko.txt`), plus `python scripts/gen_ext_acc_refs.py <mode> scripts/manifest_<mode>.txt tests/data/ext_acc_refs_<mode>.rs` (same `<mode>` / manifest, for the non-SS non-full-combo gates). All shell out to `dotnet run --no-build -- simulate <mode> ...` in the sibling `../osu-tools/PerformanceCalculator` repo.
- Map selection: `python scripts/select_maps.py <beatmaps_dir> [max_samples] [mode]` buckets candidates by difficulty/rate/structure per mode (mania columns come from `CircleSize`, same as both decoders).
- The mania/catch/taiko manifests also append every osu!standard map from `scripts/manifest_osu.txt` (as a convert, `is_convert = true`), so the `std` -> `mania`/`catch`/`taiko` convert path is bit-exact-gated, not just the native-mode path.
- A gate failure means: assume the Rust port is wrong. Only regenerate refs after confirming the C# CLI output is correct by hand.
- All gates cover the same 7 fixed mod combos (NM, HR, DT, HD, FL, HD+EZ, HD+FL); the combo list is mirrored in `gen_ext_refs.py` and `gen_ext_acc_refs.py` — change both together.
- `gen_ext_acc_refs.py`'s osu driver keeps a hardcoded `MAPS` dict caching `(obj, sliders, large_ticks, max_combo)` probed from C# (osu does not expose these, so they can't be self-probed). The mania/catch/taiko drivers instead self-probe their totals from one full-combo C# call per map. Replacing a `resources/*.osu` for the osu driver requires re-probing that `MAPS` row, not just re-running the generator; the `assert st["great"] == g...` sanity checks exist to catch exactly this.

## Style

- Comments from C# should be copied over as-is and prefixed with `* `; do not use `* ` as prefix for own comments
- C#'s usage of `Math.<func>` should be mirrored with `f64::<func>` instead of `<var>.<func>` (e.g. `f64::max(my_var, 1.0)` instead of `my_var.max(1.0)`)
- Files should be in LF - *not* CRLF
- Do not use em-dashes, use simple "-" instead

## Git

- Do *not* commit changes yourself - leave it to the user.
