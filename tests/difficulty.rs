#![expect(
    clippy::excessive_precision,
    reason = "values are copy-pasted from osu-tools"
)]

use std::panic::{self, UnwindSafe};

use rosu_pp::{
    Beatmap, Difficulty,
    catch::{Catch, CatchDifficultyAttributes},
    mania::{Mania, ManiaDifficultyAttributes},
    osu::{Osu, OsuDifficultyAttributes},
    taiko::{Taiko, TaikoDifficultyAttributes},
};

use self::common::*;

mod common;

include!("data/ext_refs_osu.rs");
include!("data/ext_refs_mania.rs");
include!("data/ext_refs_catch.rs");
include!("data/ext_refs_taiko.rs");

macro_rules! test_cases {
    ( $mode:ident: $path:ident {
        $( $( $mods:ident )+ => {
            $( $key:ident: $value:literal $( , )? )*
        } $( ; )? )*
    } ) => {
        let map = Beatmap::from_path(common::$path).unwrap();

        $(
            let mods = 0 $( + $mods )*;
            let expected = test_cases!(@$mode { $( $key: $value, )* });

            let actual = Difficulty::new()
                .mods(mods)
                .calculate_for_mode::<$mode>(&map)
                .unwrap();

            run(&actual, &expected, mods);
        )*
    };
    ( @OsuBasic {
        mods: $mods:expr,
        ar: $ar:literal,
        great_hit_window: $great_hit_window:literal,
        ok_hit_window: $ok_hit_window:literal,
        meh_hit_window: $meh_hit_window:literal,
        hp: $hp:literal,
        n_circles: $n_circles:literal,
        n_sliders: $n_sliders:literal,
        n_large_ticks: $n_large_ticks:literal,
        n_spinners: $n_spinners:literal,
    }) => {
        let map = Beatmap::from_path(common::OSU).unwrap();
        let actual = Difficulty::new().mods($mods).calculate_for_mode::<Osu>(&map).unwrap();
        assert_eq_float(actual.ar as f32, $ar as f32);
        assert_eq_float(actual.great_hit_window, $great_hit_window);
        assert_eq_float(actual.ok_hit_window, $ok_hit_window);
        assert_eq_float(actual.meh_hit_window, $meh_hit_window);
        assert_eq_float(actual.hp, $hp);
        assert_eq!(actual.n_circles, $n_circles);
        assert_eq!(actual.n_sliders, $n_sliders);
        assert_eq!(actual.n_large_ticks, $n_large_ticks);
        assert_eq!(actual.n_spinners, $n_spinners);
    };
    ( @Taiko {
        stamina: $stamina:literal,
        rhythm: $rhythm:literal,
        color: $color:literal,
        reading: $reading:literal,
        great_hit_window: $great_hit_window:literal,
        ok_hit_window: $ok_hit_window:literal,
        mono_stamina_factor: $mono_stamina_factor:literal,
        mechanical_difficulty: $mechanical_difficulty:literal,
        consistency_factor: $consistency_factor:literal,
        stars: $stars:literal,
        max_combo: $max_combo:literal,
        is_convert: $is_convert:literal,
    }) => {
        TaikoDifficultyAttributes {
            stamina: $stamina,
            rhythm: $rhythm,
            color: $color,
            reading: $reading,
            great_hit_window: $great_hit_window,
            ok_hit_window: $ok_hit_window,
            mono_stamina_factor: $mono_stamina_factor,
            mechanical_difficulty: $mechanical_difficulty,
            consistency_factor: $consistency_factor,
            stars: $stars,
            max_combo: $max_combo,
            is_convert: $is_convert,
        }
    };
    ( @Catch {
        stars: $stars:literal,
        preempt: $preempt:literal,
        n_fruits: $n_fruits:literal,
        n_droplets: $n_droplets:literal,
        n_tiny_droplets: $n_tiny_droplets:literal,
        is_convert: $is_convert:literal,
    }) => {
        CatchDifficultyAttributes {
            stars: $stars,
            preempt: $preempt,
            n_fruits: $n_fruits,
            n_droplets: $n_droplets,
            n_tiny_droplets: $n_tiny_droplets,
            is_convert: $is_convert,
        }
    };
    ( @Mania {
        stars: $stars:literal,
        n_objects: $n_objects:literal,
        n_hold_notes: $n_hold_notes:literal,
        max_combo: $max_combo:literal,
        is_convert: $is_convert:literal,
    }) => {
        ManiaDifficultyAttributes {
            stars: $stars,
            n_objects: $n_objects,
            n_hold_notes: $n_hold_notes,
            max_combo: $max_combo,
            is_convert: $is_convert,
        }
    }
}

#[test]
fn basic_osu() {
    // Only the fields NOT covered by ext_osu (hit windows, object counts, ar, hp).
    // The difficulty/PP values (aim/speed/reading/flashlight/stars) are gated by ext_osu.
    // ar/hp/hit-windows ARE mod-dependent, so all 7 mods are tested.
    test_cases! { @OsuBasic {
        mods: 0, // NM
        ar: 9.300000190734863, great_hit_window: 26.5, ok_hit_window: 68.5, meh_hit_window: 110.5, hp: 5.0,
        n_circles: 307, n_sliders: 293, n_large_ticks: 15, n_spinners: 1,
    } }
    test_cases! { @OsuBasic {
        mods: 8, // HD
        ar: 9.300000190734863, great_hit_window: 26.5, ok_hit_window: 68.5, meh_hit_window: 110.5, hp: 5.0,
        n_circles: 307, n_sliders: 293, n_large_ticks: 15, n_spinners: 1,
    } }
    test_cases! { @OsuBasic {
        mods: 16, // HR
        ar: 10.0, great_hit_window: 19.5, ok_hit_window: 59.5, meh_hit_window: 99.5, hp: 7.0,
        n_circles: 307, n_sliders: 293, n_large_ticks: 15, n_spinners: 1,
    } }
    test_cases! { @OsuBasic {
        mods: 64, // DT
        ar: 10.533333460489908, great_hit_window: 17.666666666666668, ok_hit_window: 45.666666666666664, meh_hit_window: 73.66666666666667, hp: 5.0,
        n_circles: 307, n_sliders: 293, n_large_ticks: 15, n_spinners: 1,
    } }
    test_cases! { @OsuBasic {
        mods: 1024, // FL
        ar: 9.300000190734863, great_hit_window: 26.5, ok_hit_window: 68.5, meh_hit_window: 110.5, hp: 5.0,
        n_circles: 307, n_sliders: 293, n_large_ticks: 15, n_spinners: 1,
    } }
    test_cases! { @OsuBasic {
        mods: 10, // HD EZ
        ar: 4.650000095367432, great_hit_window: 52.5, ok_hit_window: 103.5, meh_hit_window: 154.5, hp: 2.5,
        n_circles: 307, n_sliders: 293, n_large_ticks: 15, n_spinners: 1,
    } }
    test_cases! { @OsuBasic {
        mods: 1032, // HD FL
        ar: 9.300000190734863, great_hit_window: 26.5, ok_hit_window: 68.5, meh_hit_window: 110.5, hp: 5.0,
        n_circles: 307, n_sliders: 293, n_large_ticks: 15, n_spinners: 1,
    } }
}

#[test]
fn basic_taiko() {
    #[cfg(target_os = "windows")]
    test_cases! {
        Taiko: TAIKO {
            NM => {
                stamina: 2.0922161217174127,
                rhythm: 0.15668593055086977,
                color: 0.6655024155624444,
                reading: 1.70963310068196E-05,
                great_hit_window: 34.5,
                ok_hit_window: 79.5,
                mono_stamina_factor: 2.585220903145618E-07,
                mechanical_difficulty: 2.757718537279857,
                consistency_factor: 0.6314855249538754,
                stars: 2.9144215641617333,
                max_combo: 289,
                is_convert: false,
            };
            HR => {
                stamina: 1.7849266630109486,
                rhythm: 0.134624894028623,
                color: 0.5677582700493313,
                reading: 0.5084212133728931,
                great_hit_window: 28.5,
                ok_hit_window: 67.5,
                mono_stamina_factor: 2.585220903145618E-07,
                mechanical_difficulty: 2.3526849330602797,
                consistency_factor: 0.6322607099238484,
                stars: 2.9957310404617963,
                max_combo: 289,
                is_convert: false,
            };
            DT => {
                stamina: 2.568005759306185,
                rhythm: 0.570672991636439,
                color: 0.7218921897845048,
                reading: 0.19075845923759416,
                great_hit_window: 23.0,
                ok_hit_window: 53.0,
                mono_stamina_factor: 2.465693827167051E-07,
                mechanical_difficulty: 3.2898979490906894,
                consistency_factor: 0.6202990548778025,
                stars: 4.051329399964723,
                max_combo: 289,
                is_convert: false,
            };
        }
    };
}

#[test]
fn convert_taiko() {
    test_cases! {
        Taiko: OSU {
            NM => {
                stamina: 2.2228533914222286,
                rhythm: 0.6028550725402863,
                color: 0.8456679526084883,
                reading: 1.0811962040551348,
                great_hit_window: 22.5,
                ok_hit_window: 56.5,
                mono_stamina_factor: 0.0014311041774359668,
                mechanical_difficulty: 3.068521344030717,
                consistency_factor: 0.6875624057993176,
                stars: 4.752572620626138,
                max_combo: 908,
                is_convert: true,
            };
            HR => {
                stamina: 2.3106156684479586,
                rhythm: 0.640061492397074,
                color: 0.8790564547089896,
                reading: 1.4462258521404312,
                great_hit_window: 19.5,
                ok_hit_window: 49.5,
                mono_stamina_factor: 0.0014311041774359668,
                mechanical_difficulty: 3.1896721231569485,
                consistency_factor: 0.679047690894666,
                stars: 5.275959467694453,
                max_combo: 908,
                is_convert: true,
            };
            DT => {
                stamina: 3.252902032191341,
                rhythm: 0.9584853559461861,
                color: 1.0979910141819806,
                reading: 1.8067255325802154,
                great_hit_window: 15.0,
                ok_hit_window: 37.666666666666664,
                mono_stamina_factor: 0.0014418086037955797,
                mechanical_difficulty: 4.350893046373321,
                consistency_factor: 0.6748291725050156,
                stars: 7.116103934899722,
                max_combo: 908,
                is_convert: true,
            };
        }
    };
}

#[test]
fn basic_catch() {
    test_cases! {
        Catch: CATCH {
            NM => {
                stars: 3.2340182503279706,
                preempt: 750.0,
                n_fruits: 728,
                n_droplets: 2,
                n_tiny_droplets: 263,
                is_convert: false,
            };
            HR => {
                stars: 4.308291009137178,
                preempt: 450.0,
                n_fruits: 728,
                n_droplets: 2,
                n_tiny_droplets: 263,
                is_convert: false,
            };
            EZ => {
                stars: 4.059198145823293,
                preempt: 1320.0,
                n_fruits: 728,
                n_droplets: 2,
                n_tiny_droplets: 263,
                is_convert: false,
            };
            DT => {
                stars: 4.6192881825873275,
                preempt: 500.0,
                n_fruits: 728,
                n_droplets: 2,
                n_tiny_droplets: 263,
                is_convert: false,
            };
        }
    };
}

#[test]
fn convert_catch() {
    test_cases! {
        Catch: OSU {
            NM => {
                stars: 4.526991300645072,
                preempt: 554.9999713897705,
                n_fruits: 908,
                n_droplets: 0,
                n_tiny_droplets: 159,
                is_convert: true,
            };
            HR => {
                stars: 5.0738627744810545,
                preempt: 450.0,
                n_fruits: 908,
                n_droplets: 0,
                n_tiny_droplets: 159,
                is_convert: true,
            };
            EZ => {
                stars: 3.590187752268528,
                preempt: 1241.9999885559082,
                n_fruits: 908,
                n_droplets: 0,
                n_tiny_droplets: 159,
                is_convert: true,
            };
            DT => {
                stars: 6.151552522578919,
                preempt: 369.9999809265137,
                n_fruits: 908,
                n_droplets: 0,
                n_tiny_droplets: 159,
                is_convert: true,
            };
        }
    };
}

#[test]
fn basic_mania() {
    test_cases! {
        Mania: MANIA {
            NM => {
                stars: 3.358304846842773,
                n_objects: 594,
                n_hold_notes: 121,
                max_combo: 956,
                is_convert: false,
            };
            DT => {
                stars: 4.6072892053157295,
                n_objects: 594,
                n_hold_notes: 121,
                max_combo: 956,
                is_convert: false,
            };
        }
    };
}

#[test]
fn convert_mania() {
    test_cases! {
        Mania: OSU {
            NM => {
                stars: 3.2033142085672255,
                n_objects: 1046,
                n_hold_notes: 266,
                max_combo: 1381,
                is_convert: true,
            };
            DT => {
                stars: 4.2934063021960185,
                n_objects: 1046,
                n_hold_notes: 266,
                max_combo: 1381,
                is_convert: true,
            };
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

impl AssertEq for TaikoDifficultyAttributes {
    fn assert_eq(&self, expected: &Self) {
        let Self {
            stamina,
            rhythm,
            color,
            reading,
            great_hit_window,
            ok_hit_window,
            mono_stamina_factor,
            mechanical_difficulty,
            consistency_factor,
            stars,
            max_combo,
            is_convert,
        } = self;

        assert_eq_float(*stamina, expected.stamina);
        assert_eq_float(*rhythm, expected.rhythm);
        assert_eq_float(*color, expected.color);
        assert_eq_float(*reading, expected.reading);
        assert_eq_float(*great_hit_window, expected.great_hit_window);
        assert_eq_float(*ok_hit_window, expected.ok_hit_window);
        assert_eq_float(*mono_stamina_factor, expected.mono_stamina_factor);
        assert_eq_float(*mechanical_difficulty, expected.mechanical_difficulty);
        assert_eq_float(*consistency_factor, expected.consistency_factor);
        assert_eq_float(*stars, expected.stars);
        assert_eq!(*max_combo, expected.max_combo);
        assert_eq!(*is_convert, expected.is_convert);
    }
}

impl AssertEq for CatchDifficultyAttributes {
    fn assert_eq(&self, expected: &Self) {
        let Self {
            stars,
            preempt,
            n_fruits,
            n_droplets,
            n_tiny_droplets,
            is_convert,
        } = self;

        assert_eq_float(*stars, expected.stars);
        assert_eq_float(*preempt, expected.preempt);
        assert_eq!(*n_fruits, expected.n_fruits);
        assert_eq!(*n_droplets, expected.n_droplets);
        assert_eq!(*n_tiny_droplets, expected.n_tiny_droplets);
        assert_eq!(*is_convert, expected.is_convert);
    }
}

impl AssertEq for ManiaDifficultyAttributes {
    fn assert_eq(&self, expected: &Self) {
        let Self {
            stars,
            n_objects,
            n_hold_notes,
            max_combo,
            is_convert,
        } = self;

        assert_eq_float(*stars, expected.stars);
        assert_eq!(*n_objects, expected.n_objects);
        assert_eq!(*n_hold_notes, expected.n_hold_notes);
        assert_eq!(*max_combo, expected.max_combo);
        assert_eq!(*is_convert, expected.is_convert);
    }
}

/// Bit-exact difficulty-attribute parity across 18 diverse osu!standard maps
/// (low OD<5, rate-change, spinner-heavy) x 7 mod combos, against C# refs.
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
        let attrs = Difficulty::new()
            .mods(ext.mods)
            .calculate_for_mode::<Osu>(&map)
            .unwrap();
        for &(fname, fstr) in ext.difficulty {
            let rv = attr_val(&attrs, fname);
            let cv: f64 = fstr.parse().unwrap();
            assert_eq!(
                rv.to_bits(),
                cv.to_bits(),
                "{}/{}: rs={rv} cs={fstr}",
                ext.path,
                fname
            );
        }
    }
}

/// Bit-exact difficulty-attribute parity (star rating + max combo) across 14
/// diverse mania maps (2K-18K columns, hold-heavy, rate-change) x 7 mod combos,
/// against C# refs.
/// Regenerate refs: `python scripts/gen_ext_refs.py mania scripts/manifest_mania.txt tests/data/ext_refs_mania.rs`.
#[test]
fn ext_mania() {
    for ext in MANIA_EXT_REFS {
        let map = Beatmap::from_path(ext.path).unwrap();
        let attrs = Difficulty::new()
            .mods(ext.mods)
            .calculate_for_mode::<Mania>(&map)
            .unwrap();
        for &(fname, fstr) in ext.difficulty {
            let rv = match fname {
                "star_rating" => attrs.stars,
                "max_combo" => attrs.max_combo as f64,
                _ => panic!("unknown difficulty field {fname}"),
            };
            let cv: f64 = fstr.parse().unwrap();
            assert_eq!(
                rv.to_bits(),
                cv.to_bits(),
                "{}/{}: rs={rv} cs={fstr}",
                ext.path,
                fname
            );
        }
    }
}

/// Bit-exact difficulty-attribute parity (star rating + max combo) across 13
/// diverse catch maps (CS 2.0-9.9, rate-change) x 7 mod combos, against C# refs.
/// Regenerate refs: `python scripts/gen_ext_refs.py catch scripts/manifest_catch.txt tests/data/ext_refs_catch.rs`.
#[test]
fn ext_catch() {
    for ext in CATCH_EXT_REFS {
        let map = Beatmap::from_path(ext.path).unwrap();
        let attrs = Difficulty::new()
            .mods(ext.mods)
            .calculate_for_mode::<Catch>(&map)
            .unwrap();
        for &(fname, fstr) in ext.difficulty {
            let rv = match fname {
                "star_rating" => attrs.stars,
                "max_combo" => attrs.max_combo() as f64,
                _ => panic!("unknown difficulty field {fname}"),
            };
            let cv: f64 = fstr.parse().unwrap();
            assert_eq!(
                rv.to_bits(),
                cv.to_bits(),
                "{}/{}: rs={rv} cs={fstr}",
                ext.path,
                fname
            );
        }
    }
}

/// Bit-exact difficulty-attribute parity (all skills + star rating + max combo)
/// across 2 maps (1 native taiko, 1 osu!standard convert) x 7 mod combos,
/// against C# refs. Regenerate refs:
/// `python scripts/gen_ext_refs.py taiko scripts/manifest_taiko.txt tests/data/ext_refs_taiko.rs`.
///
/// Windows-only for the same libm `powf` reason as `ext_osu`. See AGENTS.md.
#[test]
#[cfg(windows)]
fn ext_taiko() {
    for ext in TAIKO_EXT_REFS {
        let map = Beatmap::from_path(ext.path).unwrap();
        let attrs = Difficulty::new()
            .mods(ext.mods)
            .calculate_for_mode::<Taiko>(&map)
            .unwrap();
        for &(fname, fstr) in ext.difficulty {
            let rv = match fname {
                "star_rating" => attrs.stars,
                "max_combo" => attrs.max_combo as f64,
                "rhythm_difficulty" => attrs.rhythm,
                "reading_difficulty" => attrs.reading,
                "colour_difficulty" => attrs.color,
                "stamina_difficulty" => attrs.stamina,
                "mechanical_difficulty" => attrs.mechanical_difficulty,
                "mono_stamina_factor" => attrs.mono_stamina_factor,
                "consistency_factor" => attrs.consistency_factor,
                _ => panic!("unknown difficulty field {fname}"),
            };
            let cv: f64 = fstr.parse().unwrap();
            assert_eq!(
                rv.to_bits(),
                cv.to_bits(),
                "{}/{}: rs={rv} cs={fstr}",
                ext.path,
                fname
            );
        }
    }
}

fn attr_val(attrs: &OsuDifficultyAttributes, fname: &str) -> f64 {
    match fname {
        "star_rating" => attrs.stars,
        "max_combo" => attrs.max_combo as f64,
        "aim_difficulty" => attrs.aim,
        "aim_difficult_slider_count" => attrs.aim_difficult_slider_count,
        "speed_difficulty" => attrs.speed,
        "speed_note_count" => attrs.speed_note_count,
        "reading_difficulty" => attrs.reading,
        "slider_factor" => attrs.slider_factor,
        "aim_top_weighted_slider_factor" => attrs.aim_top_weighted_slider_factor,
        "speed_top_weighted_slider_factor" => attrs.speed_top_weighted_slider_factor,
        "aim_difficult_strain_count" => attrs.aim_difficult_strain_count,
        "speed_difficult_strain_count" => attrs.speed_difficult_strain_count,
        "flashlight_difficulty" => attrs.flashlight,
        "reading_difficult_note_count" => attrs.reading_difficult_note_count,
        "nested_score_per_object" => attrs.nested_score_per_object,
        "legacy_score_base_multiplier" => attrs.legacy_score_base_multiplier,
        "maximum_legacy_combo_score" => attrs.maximum_legacy_combo_score,
        _ => panic!("unknown difficulty field {fname}"),
    }
}
