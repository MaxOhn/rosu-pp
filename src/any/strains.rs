//! Strain timelines for visualizing the difficulty of a beatmap over time.
//!
//! Each skill of a ruleset contributes a timeline of [`StrainSegment`]s:
//! time-ordered, non-overlapping segments covering the map in ms.
//! Segments are suitable to plot as a difficulty-over-time graph, e.g. as a
//! bar per segment with height `strain`.
//!
//! The per-mode result types ([`Strains`] or the individual
//! `OsuStrains`/`TaikoStrains`/`CatchStrains`/`ManiaStrains`) contain one
//! segment list per skill.
//!
//! Unlike the star rating's strain *peaks* (which evict old sections), the
//! segments cover the whole beatmap.

use crate::{catch::CatchStrains, mania::ManiaStrains, osu::OsuStrains, taiko::TaikoStrains};

/// A single section of a skill's strain timeline.
///
/// Segments of the same skill are ordered by time and do not overlap.
/// The covered time interval is `[start, end)` in ms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrainSegment {
    /// Start time of the segment in ms.
    pub start: f64,
    /// End time of the segment in ms.
    pub end: f64,
    /// Strain value of the segment.
    pub strain: f64,
}

/// The result of calculating the strains on a map.
///
/// Suitable to plot the difficulty of a map over time.
#[derive(Clone, Debug, PartialEq)]
pub enum Strains {
    Osu(OsuStrains),
    Taiko(TaikoStrains),
    Catch(CatchStrains),
    Mania(ManiaStrains),
}

macro_rules! from_mode_strains {
    ( $mode:ident: $strains:ident ) => {
        impl From<$strains> for Strains {
            fn from(strains: $strains) -> Self {
                Self::$mode(strains)
            }
        }
    };
}

from_mode_strains!(Osu: OsuStrains);
from_mode_strains!(Taiko: TaikoStrains);
from_mode_strains!(Catch: CatchStrains);
from_mode_strains!(Mania: ManiaStrains);
