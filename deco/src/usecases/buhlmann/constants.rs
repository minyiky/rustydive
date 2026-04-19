//! Pre-computed Buhlmann rate constants for all 16 compartments.
//!
//! `k = ln(2) / half_time_minutes`
//!
//! Computing these once as `const` literals avoids repeated division on every
//! sensor tick. Values are derived directly from the [`crate::entities::ZHL16C`]
//! half-time table.

/// N2 rate constants for all 16 compartments (min⁻¹).
pub const K_N2: [f32; 16] = [
    0.13862944, // ht_n2 =   5.0 min
    0.08664340, // ht_n2 =   8.0 min
    0.05545177, // ht_n2 =  12.5 min
    0.03746742, // ht_n2 =  18.5 min
    0.02567212, // ht_n2 =  27.0 min
    0.01809862, // ht_n2 =  38.3 min
    0.01276514, // ht_n2 =  54.3 min
    0.00900191, // ht_n2 =  77.0 min
    0.00635915, // ht_n2 = 109.0 min
    0.00474758, // ht_n2 = 146.0 min
    0.00370667, // ht_n2 = 187.0 min
    0.00289995, // ht_n2 = 239.0 min
    0.00227261, // ht_n2 = 305.0 min
    0.00177704, // ht_n2 = 390.0 min
    0.00139186, // ht_n2 = 498.0 min
    0.00109157, // ht_n2 = 635.0 min
];

/// Pre-computed `exp(-k_n2[i] / 60)` — decay factor for a 1-second Haldane step.
///
/// Eliminates all `expf` calls from the real-time 1 Hz sensor loop.
/// Equivalent to `expf(-K_N2[i] * (1.0 / 60.0))` for each compartment.
pub const EXP_1S_N2: [f32; 16] = [
    0.99769218, // compartment  0  ht_n2 =   5.0 min
    0.99855699, // compartment  1  ht_n2 =   8.0 min
    0.99907623, // compartment  2  ht_n2 =  12.5 min
    0.99937574, // compartment  3  ht_n2 =  18.5 min
    0.99957222, // compartment  4  ht_n2 =  27.0 min
    0.99969840, // compartment  5  ht_n2 =  38.3 min
    0.99978727, // compartment  6  ht_n2 =  54.3 min
    0.99984998, // compartment  7  ht_n2 =  77.0 min
    0.99989402, // compartment  8  ht_n2 = 109.0 min
    0.99992088, // compartment  9  ht_n2 = 146.0 min
    0.99993822, // compartment 10  ht_n2 = 187.0 min
    0.99995167, // compartment 11  ht_n2 = 239.0 min
    0.99996212, // compartment 12  ht_n2 = 305.0 min
    0.99997038, // compartment 13  ht_n2 = 390.0 min
    0.99997680, // compartment 14  ht_n2 = 498.0 min
    0.99998181, // compartment 15  ht_n2 = 635.0 min
];

/// Pre-computed `exp(-k_he[i] / 60)` — decay factor for a 1-second Haldane step.
pub const EXP_1S_HE: [f32; 16] = [
    0.99387390, // compartment  0  ht_he =   1.88 min
    0.99618199, // compartment  1  ht_he =   3.02 min
    0.99755544, // compartment  2  ht_he =   4.72 min
    0.99834865, // compartment  3  ht_he =   6.99 min
    0.99886916, // compartment  4  ht_he =  10.21 min
    0.99920250, // compartment  5  ht_he =  14.48 min
    0.99943744, // compartment  6  ht_he =  20.53 min
    0.99960323, // compartment  7  ht_he =  29.11 min
    0.99971964, // compartment  8  ht_he =  41.20 min
    0.99979069, // compartment  9  ht_he =  55.19 min
    0.99983660, // compartment 10  ht_he =  70.69 min
    0.99987212, // compartment 11  ht_he =  90.34 min
    0.99989981, // compartment 12  ht_he = 115.29 min
    0.99992164, // compartment 13  ht_he = 147.42 min
    0.99993864, // compartment 14  ht_he = 188.24 min
    0.99995187, // compartment 15  ht_he = 240.03 min
];

/// Pre-computed `exp(-k_n2[i] * 1.0)` — decay factor for a 1-minute Haldane step.
pub const EXP_1MIN_N2: [f32; 16] = [
    0.87055056, // compartment  0
    0.91700404, // compartment  1
    0.94605765, // compartment  2
    0.96322580, // compartment  3
    0.97465461, // compartment  4
    0.98206418, // compartment  5
    0.98731599, // compartment  6
    0.99103849, // compartment  7
    0.99366103, // compartment  8
    0.99526367, // compartment  9
    0.99630019, // compartment 10
    0.99710425, // compartment 11
    0.99772997, // compartment 12
    0.99822454, // compartment 13
    0.99860911, // compartment 14
    0.99890903, // compartment 15
];

/// Pre-computed `exp(-k_he[i] * 1.0)` — decay factor for a 1-minute Haldane step.
pub const EXP_1MIN_HE: [f32; 16] = [
    0.69163538, // compartment  0
    0.79491587, // compartment  1
    0.86342089, // compartment  2
    0.90559508, // compartment  3
    0.93436418, // compartment  4
    0.95325866, // compartment  5
    0.96680061, // compartment  6
    0.97647025, // compartment  7
    0.98331673, // compartment  8
    0.98751855, // compartment  9
    0.99024291, // compartment 10
    0.99235636, // compartment 11
    0.99400604, // compartment 12
    0.99530904, // compartment 13
    0.99632477, // compartment 14
    0.99711617, // compartment 15
];

/// Pre-computed `exp(-k_n2[i] * 2.0)` — decay factor for a 2-minute Haldane step.
pub const EXP_2MIN_N2: [f32; 16] = [
    0.75785828, // compartment  0
    0.84089641, // compartment  1
    0.89502508, // compartment  2
    0.92780394, // compartment  3
    0.94995160, // compartment  4
    0.96445005, // compartment  5
    0.97479286, // compartment  6
    0.98215728, // compartment  7
    0.98736224, // compartment  8
    0.99054978, // compartment  9
    0.99261407, // compartment 10
    0.99421689, // compartment 11
    0.99546509, // compartment 12
    0.99645223, // compartment 13
    0.99722015, // compartment 14
    0.99781924, // compartment 15
];

/// Pre-computed `exp(-k_he[i] * 2.0)` — decay factor for a 2-minute Haldane step.
pub const EXP_2MIN_HE: [f32; 16] = [
    0.47835950, // compartment  0
    0.63189123, // compartment  1
    0.74549563, // compartment  2
    0.82010246, // compartment  3
    0.87303643, // compartment  4
    0.90870206, // compartment  5
    0.93470342, // compartment  6
    0.95349414, // compartment  7
    0.96691180, // compartment  8
    0.97519288, // compartment  9
    0.98058103, // compartment 10
    0.98477115, // compartment 11
    0.98804800, // compartment 12
    0.99064008, // compartment 13
    0.99266305, // compartment 14
    0.99424065, // compartment 15
];

/// Pre-computed `exp(-k_n2[i] * 0.3)` — decay factor for a 3 m ascent at 10 m/min.
pub const EXP_3M_ASCENT_N2: [f32; 16] = [
    0.95926412, // compartment  0
    0.97434189, // compartment  1
    0.98350208, // compartment  2
    0.98882271, // compartment  3
    0.99232795, // compartment  4
    0.99458513, // compartment  5
    0.99617778, // compartment  6
    0.99730307, // compartment  7
    0.99809407, // compartment  8
    0.99857674, // compartment  9
    0.99888862, // compartment 10
    0.99913039, // compartment 11
    0.99931845, // compartment 12
    0.99946703, // compartment 13
    0.99958253, // compartment 14
    0.99967258, // compartment 15
];

/// Pre-computed `exp(-k_he[i] * 0.3)` — decay factor for a 3 m ascent at 10 m/min.
pub const EXP_3M_ASCENT_HE: [f32; 16] = [
    0.89528882, // compartment  0
    0.93346137, // compartment  1
    0.95690047, // compartment  2
    0.97068924, // compartment  3
    0.97983930, // compartment  4
    0.98574192, // compartment  5
    0.98992222, // compartment  6
    0.99288215, // compartment  7
    0.99496552, // compartment  8
    0.99623909, // compartment  9
    0.99706282, // compartment 10
    0.99770075, // compartment 11
    0.99819803, // compartment 12
    0.99859039, // compartment 13
    0.99889601, // compartment 14
    0.99913398, // compartment 15
];

/// Pre-computed `exp(-k_n2[i] * 10/60)` — decay factor for a 10-second deco stop step.
pub const EXP_10S_N2: [f32; 16] = [
    0.97715997, // compartment  0
    0.98566320, // compartment  1
    0.99080061, // compartment  2
    0.99377489, // compartment  3
    0.99573045, // compartment  4
    0.99698811, // compartment  5
    0.99787474, // compartment  6
    0.99850081, // compartment  7
    0.99894070, // compartment  8
    0.99920905, // compartment  9
    0.99938241, // compartment 10
    0.99951679, // compartment 11
    0.99962130, // compartment 12
    0.99970387, // compartment 13
    0.99976805, // compartment 14
    0.99981809, // compartment 15
];

/// Pre-computed `exp(-k_he[i] * 10/60)` — decay factor for a 10-second deco stop step.
pub const EXP_10S_HE: [f32; 16] = [
    0.94040053, // compartment  0
    0.96246924, // compartment  1
    0.97582160, // compartment  2
    0.98360866, // compartment  3
    0.98874894, // compartment  4
    0.99205357, // compartment  5
    0.99438864, // compartment  6
    0.99603936, // compartment  7
    0.99719993, // compartment  8
    0.99790886, // compartment  9
    0.99836717, // compartment 10
    0.99872198, // compartment 11
    0.99899850, // compartment 12
    0.99921664, // compartment 13
    0.99938652, // compartment 14
    0.99951878, // compartment 15
];

/// He rate constants for all 16 compartments (min⁻¹).
pub const K_HE: [f32; 16] = [
    0.36869637, // ht_he =   1.88 min
    0.22951900, // ht_he =   3.02 min
    0.14685300, // ht_he =   4.72 min
    0.09916300, // ht_he =   6.99 min
    0.06788900, // ht_he =  10.21 min
    0.04786900, // ht_he =  14.48 min
    0.03376300, // ht_he =  20.53 min
    0.02381100, // ht_he =  29.11 min
    0.01682400, // ht_he =  41.20 min
    0.01256000, // ht_he =  55.19 min
    0.00980500, // ht_he =  70.69 min
    0.00767300, // ht_he =  90.34 min
    0.00601200, // ht_he = 115.29 min
    0.00470200, // ht_he = 147.42 min
    0.00368200, // ht_he = 188.24 min
    0.00288800, // ht_he = 240.03 min
];

// ─── Tests ───────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::ZHL16C;
    use approx::assert_relative_eq;

    const EPS: f32 = 1e-5;
    const LN_2: f32 = core::f32::consts::LN_2;

    #[test]
    fn k_n2_values_match_ln2_over_half_time() {
        // Assert — every k must equal ln(2) / half_time to within floating-point precision
        for (i, c) in ZHL16C.iter().enumerate() {
            assert_relative_eq!(K_N2[i], LN_2 / c.ht_n2, epsilon = EPS,
                max_relative = EPS,
            );
        }
    }

    #[test]
    fn k_he_values_match_ln2_over_half_time() {
        for (i, c) in ZHL16C.iter().enumerate() {
            assert_relative_eq!(K_HE[i], LN_2 / c.ht_he, epsilon = EPS,
                max_relative = EPS,
            );
        }
    }

    #[test]
    fn k_n2_are_strictly_decreasing() {
        // Slower compartments have smaller k values (longer half-times)
        for i in 1..K_N2.len() {
            assert!(K_N2[i] < K_N2[i - 1],
                "K_N2[{}] ({}) should be less than K_N2[{}] ({})",
                i, K_N2[i], i - 1, K_N2[i - 1]
            );
        }
    }

    #[test]
    fn k_he_are_strictly_decreasing() {
        for i in 1..K_HE.len() {
            assert!(K_HE[i] < K_HE[i - 1],
                "K_HE[{}] ({}) should be less than K_HE[{}] ({})",
                i, K_HE[i], i - 1, K_HE[i - 1]
            );
        }
    }

    #[test]
    fn exp_1s_n2_matches_expf() {
        for i in 0..16 {
            let expected = libm::expf(-K_N2[i] / 60.0);
            assert_relative_eq!(EXP_1S_N2[i], expected, epsilon = 1e-6);
        }
    }

    #[test]
    fn exp_1s_he_matches_expf() {
        for i in 0..16 {
            let expected = libm::expf(-K_HE[i] / 60.0);
            assert_relative_eq!(EXP_1S_HE[i], expected, epsilon = 1e-6);
        }
    }

    #[test]
    fn exp_1min_n2_matches_expf() {
        for i in 0..16 {
            assert_relative_eq!(EXP_1MIN_N2[i], libm::expf(-K_N2[i] * 1.0), epsilon = 1e-6);
        }
    }

    #[test]
    fn exp_1min_he_matches_expf() {
        for i in 0..16 {
            assert_relative_eq!(EXP_1MIN_HE[i], libm::expf(-K_HE[i] * 1.0), epsilon = 1e-6);
        }
    }

    #[test]
    fn exp_2min_n2_matches_expf() {
        for i in 0..16 {
            assert_relative_eq!(EXP_2MIN_N2[i], libm::expf(-K_N2[i] * 2.0), epsilon = 1e-6);
        }
    }

    #[test]
    fn exp_2min_he_matches_expf() {
        for i in 0..16 {
            assert_relative_eq!(EXP_2MIN_HE[i], libm::expf(-K_HE[i] * 2.0), epsilon = 1e-6);
        }
    }

    #[test]
    fn exp_3m_ascent_n2_matches_expf() {
        for i in 0..16 {
            let expected = libm::expf(-K_N2[i] * 0.3);
            assert_relative_eq!(EXP_3M_ASCENT_N2[i], expected, epsilon = 1e-6);
        }
    }

    #[test]
    fn exp_3m_ascent_he_matches_expf() {
        for i in 0..16 {
            let expected = libm::expf(-K_HE[i] * 0.3);
            assert_relative_eq!(EXP_3M_ASCENT_HE[i], expected, epsilon = 1e-6);
        }
    }

    #[test]
    fn exp_10s_n2_matches_expf() {
        for i in 0..16 {
            let expected = libm::expf(-K_N2[i] * 10.0 / 60.0);
            assert_relative_eq!(EXP_10S_N2[i], expected, epsilon = 1e-6);
        }
    }

    #[test]
    fn exp_10s_he_matches_expf() {
        for i in 0..16 {
            let expected = libm::expf(-K_HE[i] * 10.0 / 60.0);
            assert_relative_eq!(EXP_10S_HE[i], expected, epsilon = 1e-6);
        }
    }
}
