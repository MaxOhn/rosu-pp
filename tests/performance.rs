use std::panic::{self, UnwindSafe};

use rosu_pp::{
    Beatmap,
    catch::{CatchPerformance, CatchPerformanceAttributes},
    mania::{ManiaPerformance, ManiaPerformanceAttributes},
    osu::{OsuPerformance, OsuPerformanceAttributes},
    taiko::{TaikoPerformance, TaikoPerformanceAttributes},
};

use self::common::*;

mod common;

include!("data/ext_refs_osu.rs");
include!("data/ext_refs_mania.rs");
include!("data/ext_refs_catch.rs");
include!("data/ext_refs_taiko.rs");
include!("data/ext_acc_refs_osu.rs");
include!("data/ext_acc_refs_mania.rs");
include!("data/ext_acc_refs_catch.rs");
include!("data/ext_acc_refs_taiko.rs");

macro_rules! test_cases {
    ( $mode:ident: $path:ident {
        $( $( $mods:ident )+ => {
            $( $key:ident: $value:expr $( , )? )*
        } ;)*
    } ) => {
        let map = Beatmap::from_path(common::$path).unwrap();

        $(
            let mods = 0 $( + $mods )*;
            let (calc, expected) = test_cases!(@$mode { map, $( $key: $value, )* });
            let actual = calc.mods(mods).calculate().unwrap();
            run(&actual, &expected, mods);
        )*
    };
    ( @Taiko {
        $map: ident,
        pp: $pp:expr,
        pp_acc: $pp_acc:expr,
        pp_difficulty: $pp_difficulty:expr,
        estimated_unstable_rate: $estimated_unstable_rate:expr,
    }) => {
        (
            TaikoPerformance::from(&$map),
            TaikoPerformanceAttributes {
                pp: $pp,
                pp_acc: $pp_acc,
                pp_difficulty: $pp_difficulty,
                estimated_unstable_rate: $estimated_unstable_rate,
                ..Default::default()
            },
        )
    };
    ( @Catch {
        $map:ident,
        pp: $pp:expr,
    }) => {
        (
            CatchPerformance::from(&$map),
            CatchPerformanceAttributes {
                pp: $pp,
                ..Default::default()
            },
        )
    };
    ( @Mania {
        $map:ident,
        pp: $pp:expr,
        pp_difficulty: $pp_difficulty:expr,
    }) => {
        (
            ManiaPerformance::from(&$map),
            ManiaPerformanceAttributes {
                pp: $pp,
                pp_difficulty: $pp_difficulty,
                ..Default::default()
            },
        )
    };
}

#[test]
fn basic_taiko() {
    test_cases! {
        Taiko: TAIKO {
            NM => {
                pp: 130.26636361095524,
                pp_acc: 96.78147528038076,
                pp_difficulty: 33.48488833057447,
                estimated_unstable_rate: Some(146.3238357972284),
            };
            HD => {
                pp: 138.19467202359527,
                pp_acc: 104.04008592640932,
                pp_difficulty: 34.15458609718596,
                estimated_unstable_rate: Some(146.3238357972284),
            };
            HR => {
                pp: 166.70246243922367,
                pp_acc: 130.199707606265,
                pp_difficulty: 36.50275483295865,
                estimated_unstable_rate: Some(120.87621218031913),
            };
            DT => {
                pp: 265.5965861527287,
                pp_acc: 173.17170928637316,
                pp_difficulty: 92.42487686635559,
                estimated_unstable_rate: Some(97.54922386481894),
            };
        }
    };
}

#[test]
fn convert_taiko() {
    #[cfg(target_os = "windows")]
    test_cases! {
        Taiko: OSU {
            NM => {
                pp: 372.4458760719575,
                pp_acc: 219.22939331130095,
                pp_difficulty: 153.2164827606566,
                estimated_unstable_rate: Some(81.74165086164196),
            };
            HD => {
                pp: 373.2119584857609,
                pp_acc: 219.22939331130095,
                pp_difficulty: 153.9825651744599,
                estimated_unstable_rate: Some(81.74165086164196),
            };
            HR => {
                pp: 452.2496503558973,
                pp_acc: 257.68276454682626,
                pp_difficulty: 194.56688580907107,
                estimated_unstable_rate: Some(70.84276408008971),
            };
            DT => {
                pp: 769.13039895928,
                pp_acc: 383.9741667379375,
                pp_difficulty: 385.1562322213426,
                estimated_unstable_rate: Some(54.49443390776131),
            };
        }
    }
}

#[test]
fn basic_catch() {
    test_cases! {
        Catch: CATCH {
            NM => { pp: 112.72215339177879 };
            HD => { pp: 135.26658407013454 };
            HD HR => { pp: 231.1954012763412 };
            DT => { pp: 245.48176596381523 };
        }
    };
}

#[test]
fn convert_catch() {
    test_cases! {
        Catch: OSU {
            NM => { pp: 232.34402311853054 };
            HD => { pp: 256.159282164472 };
            HD HR => { pp: 327.3523805137957 };
            DT => { pp: 502.8408227990554 };
        }
    };
}

#[test]
fn basic_mania() {
    test_cases! {
        Mania: MANIA {
            NM => { pp: 108.92297471705167, pp_difficulty: 108.92297471705167 };
            EZ => { pp: 54.46148735852584, pp_difficulty: 108.92297471705167 };
            DT => { pp: 224.52717042937203, pp_difficulty: 224.52717042937203 };
        }
    };
}

#[test]
fn convert_mania() {
    test_cases! {
        Mania: OSU {
            NM => { pp: 101.39189449271568, pp_difficulty: 101.39189449271568 };
            EZ => { pp: 50.69594724635784, pp_difficulty: 101.39189449271568 };
            DT => { pp: 198.46891237015896, pp_difficulty: 198.46891237015896 };
        }
    };
}

fn run<A>(actual: &A, expected: &A, mods: u32)
where
    A: AssertEq,
    for<'a> &'a A: UnwindSafe,
{
    if panic::catch_unwind(|| actual.assert_eq(expected)).is_err() {
        panic!("Mods: {mods}");
    }
}

impl AssertEq for TaikoPerformanceAttributes {
    fn assert_eq(&self, expected: &Self) {
        let Self {
            difficulty: _,
            pp,
            pp_acc,
            pp_difficulty,
            estimated_unstable_rate,
        } = self;

        assert_eq_float(*pp, expected.pp);
        assert_eq_float(*pp_acc, expected.pp_acc);
        assert_eq_float(*pp_difficulty, expected.pp_difficulty);
        assert_eq_option(*estimated_unstable_rate, expected.estimated_unstable_rate);
    }
}

impl AssertEq for CatchPerformanceAttributes {
    fn assert_eq(&self, expected: &Self) {
        let Self { difficulty: _, pp } = self;

        assert_eq_float(*pp, expected.pp);
    }
}

impl AssertEq for ManiaPerformanceAttributes {
    fn assert_eq(&self, expected: &Self) {
        let Self {
            difficulty: _,
            pp,
            pp_difficulty,
        } = self;

        assert_eq_float(*pp_difficulty, expected.pp_difficulty);
        assert_eq_float(*pp, expected.pp);
    }
}

/// Bit-exact performance-attribute parity across 18 diverse osu!standard maps
/// (lazer, full-combo SS, 0 misses, 100% acc) x 7 mod combos, against C# refs.
/// Regenerate refs: `python scripts/gen_ext_refs.py scripts/manifest_osu.txt tests/data/ext_refs_osu.rs`.
///
/// Windows-only: C# `Math.Pow` and Rust `f64::powf` both delegate to the
/// platform libm (CRT on Windows, glibc on Linux) and differ by up to 1 ULP
/// per call, which compounds through the powf-based strain decay into 1-4 ULP
/// diffs against refs baked on a different platform. See AGENTS.md.
#[test]
#[cfg(windows)]
fn ext_osu() {
    for ext in EXT_REFS {
        let map = Beatmap::from_path(ext.path).unwrap();
        let attrs = OsuPerformance::from(&map)
            .lazer(true)
            .mods(ext.mods)
            .calculate()
            .unwrap();
        for (fname, val) in ext.performance {
            let cv: Option<f64> = val.map(|s| s.parse().unwrap());
            let rv = perf_opt_val(&attrs, fname);
            match (rv, cv) {
                (None, None) => {}
                (Some(a), Some(b)) => assert_eq!(
                    a.to_bits(),
                    b.to_bits(),
                    "{}/{}: rs={a} cs={b}",
                    ext.path,
                    fname
                ),
                _ => panic!("{}/{}: rs={rv:?} cs={cv:?}", ext.path, fname),
            }
        }
    }
}

/// Bit-exact performance-attribute parity for non-full-combo lazer plays
/// (o/m/miss > 0, combo < max combo, accuracy < 100%) across the same 18 maps x
/// 7 mod combos as `ext_osu`. Each case pins the exact hit-result counts; both
/// sides derive the accuracy from them, so the miss/combo/acc-dependent paths
/// (`effective_miss_count`, `combo_based_estimated_miss_count`, the aim/speed
/// miss penalties, `speed_deviation`, the accuracy pp-component and the
/// flashlight combo scaling) all run and are compared bit-exactly.
/// Regenerate refs: `python scripts/gen_ext_acc_refs.py scripts/manifest_osu.txt tests/data/ext_acc_refs_osu.rs`.
///
/// Windows-only: C# `Math.Pow` and Rust `f64::powf` both delegate to the
/// platform libm (CRT on Windows, glibc on Linux) and differ by up to 1 ULP
/// per call, which compounds through the powf-based strain decay into 1-4 ULP
/// diffs against refs baked on a different platform. See AGENTS.md.
#[test]
#[cfg(windows)]
fn ext_acc_osu() {
    for ext in EXT_ACC_REFS {
        let map = Beatmap::from_path(ext.path).unwrap();
        let attrs = OsuPerformance::from(&map)
            .lazer(true)
            .mods(ext.mods)
            .n300(ext.n300)
            .n100(ext.n100)
            .n50(ext.n50)
            .misses(ext.misses)
            .large_tick_hits(ext.large_tick_hits)
            .slider_end_hits(ext.slider_end_hits)
            .combo(ext.combo)
            .calculate()
            .unwrap();
        for (fname, val) in ext.performance {
            let cv: Option<f64> = val.map(|s| s.parse().unwrap());
            let rv = perf_opt_val(&attrs, fname);
            match (rv, cv) {
                (None, None) => {}
                (Some(a), Some(b)) => assert_eq!(
                    a.to_bits(),
                    b.to_bits(),
                    "{}/{}: rs={a} cs={b}",
                    ext.path,
                    fname
                ),
                _ => panic!("{}/{}: rs={rv:?} cs={cv:?}", ext.path, fname),
            }
        }
    }
}

/// Bit-exact performance-attribute parity for non-full-combo lazer mania plays
/// (great/good/ok/meh/miss > 0, accuracy < 100%) across the same 32 maps x 7 mod
/// combos as `ext_mania`. Each case pins the exact hit-result counts; both sides
/// derive the accuracy from them, so the acc-dependent pp path runs and is
/// compared bit-exactly.
/// Regenerate refs: `python scripts/gen_ext_acc_refs.py mania scripts/manifest_mania.txt tests/data/ext_acc_refs_mania.rs`.
#[test]
fn ext_acc_mania() {
    for ext in MANIA_EXT_ACC_REFS {
        let map = Beatmap::from_path(ext.path).unwrap();
        let attrs = ManiaPerformance::from(&map)
            .lazer(true)
            .mods(ext.mods)
            .n320(ext.n320)
            .n300(ext.n300)
            .n200(ext.n200)
            .n100(ext.n100)
            .n50(ext.n50)
            .misses(ext.misses)
            .calculate()
            .unwrap();
        for (fname, val) in ext.performance {
            let cv: Option<f64> = val.map(|s| s.parse().unwrap());
            let rv = match *fname {
                "pp" => Some(attrs.pp),
                "difficulty" => Some(attrs.pp_difficulty),
                _ => panic!("unknown performance field {fname}"),
            };
            match (rv, cv) {
                (None, None) => {}
                (Some(a), Some(b)) => assert_eq!(
                    a.to_bits(),
                    b.to_bits(),
                    "{}{}: rs={a} cs={b}",
                    ext.path,
                    fname
                ),
                _ => panic!("{}{}: rs={rv:?} cs={cv:?}", ext.path, fname),
            }
        }
    }
}

/// Bit-exact performance-attribute parity for non-full-combo catch plays
/// (fruits/droplets/tiny droplets + misses > 0, combo < max combo, accuracy <
/// 100%) across the same 31 maps x 7 mod combos as `ext_catch`. Each case pins
/// the exact hit-result counts; both sides derive the accuracy from them.
/// Regenerate refs: `python scripts/gen_ext_acc_refs.py catch scripts/manifest_catch.txt tests/data/ext_acc_refs_catch.rs`.
#[test]
fn ext_acc_catch() {
    for ext in CATCH_EXT_ACC_REFS {
        let map = Beatmap::from_path(ext.path).unwrap();
        let attrs = CatchPerformance::from(&map)
            .mods(ext.mods)
            .fruits(ext.fruits)
            .droplets(ext.droplets)
            .tiny_droplets(ext.tiny_droplets)
            .tiny_droplet_misses(ext.tiny_droplet_misses)
            .misses(ext.misses)
            .combo(ext.combo)
            .calculate()
            .unwrap();
        for (fname, val) in ext.performance {
            let cv: Option<f64> = val.map(|s| s.parse().unwrap());
            let rv = match *fname {
                "pp" => Some(attrs.pp),
                _ => panic!("unknown performance field {fname}"),
            };
            match (rv, cv) {
                (None, None) => {}
                (Some(a), Some(b)) => assert_eq!(
                    a.to_bits(),
                    b.to_bits(),
                    "{}{}: rs={a} cs={b}",
                    ext.path,
                    fname
                ),
                _ => panic!("{}{}: rs={rv:?} cs={cv:?}", ext.path, fname),
            }
        }
    }
}

/// Bit-exact performance-attribute parity for non-full-combo taiko plays
/// (great/ok/miss > 0, combo < max combo, accuracy < 100%) across the same 31
/// maps x 7 mod combos as `ext_taiko`. Each case pins the exact hit-result
/// counts; both sides derive the accuracy from them.
/// Regenerate refs: `python scripts/gen_ext_acc_refs.py taiko scripts/manifest_taiko.txt tests/data/ext_acc_refs_taiko.rs`.
///
/// Windows-only for the same libm `powf` reason as `ext_acc_osu`. See AGENTS.md.
#[test]
#[cfg(windows)]
fn ext_acc_taiko() {
    for ext in TAIKO_EXT_ACC_REFS {
        let map = Beatmap::from_path(ext.path).unwrap();
        let attrs = TaikoPerformance::from(&map)
            .mods(ext.mods)
            .n300(ext.n300)
            .n100(ext.n100)
            .misses(ext.misses)
            .combo(ext.combo)
            .calculate()
            .unwrap();
        for (fname, val) in ext.performance {
            let cv: Option<f64> = val.map(|s| s.parse().unwrap());
            let rv: Option<f64> = match *fname {
                "pp" => Some(attrs.pp),
                "difficulty" => Some(attrs.pp_difficulty),
                "accuracy" => Some(attrs.pp_acc),
                "estimated_unstable_rate" => attrs.estimated_unstable_rate,
                _ => panic!("unknown performance field {fname}"),
            };
            match (rv, cv) {
                (None, None) => {}
                (Some(a), Some(b)) => assert_eq!(
                    a.to_bits(),
                    b.to_bits(),
                    "{}{}: rs={a} cs={b}",
                    ext.path,
                    fname
                ),
                _ => panic!("{}{}: rs={rv:?} cs={cv:?}", ext.path, fname),
            }
        }
    }
}

/// Bit-exact performance-attribute parity for mania (lazer, full-combo SS, 0
/// misses, 100% acc) across 14 diverse mania maps x 7 mod combos, against C# refs.
/// Regenerate refs: `python scripts/gen_ext_refs.py mania scripts/manifest_mania.txt tests/data/ext_refs_mania.rs`.
#[test]
fn ext_mania() {
    for ext in MANIA_EXT_REFS {
        let map = Beatmap::from_path(ext.path).unwrap();
        let attrs = ManiaPerformance::from(&map)
            .lazer(true)
            .mods(ext.mods)
            .calculate()
            .unwrap();
        for (fname, val) in ext.performance {
            let cv: Option<f64> = val.map(|s| s.parse().unwrap());
            let rv = match *fname {
                "pp" => Some(attrs.pp),
                "difficulty" => Some(attrs.pp_difficulty),
                _ => panic!("unknown performance field {fname}"),
            };
            match (rv, cv) {
                (None, None) => {}
                (Some(a), Some(b)) => assert_eq!(
                    a.to_bits(),
                    b.to_bits(),
                    "{}/{}: rs={a} cs={b}",
                    ext.path,
                    fname
                ),
                _ => panic!("{}/{}: rs={rv:?} cs={cv:?}", ext.path, fname),
            }
        }
    }
}

/// Bit-exact performance-attribute parity (full-combo SS, 0 misses, 100% acc)
/// across 13 diverse catch maps x 7 mod combos, against C# refs.
/// Regenerate refs: `python scripts/gen_ext_refs.py catch scripts/manifest_catch.txt tests/data/ext_refs_catch.rs`.
#[test]
fn ext_catch() {
    for ext in CATCH_EXT_REFS {
        let map = Beatmap::from_path(ext.path).unwrap();
        let attrs = CatchPerformance::from(&map)
            .mods(ext.mods)
            .calculate()
            .unwrap();
        for (fname, val) in ext.performance {
            let cv: Option<f64> = val.map(|s| s.parse().unwrap());
            let rv = match *fname {
                "pp" => Some(attrs.pp),
                _ => panic!("unknown performance field {fname}"),
            };
            match (rv, cv) {
                (None, None) => {}
                (Some(a), Some(b)) => assert_eq!(
                    a.to_bits(),
                    b.to_bits(),
                    "{}/{}: rs={a} cs={b}",
                    ext.path,
                    fname
                ),
                _ => panic!("{}/{}: rs={rv:?} cs={cv:?}", ext.path, fname),
            }
        }
    }
}

/// Bit-exact performance parity (pp, accuracy, difficulty, estimated unstable
/// rate) across 2 maps (1 native taiko, 1 osu!standard convert) x 7 mod
/// combos, against C# refs.
#[test]
fn ext_taiko() {
    for ext in TAIKO_EXT_REFS {
        let map = Beatmap::from_path(ext.path).unwrap();
        let attrs = TaikoPerformance::from(&map)
            .mods(ext.mods)
            .calculate()
            .unwrap();
        for (fname, val) in ext.performance {
            let cv: Option<f64> = val.map(|s| s.parse().unwrap());
            let rv: Option<f64> = match *fname {
                "pp" => Some(attrs.pp),
                "difficulty" => Some(attrs.pp_difficulty),
                "accuracy" => Some(attrs.pp_acc),
                "estimated_unstable_rate" => attrs.estimated_unstable_rate,
                _ => panic!("unknown performance field {fname}"),
            };
            match (rv, cv) {
                (None, None) => {}
                (Some(a), Some(b)) => assert_eq!(
                    a.to_bits(),
                    b.to_bits(),
                    "{}/{}: rs={a} cs={b}",
                    ext.path,
                    fname
                ),
                _ => panic!("{}/{}: rs={rv:?} cs={cv:?}", ext.path, fname),
            }
        }
    }
}

/// Map a C# JSON performance key to the Rust `OsuPerformanceAttributes` value,
/// wrapped in `Option` so `None` refs (e.g. `score_based_estimated_miss_count`)
/// can be compared uniformly.
fn perf_opt_val(attrs: &OsuPerformanceAttributes, fname: &str) -> Option<f64> {
    match fname {
        "pp" => Some(attrs.pp),
        "accuracy" => Some(attrs.pp_acc),
        "aim" => Some(attrs.pp_aim),
        "flashlight" => Some(attrs.pp_flashlight),
        "speed" => Some(attrs.pp_speed),
        "reading" => Some(attrs.pp_reading),
        "effective_miss_count" => Some(attrs.effective_miss_count),
        "speed_deviation" => attrs.speed_deviation,
        "combo_based_estimated_miss_count" => Some(attrs.combo_based_estimated_miss_count),
        "score_based_estimated_miss_count" => attrs.score_based_estimated_miss_count,
        "aim_estimated_slider_breaks" => Some(attrs.aim_estimated_slider_breaks),
        "speed_estimated_slider_breaks" => Some(attrs.speed_estimated_slider_breaks),
        _ => panic!("unknown performance field {fname}"),
    }
}
