use crate::{
    Beatmap,
    any::{Difficulty, difficulty::skills::strain_skill::StrainSkill, strains::StrainSegment},
    catch::{convert::prepare_map, difficulty::DifficultyValues},
    model::mode::ConvertError,
};

/// The result of calculating the strains on a osu!catch map.
///
/// Suitable to plot the difficulty of a map over time.
///
/// Every segment covers a time interval `[start, end)` in ms.
#[derive(Clone, Debug, PartialEq)]
pub struct CatchStrains {
    /// Strain segments of the movement skill.
    pub movement: Vec<StrainSegment>,
}

pub fn strains(difficulty: &Difficulty, map: &Beatmap) -> Result<CatchStrains, ConvertError> {
    let map = prepare_map(difficulty, map)?;
    let DifficultyValues { movement, .. } = DifficultyValues::calculate(difficulty, &map);

    Ok(CatchStrains {
        movement: movement.into_strain_segments(),
    })
}
