use crate::{
    Beatmap, Difficulty,
    any::{difficulty::skills::strain_skill::StrainSkill, strains::StrainSegment},
    model::mode::ConvertError,
    taiko::{convert::prepare_map, difficulty::DifficultyValues},
};

use super::difficulty::TaikoSkills;

/// The result of calculating the strains on a osu!taiko map.
///
/// Suitable to plot the difficulty of a map over time.
#[derive(Clone, Debug, PartialEq)]
pub struct TaikoStrains {
    /// Strain segments of the color skill.
    pub color: Vec<StrainSegment>,
    /// Strain segments of the reading skill.
    pub reading: Vec<StrainSegment>,
    /// Strain segments of the rhythm skill.
    pub rhythm: Vec<StrainSegment>,
    /// Strain segments of the stamina skill.
    pub stamina: Vec<StrainSegment>,
    /// Strain segments of the single color stamina skill.
    pub single_color_stamina: Vec<StrainSegment>,
}

pub fn strains(difficulty: &Difficulty, map: &Beatmap) -> Result<TaikoStrains, ConvertError> {
    let map = prepare_map(difficulty, map)?;

    let great_hit_window = map
        .attributes()
        .difficulty(difficulty)
        .build()
        .hit_windows()
        .od_great
        .unwrap_or(0.0);

    let values = DifficultyValues::calculate(difficulty, &map, great_hit_window);

    let TaikoSkills {
        rhythm,
        reading,
        color,
        stamina,
        single_color_stamina,
    } = values.skills;

    Ok(TaikoStrains {
        color: color.into_strain_segments(),
        reading: reading.into_strain_segments(),
        rhythm: rhythm.into_strain_segments(),
        stamina: stamina.into_strain_segments(),
        single_color_stamina: single_color_stamina.into_strain_segments(),
    })
}
