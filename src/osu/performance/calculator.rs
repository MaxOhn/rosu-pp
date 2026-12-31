use std::{cmp, f64::consts::PI};

use crate::{
    GameMods,
    any::difficulty::skills::harmonic_skill::HarmonicSkill,
    osu::{
        OsuDifficultyAttributes, OsuPerformanceAttributes, OsuScoreState,
        difficulty::{
            skills::{aim::Aim, flashlight::Flashlight, reading::Reading, speed::Speed},
            sum_cognition_difficulty,
        },
        legacy_score_miss_calc::OsuLegacyScoreMissCalculator,
    },
    util::{difficulty as diff_utils, float_ext::FloatExt},
};

// * This is being adjusted to keep the final pp value scaled around what it used to be when changing things.
pub const PERFORMANCE_BASE_MULTIPLIER: f64 = 1.12;
pub const PERFORMANCE_NORM_EXPONENT: f64 = 1.1;

pub(super) struct OsuPerformanceCalculator<'mods> {
    attrs: OsuDifficultyAttributes,
    mods: &'mods GameMods,
    acc: f64,
    state: OsuScoreState,
    using_classic_slider_acc: bool,
}

impl<'a> OsuPerformanceCalculator<'a> {
    pub const fn new(
        attrs: OsuDifficultyAttributes,
        mods: &'a GameMods,
        acc: f64,
        state: OsuScoreState,
        using_classic_slider_acc: bool,
    ) -> Self {
        Self {
            attrs,
            mods,
            acc,
            state,
            using_classic_slider_acc,
        }
    }
}

impl OsuPerformanceCalculator<'_> {
    pub fn calculate(self) -> OsuPerformanceAttributes {
        let total_hits = self.state.hitresults.total_hits();

        if total_hits == 0 {
            return OsuPerformanceAttributes {
                difficulty: self.attrs,
                ..Default::default()
            };
        }

        let acc = self.acc;
        let state = &self.state;
        let attrs = &self.attrs;
        let mods = self.mods;
        let using_classic_slider_acc = self.using_classic_slider_acc;

        let combo_based_estimated_miss_count = self.calculate_combo_based_estimated_miss_count();
        let mut score_based_estimated_miss_count = None;

        let mut effective_miss_count =
            if using_classic_slider_acc && !self.mods.sv2() && state.legacy_total_score.is_some() {
                let legacy_score_miss_calc =
                    OsuLegacyScoreMissCalculator::new(state, acc, mods, attrs);

                *score_based_estimated_miss_count.insert(legacy_score_miss_calc.calculate())
            } else {
                // * Use combo-based miss count if this isn't a legacy score
                combo_based_estimated_miss_count
            };

        effective_miss_count = effective_miss_count.max(f64::from(state.hitresults.misses));
        effective_miss_count = effective_miss_count.min(f64::from(state.hitresults.total_hits()));
        effective_miss_count = effective_miss_count.max(0.0);

        let mut aim_estimated_slider_breaks = 0.0;
        let mut speed_estimated_slider_breaks = 0.0;

        if effective_miss_count > 0.0 {
            aim_estimated_slider_breaks = self.calculate_estimated_slider_breaks(
                self.attrs.aim_top_weighted_slider_factor,
                effective_miss_count,
            );
            speed_estimated_slider_breaks = self.calculate_estimated_slider_breaks(
                self.attrs.speed_top_weighted_slider_factor,
                effective_miss_count,
            );
        }

        let total_hits = f64::from(total_hits);

        let mut multiplier = PERFORMANCE_BASE_MULTIPLIER;

        if self.mods.nf() {
            multiplier *= (1.0 - 0.02 * effective_miss_count).max(0.9);
        }

        if self.mods.so() && total_hits > 0.0 {
            multiplier *= 1.0 - (f64::from(self.attrs.n_spinners) / total_hits).powf(0.85);
        }

        if self.mods.rx() {
            let od = self.attrs.od();

            // * https://www.desmos.com/calculator/vspzsop6td
            // * we use OD13.3 as maximum since it's the value at which great hitwidow becomes 0
            // * this is well beyond currently maximum achievable OD which is 12.17 (DTx2 + DA with OD11)
            let n100_mult = 0.75 * f64::max(0.0, if od > 0.0 { 1.0 - od / 13.33 } else { 1.0 });

            let n50_mult = f64::max(
                0.0,
                if od > 0.0 {
                    1.0 - diff_utils::pow(od / 13.33, 5)
                } else {
                    1.0
                },
            );

            // * As we're adding Oks and Mehs to an approximated number of combo breaks the result can be
            // * higher than total hits in specific scenarios (which breaks some calculations) so we need to clamp it.
            effective_miss_count = (effective_miss_count
                + f64::from(self.state.hitresults.n100) * n100_mult
                + f64::from(self.state.hitresults.n50) * n50_mult)
                .min(total_hits);
        }

        let speed_deviation = self.calculate_speed_deviation();

        let aim_value =
            self.compute_aim_value(effective_miss_count, &mut aim_estimated_slider_breaks);
        let speed_value = self.compute_speed_value(
            speed_deviation,
            effective_miss_count,
            &mut speed_estimated_slider_breaks,
        );
        let acc_value = self.compute_accuracy_value();

        let reading_value =
            self.compute_reading_value(effective_miss_count, aim_estimated_slider_breaks);
        let flashlight_value = self.compute_flashlight_value(effective_miss_count);
        let cognition_value = sum_cognition_difficulty(reading_value, flashlight_value);

        let pp = diff_utils::norm(
            PERFORMANCE_NORM_EXPONENT,
            [aim_value, speed_value, acc_value, cognition_value],
        ) * multiplier;

        OsuPerformanceAttributes {
            difficulty: self.attrs,
            pp,
            pp_acc: acc_value,
            pp_aim: aim_value,
            pp_flashlight: flashlight_value,
            pp_speed: speed_value,
            pp_reading: reading_value,
            effective_miss_count,
            speed_deviation,
            combo_based_estimated_miss_count,
            score_based_estimated_miss_count,
            aim_estimated_slider_breaks,
            speed_estimated_slider_breaks,
        }
    }

    fn compute_aim_value(
        &self,
        effective_miss_count: f64,
        aim_estimated_slider_breaks: &mut f64,
    ) -> f64 {
        if self.mods.ap() {
            return 0.0;
        }

        let mut aim_difficulty = self.attrs.aim;

        if self.attrs.n_sliders > 0 && self.attrs.aim_difficult_slider_count > 0.0 {
            let estimate_improperly_followed_difficult_sliders = if self.using_classic_slider_acc {
                // * When the score is considered classic (regardless if it was made on old client or not)
                // * we consider all missing combo to be dropped difficult sliders
                let maximum_possible_dropped_sliders = self.total_imperfect_hits();

                f64::clamp(
                    f64::min(
                        maximum_possible_dropped_sliders,
                        f64::from(self.attrs.max_combo - self.state.max_combo),
                    ),
                    0.0,
                    self.attrs.aim_difficult_slider_count,
                )
            } else {
                // * We add tick misses here since they too mean that the player didn't follow the slider properly
                // * We however aren't adding misses here because missing slider heads has a harsh penalty
                // * by itself and doesn't mean that the rest of the slider wasn't followed properly
                f64::clamp(
                    f64::from(self.n_slider_ends_dropped() + self.n_large_tick_miss()),
                    0.0,
                    self.attrs.aim_difficult_slider_count,
                )
            };

            let slider_nerf_factor = (1.0 - self.attrs.slider_factor)
                * diff_utils::pow(
                    1.0 - estimate_improperly_followed_difficult_sliders
                        / self.attrs.aim_difficult_slider_count,
                    3,
                )
                + self.attrs.slider_factor;

            aim_difficulty *= slider_nerf_factor;
        }

        let mut aim_value = Aim::difficulty_to_performance(aim_difficulty);

        let total_hits = self.total_hits();

        let len_bonus = 0.95
            + 0.35 * (total_hits / 2000.0).min(1.0)
            + f64::from(u8::from(total_hits > 2000.0)) * (total_hits / 2000.0).log10() * 0.5;

        aim_value *= len_bonus;

        if effective_miss_count > 0.0 {
            let relevant_miss_count = (effective_miss_count + *aim_estimated_slider_breaks)
                .min(self.total_imperfect_hits() + f64::from(self.n_large_tick_miss()));

            aim_value *= Self::calculate_miss_penalty(
                relevant_miss_count,
                self.attrs.aim_difficult_strain_count,
            );
        }

        // * TC bonuses are excluded when blinds is present as the increased visual difficulty is unimportant when notes cannot be seen.
        if self.mods.bl() {
            aim_value *= 1.3
                + (total_hits
                    * (0.0016 / (1.0 + 2.0 * effective_miss_count))
                    * diff_utils::pow(self.acc, 16))
                    * (1.0 - 0.003 * self.attrs.hp * self.attrs.hp);
        } else if self.mods.tc() {
            aim_value *= 1.0 + self.calculate_traceable_bonus(self.attrs.slider_factor);
        }

        aim_value *= self.acc;

        aim_value
    }

    fn compute_speed_value(
        &self,
        speed_deviation: Option<f64>,
        effective_miss_count: f64,
        speed_estimated_slider_breaks: &mut f64,
    ) -> f64 {
        let Some(speed_deviation) = speed_deviation.filter(|_| !self.mods.rx()) else {
            return 0.0;
        };

        let mut speed_value = Speed::difficulty_to_performance(self.attrs.speed);

        if effective_miss_count > 0.0 {
            let relevant_miss_count = (effective_miss_count + *speed_estimated_slider_breaks)
                .min(self.total_imperfect_hits() + f64::from(self.n_large_tick_miss()));

            speed_value *= Self::calculate_miss_penalty(
                relevant_miss_count,
                self.attrs.speed_difficult_strain_count,
            );
        }

        if self.mods.bl() {
            // * Increasing the speed value by object count for Blinds isn't
            // * ideal, so the minimum buff is given.
            speed_value *= 1.12;
        }

        let speed_high_deviation_mult = self.calculate_speed_high_deviation_nerf(speed_deviation);
        speed_value *= speed_high_deviation_mult;

        // * An effective hit window is created based on the speed SR. The higher the speed difficulty, the shorter the hit window.
        // * For example, a speed SR of 4.0 leads to an effective hit window of 20ms, which is OD 10.
        let effective_hit_window = 20.0 * (4.0 / self.attrs.speed).powf(0.35);

        // * Find the proportion of 300s on speed notes assuming the hit window was the effective hit window.
        let effective_acc = diff_utils::erf(effective_hit_window / speed_deviation);

        // * Scale speed value by normalized accuracy.
        speed_value *= diff_utils::pow(effective_acc, 2);

        speed_value
    }

    fn compute_accuracy_value(&self) -> f64 {
        if self.mods.rx() {
            return 0.0;
        }

        // * This percentage only considers HitCircles of any value - in this part
        // * of the calculation we focus on hitting the timing hit window.
        let mut amount_hit_objects_with_acc = self.attrs.n_circles;

        if !self.using_classic_slider_acc {
            amount_hit_objects_with_acc += self.attrs.n_sliders;
        }

        let hitresults = &self.state.hitresults;

        let mut better_acc_percentage = if amount_hit_objects_with_acc > 0 {
            f64::from(
                (hitresults.n300 as i32
                    - (cmp::max(
                        hitresults.total_hits() as i32 - amount_hit_objects_with_acc as i32,
                        0,
                    )))
                    * 6
                    + hitresults.n100 as i32 * 2
                    + hitresults.n50 as i32,
            ) / f64::from(amount_hit_objects_with_acc * 6)
        } else {
            0.0
        };

        // * It is possible to reach a negative accuracy with this formula. Cap it at zero - zero points.
        if better_acc_percentage < 0.0 {
            better_acc_percentage = 0.0;
        }

        // * Lots of arbitrary values from testing.
        // * Considering to use derivation from perfect accuracy in a probabilistic manner - assume normal distribution.
        let mut acc_value = f64::powf(1.52163_f64, self.attrs.od())
            * diff_utils::pow(better_acc_percentage, 24)
            * 2.83;

        // * Bonus for many hitcircles - it's harder to keep good accuracy up for longer.
        acc_value *= if amount_hit_objects_with_acc < 1000 {
            (f64::from(amount_hit_objects_with_acc) / 1000.0).powf(0.3)
        } else {
            (f64::from(amount_hit_objects_with_acc) / 1000.0).powf(0.1)
        };

        // * Increasing the accuracy value by object count for Blinds isn't
        // * ideal, so the minimum buff is given.
        if self.mods.bl() {
            acc_value *= 1.14;
        } else if self.mods.tc() {
            // * Decrease bonus for AR > 10
            acc_value *= 1.0 + 0.08 * diff_utils::reverse_lerp(self.attrs.ar, 11.5, 10.0);
        }

        acc_value
    }

    fn compute_flashlight_value(&self, effective_miss_count: f64) -> f64 {
        if !self.mods.fl() {
            return 0.0;
        }

        let mut flashlight_value = Flashlight::difficulty_to_performance(self.attrs.flashlight);

        let total_hits = self.total_hits();

        // * Penalize misses by assessing # of misses relative to the total # of objects. Default a 3% reduction for any # of misses.
        if effective_miss_count > 0.0 {
            flashlight_value *= 0.97
                * (1.0 - (effective_miss_count / total_hits).powf(0.775))
                    .powf(effective_miss_count.powf(0.875));
        }

        flashlight_value *= self.get_combo_scaling_factor();

        // * Scale the flashlight value with accuracy _slightly_.
        flashlight_value *= 0.5 + self.acc / 2.0;

        flashlight_value
    }

    fn compute_reading_value(
        &self,
        effective_miss_count: f64,
        aim_estimated_slider_breaks: f64,
    ) -> f64 {
        let mut reading_value = Reading::difficulty_to_performance(self.attrs.reading);

        if effective_miss_count > 0.0 {
            reading_value *= Self::calculate_miss_penalty(
                effective_miss_count + aim_estimated_slider_breaks,
                self.attrs.reading_difficult_note_count,
            );
        }

        // * Scale the reading value with accuracy _harshly_.
        reading_value *= diff_utils::pow(self.acc, 3);

        reading_value
    }

    fn calculate_combo_based_estimated_miss_count(&self) -> f64 {
        let Self {
            state,
            attrs,
            using_classic_slider_acc,
            ..
        } = self;

        if attrs.n_sliders == 0 {
            return f64::from(state.hitresults.misses);
        }

        let mut miss_count = f64::from(state.hitresults.misses);

        if *using_classic_slider_acc {
            // * If sliders in the map are hard - it's likely for player to drop sliderends
            // * If map has easy sliders - it's more likely for player to sliderbreak
            let likely_missed_sliderend_portion = 0.04
                + 0.06 * diff_utils::pow(f64::min(attrs.aim_top_weighted_slider_factor, 1.0), 2);

            // * Consider that full combo is maximum combo minus dropped slider tails since they don't contribute to combo but also don't break it
            // * In classic scores we can't know the amount of dropped sliders so we estimate it
            let full_combo_threshold = f64::from(attrs.max_combo)
                - (4.0 + likely_missed_sliderend_portion * f64::from(attrs.n_sliders))
                    .min(f64::from(attrs.n_sliders));

            if f64::from(state.max_combo) < full_combo_threshold {
                miss_count = full_combo_threshold / f64::max(1.0, f64::from(state.max_combo));
            }

            // * In classic scores there can't be more misses than a sum of all non-perfect judgements
            miss_count = f64::min(miss_count, self.total_imperfect_hits());

            // * Every slider has *at least* 2 combo attributed in classic mechanics.
            // * If they broke on a slider with a tick, then this still works since they would have lost at least 2 combo (the tick and the end)
            // * Using this as a max means a score that loses 1 combo on a map can't possibly have been a slider break.
            // * It must have been a slider end.
            let max_possible_slider_breaks = cmp::min(
                attrs.n_sliders,
                (attrs.max_combo.saturating_sub(state.max_combo)) / 2,
            );

            let slider_breaks = miss_count - f64::from(state.hitresults.misses);

            if slider_breaks > f64::from(max_possible_slider_breaks) {
                miss_count = f64::from(state.hitresults.misses + max_possible_slider_breaks);
            }
        } else {
            let full_combo_threshold = f64::from(attrs.max_combo - self.n_slider_ends_dropped());

            if f64::from(state.max_combo) < full_combo_threshold {
                miss_count = full_combo_threshold / f64::from(state.max_combo).max(1.0);
            }

            // * Combine regular misses with tick misses since tick misses break combo as well
            miss_count = miss_count.min(f64::from(
                self.n_large_tick_miss() + state.hitresults.misses,
            ));
        }

        miss_count
    }

    fn calculate_estimated_slider_breaks(
        &self,
        top_weighted_slider_factor: f64,
        effective_miss_count: f64,
    ) -> f64 {
        let Self {
            attrs,
            state,
            using_classic_slider_acc,
            ..
        } = self;

        let non_miss_mistakes = state.hitresults.n100 + state.hitresults.n50;

        if !using_classic_slider_acc || non_miss_mistakes == 0 {
            return 0.0;
        }

        let missed_combo_percent = 1.0 - f64::from(state.max_combo) / f64::from(attrs.max_combo);
        let mut estimated_slider_breaks = f64::min(
            f64::from(non_miss_mistakes),
            effective_miss_count * top_weighted_slider_factor,
        );

        // * Scores with more Oks and Mehs are more likely to have slider breaks.
        // * We add an arbitrary value to both sides of the division to make it more stable on extreme ends.
        let non_miss_mistake_adjustment = (f64::from(non_miss_mistakes) - estimated_slider_breaks
            + 4.5)
            / f64::from(non_miss_mistakes + 4);

        // * There is a low probability of extra slider breaks on effective miss counts close to 1, as score based calculations are good at indicating if only a single break occurred.
        estimated_slider_breaks *= diff_utils::smoothstep(effective_miss_count, 1.0, 2.0);

        estimated_slider_breaks
            * non_miss_mistake_adjustment
            * diff_utils::logistic(missed_combo_percent, 0.33, 15.0, None)
    }

    fn calculate_speed_deviation(&self) -> Option<f64> {
        if self.total_successful_hits() == 0 {
            return None;
        }

        let hitresults = &self.state.hitresults;

        // * Calculate accuracy assuming the worst case scenario
        let mut speed_note_count = self.attrs.speed_note_count;
        speed_note_count +=
            (f64::from(hitresults.total_hits()) - self.attrs.speed_note_count) * 0.1;

        // * Assume worst case: all mistakes were on speed notes
        let relevant_count_miss = f64::min(f64::from(hitresults.misses), speed_note_count);
        let relevant_count_meh = f64::min(
            f64::from(hitresults.n50),
            speed_note_count - relevant_count_miss,
        );
        let relevant_count_ok = f64::min(
            f64::from(hitresults.n100),
            speed_note_count - relevant_count_miss - relevant_count_meh,
        );
        let relevant_count_great = f64::max(
            0.0,
            speed_note_count - relevant_count_miss - relevant_count_meh - relevant_count_ok,
        );

        self.calculate_deviation(relevant_count_great, relevant_count_ok, relevant_count_meh)
    }

    fn calculate_deviation(
        &self,
        relevant_count_great: f64,
        relevant_count_ok: f64,
        relevant_count_meh: f64,
    ) -> Option<f64> {
        if relevant_count_great + relevant_count_ok + relevant_count_meh <= 0.0 {
            return None;
        }

        // * The sample proportion of successful hits.
        let n = f64::max(1.0, relevant_count_great + relevant_count_ok);
        let p = relevant_count_great / n;

        #[expect(
            clippy::items_after_statements,
            clippy::unreadable_literal,
            reason = "staying in-sync with lazer"
        )]
        // * 99% critical value for the normal distribution (one-tailed).
        const Z: f64 = 2.32634787404;

        // * We can be 99% confident that the population proportion is at least this value.
        let p_lower_bound = ((n * p + Z * Z / 2.0) / (n + Z * Z)
            - Z / (n + Z * Z) * f64::sqrt(n * p * (1.0 - p) + Z * Z / 4.0))
        .min(p);

        let great_hit_window: f64 = self.attrs.great_hit_window;
        let ok_hit_window: f64 = self.attrs.ok_hit_window;
        let meh_hit_window: f64 = self.attrs.meh_hit_window;

        let mut deviation;

        if p_lower_bound > 0.01 {
            deviation = great_hit_window / (diff_utils::SQRT2 * diff_utils::erf_inv(p_lower_bound));

            // * Subtract the deviation provided by tails that land outside the ok hit window from the deviation computed above.
            // * This is equivalent to calculating the deviation of a normal distribution truncated at +-okHitWindow.
            let ok_hit_window_tail_amount = f64::sqrt(2.0 / PI)
                * ok_hit_window
                * f64::exp(-0.5 * diff_utils::pow(ok_hit_window / deviation, 2))
                / (deviation * diff_utils::erf(ok_hit_window / (diff_utils::SQRT2 * deviation)));

            deviation *= f64::sqrt(1.0 - ok_hit_window_tail_amount);
        } else {
            // * A tested limit value for the case of a score only containing oks.
            deviation = ok_hit_window / f64::sqrt(3.0);
        }

        // * Compute and add the variance for mehs, assuming that they are uniformly distributed.
        let meh_variance = (meh_hit_window * meh_hit_window
            + ok_hit_window * meh_hit_window
            + ok_hit_window * ok_hit_window)
            / 3.0;

        let deviation = f64::sqrt(
            ((relevant_count_great + relevant_count_ok) * diff_utils::pow(deviation, 2)
                + relevant_count_meh * meh_variance)
                / (relevant_count_great + relevant_count_ok + relevant_count_meh),
        );

        Some(deviation)
    }

    fn calculate_speed_high_deviation_nerf(&self, speed_deviation: f64) -> f64 {
        let speed_value = Speed::difficulty_to_performance(self.attrs.speed);

        // * Decides a point where the PP value achieved compared to the speed deviation is assumed to be tapped improperly. Any PP above this point is considered "excess" speed difficulty.
        // * This is used to cause PP above the cutoff to scale logarithmically towards the original speed value thus nerfing the value.
        let excess_speed_difficulty_cutoff = 100.0 + 220.0 * f64::powf(22.0 / speed_deviation, 6.5);

        if speed_value <= excess_speed_difficulty_cutoff {
            return 1.0;
        }

        #[expect(clippy::items_after_statements, reason = "staying in-sync with lazer")]
        const SCALE: f64 = 50.0;

        let mut adjusted_speed_value = SCALE
            * (f64::ln((speed_value - excess_speed_difficulty_cutoff) / SCALE + 1.0)
                + excess_speed_difficulty_cutoff / SCALE);

        // * 220 UR and less are considered tapped correctly to ensure that normal scores will be punished as little as possible
        let lerp = 1.0 - diff_utils::reverse_lerp(speed_deviation, 22.0, 27.0);
        adjusted_speed_value = f64::lerp(adjusted_speed_value, speed_value, lerp);

        adjusted_speed_value / speed_value
    }

    fn calculate_traceable_bonus(&self, slider_factor: f64) -> f64 {
        // * We want to reward slider aim less, more so at lower AR
        let high_ar_slider_visibility_factor = 0.5 + (diff_utils::pow(slider_factor, 6) / 2.0);
        let low_ar_slider_visibility_factor = diff_utils::pow(slider_factor, 6);

        // * Start from normal curve, rewarding lower AR up to AR7
        let mut traceable_bonus = 0.0275;
        traceable_bonus +=
            0.025 * (12.0 - f64::max(self.attrs.ar, 7.0)) * high_ar_slider_visibility_factor;

        // * For AR up to 0 - reduce reward for very low ARs when object is visible
        if self.attrs.ar < 7.0 {
            traceable_bonus +=
                0.025 * (7.0 - f64::max(self.attrs.ar, 0.0)) * low_ar_slider_visibility_factor;
        }

        // * Starting from AR0 - cap values so they won't grow to infinity
        if self.attrs.ar < 0.0 {
            traceable_bonus +=
                0.025 * (1.0 - f64::powf(1.5, self.attrs.ar)) * low_ar_slider_visibility_factor;
        }

        traceable_bonus
    }

    // * Miss penalty assumes that a player will miss on the hardest parts of a map,
    // * so we use the amount of relatively difficult sections to adjust miss penalty
    // * to make it more punishing on maps with lower amount of hard sections.
    fn calculate_miss_penalty(miss_count: f64, diff_strain_count: f64) -> f64 {
        0.93 / (miss_count / (4.0 * diff_strain_count.max(1.0).ln()) + 1.0)
    }

    fn get_combo_scaling_factor(&self) -> f64 {
        if self.attrs.max_combo == 0 {
            1.0
        } else {
            (f64::from(self.state.max_combo).powf(0.8) / f64::from(self.attrs.max_combo).powf(0.8))
                .min(1.0)
        }
    }

    const fn total_hits(&self) -> f64 {
        self.state.hitresults.total_hits() as f64
    }

    const fn total_successful_hits(&self) -> u32 {
        self.state.hitresults.n300 + self.state.hitresults.n100 + self.state.hitresults.n50
    }

    fn total_imperfect_hits(&self) -> f64 {
        f64::from(
            self.state.hitresults.n100 + self.state.hitresults.n50 + self.state.hitresults.misses,
        )
    }

    const fn n_slider_ends_dropped(&self) -> u32 {
        self.attrs.n_sliders - self.state.hitresults.slider_end_hits
    }

    const fn n_large_tick_miss(&self) -> u32 {
        // Lazer unconditionally uses the "large tick miss" hitresult and
        // relies on this value being correctly provided by the caller / user.
        // On stable, this value should always be 0.
        //
        // This is a best-effort workaround to achieve the same behavior.
        if self.using_classic_slider_acc {
            0
        } else {
            self.attrs.n_large_ticks - self.state.hitresults.large_tick_hits
        }
    }
}
