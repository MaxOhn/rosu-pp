use crate::{
    Beatmap, Difficulty,
    any::{
        difficulty::skills::{
            skill::Skill, strain_skill::StrainSkill,
            variable_length_strain_skill::VariableLengthStrainSkill,
        },
        strains::StrainSegment,
    },
    model::mode::ConvertError,
    osu::convert::prepare_map,
};

use super::difficulty::{DifficultyValues, skills::OsuSkills};

/// The result of calculating the strains on a osu! map.
///
/// Suitable to plot the difficulty of a map over time.
///
/// Every segment covers a time interval `[start, end)` in ms.
/// The speed and reading skills assign one segment per hit object;
/// the other skills use variable-length sections of up to 400 ms.
#[derive(Clone, Debug, PartialEq)]
pub struct OsuStrains {
    /// Strain segments of the aim skill.
    pub aim: Vec<StrainSegment>,
    /// Strain segments of the aim skill without sliders.
    pub aim_no_sliders: Vec<StrainSegment>,
    /// Strain segments of the speed skill.
    pub speed: Vec<StrainSegment>,
    /// Strain segments of the flashlight skill.
    ///
    /// All zero when the flashlight mod is disabled.
    pub flashlight: Vec<StrainSegment>,
    /// Strain segments of the reading skill.
    pub reading: Vec<StrainSegment>,
}

/// Build one segment per object difficulty.
///
/// The speed and reading skills assign one difficulty per difficulty object.
/// The first hit object does not receive one, so `difficulties[i]` aligns
/// with `times[i + 1]`.
///
/// Each segment covers the object's time window, from its start until
/// `STRAIN_SECTION_LENGTH` ms after its end, capped by the next object's
/// start.
fn object_segments(difficulties: &[f64], times: &[(f64, f64)]) -> Vec<StrainSegment> {
    difficulties
        .iter()
        .enumerate()
        .filter_map(|(i, &strain)| {
            let &(start, end) = times.get(i + 1)?;
            let next_start = times.get(i + 2).map_or(f64::INFINITY, |&(s, _)| s);

            Some(StrainSegment {
                start,
                end: f64::max(f64::min(end + STRAIN_SECTION_LENGTH, next_start), start),
                strain,
            })
        })
        .collect()
}

/// Length of a strain section in ms.
///
/// Matches `StrainSkill.SECTION_LENGTH` in osu!lazer.
const STRAIN_SECTION_LENGTH: f64 = 400.0;

pub fn strains(difficulty: &Difficulty, map: &Beatmap) -> Result<OsuStrains, ConvertError> {
    let map = prepare_map(difficulty, map)?;

    let DifficultyValues {
        osu_objects,
        skills:
            OsuSkills {
                aim,
                aim_no_sliders,
                speed,
                flashlight,
                reading,
            },
        attrs: _,
    } = DifficultyValues::calculate(difficulty, &map);

    let clock_rate = difficulty.get_clock_rate();

    // * Time windows of all hit objects, adjusted by the clock rate.
    let times: Vec<(f64, f64)> = osu_objects
        .iter()
        .map(|obj| (obj.start_time / clock_rate, obj.end_time() / clock_rate))
        .collect();

    Ok(OsuStrains {
        aim: aim.into_strain_segments(),
        aim_no_sliders: aim_no_sliders.into_strain_segments(),
        speed: object_segments(speed.get_object_difficulties(), &times),
        flashlight: flashlight.into_strain_segments(),
        reading: object_segments(reading.get_object_difficulties(), &times),
    })
}
