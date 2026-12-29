use crate::{
    Beatmap,
    any::{Difficulty, difficulty::skills::strain_skill::StrainSkill, strains::StrainSegment},
    mania::{convert::prepare_map, difficulty::DifficultyValues},
    model::mode::ConvertError,
};

/// The result of calculating the strains on a osu!mania map.
///
/// Suitable to plot the difficulty of a map over time.
///
/// Every segment covers a time interval `[start, end)` in ms.
#[derive(Clone, Debug, PartialEq)]
pub struct ManiaStrains {
    /// Strain segments of the strain skill.
    pub strains: Vec<StrainSegment>,
}

pub fn strains(difficulty: &Difficulty, map: &Beatmap) -> Result<ManiaStrains, ConvertError> {
    let map = prepare_map(difficulty, map)?;
    let values = DifficultyValues::calculate(difficulty, &map);

    Ok(ManiaStrains {
        strains: values.strain.into_strain_segments(),
    })
}
