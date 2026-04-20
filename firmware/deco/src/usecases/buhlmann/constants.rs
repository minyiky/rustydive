//! Pre-computed Buhlmann rate constants for all 16 compartments.
//!
//! `k = ln(2) / half_time_minutes`
//!
//! Computing these once as `const` literals avoids repeated division on every
//! sensor tick. Values are derived directly from the [`crate::entities::ZHL16C`]
//! half-time table.

/// N2 rate constants for all 16 compartments (min⁻¹).
pub const K_N2: [f32; 16] = [
    0.13862944,  // ht_n2 =   5.0 min
    0.086_643_4, // ht_n2 =   8.0 min
    0.05545177,  // ht_n2 =  12.5 min
    0.03746742,  // ht_n2 =  18.5 min
    0.02567212,  // ht_n2 =  27.0 min
    0.01809862,  // ht_n2 =  38.3 min
    0.01276514,  // ht_n2 =  54.3 min
    0.00900191,  // ht_n2 =  77.0 min
    0.00635915,  // ht_n2 = 109.0 min
    0.00474758,  // ht_n2 = 146.0 min
    0.00370667,  // ht_n2 = 187.0 min
    0.00289995,  // ht_n2 = 239.0 min
    0.00227261,  // ht_n2 = 305.0 min
    0.00177704,  // ht_n2 = 390.0 min
    0.00139186,  // ht_n2 = 498.0 min
    0.00109157,  // ht_n2 = 635.0 min
];

/// Pre-computed `exp(-k_n2[i] / 60)` — decay factor for a 1-second Haldane step.
///
/// Eliminates all `expf` calls from the real-time 1 Hz sensor loop.
/// Equivalent to `expf(-K_N2[i] * (1.0 / 60.0))` for each compartment.
pub const EXP_1S_N2: [f32; 16] = [
    0.99769218,  // compartment  0  ht_n2 =   5.0 min
    0.998_557,   // compartment  1  ht_n2 =   8.0 min
    0.99907623,  // compartment  2  ht_n2 =  12.5 min
    0.99937574,  // compartment  3  ht_n2 =  18.5 min
    0.999_572_2, // compartment  4  ht_n2 =  27.0 min
    0.999_698_4, // compartment  5  ht_n2 =  38.3 min
    0.999_787_3, // compartment  6  ht_n2 =  54.3 min
    0.999_85,    // compartment  7  ht_n2 =  77.0 min
    0.999_894,   // compartment  8  ht_n2 = 109.0 min
    0.999_920_9, // compartment  9  ht_n2 = 146.0 min
    0.99993822,  // compartment 10  ht_n2 = 187.0 min
    0.99995167,  // compartment 11  ht_n2 = 239.0 min
    0.999_962_1, // compartment 12  ht_n2 = 305.0 min
    0.999_970_4, // compartment 13  ht_n2 = 390.0 min
    0.999_976_8, // compartment 14  ht_n2 = 498.0 min
    0.999_981_8, // compartment 15  ht_n2 = 635.0 min
];

/// Pre-computed `exp(-k_he[i] / 60)` — decay factor for a 1-second Haldane step.
pub const EXP_1S_HE: [f32; 16] = [
    0.993_873_9, // compartment  0  ht_he =   1.88 min
    0.99618199,  // compartment  1  ht_he =   3.02 min
    0.99755544,  // compartment  2  ht_he =   4.72 min
    0.99834865,  // compartment  3  ht_he =   6.99 min
    0.998_869_2, // compartment  4  ht_he =  10.21 min
    0.999_202_5, // compartment  5  ht_he =  14.48 min
    0.99943744,  // compartment  6  ht_he =  20.53 min
    0.999_603_2, // compartment  7  ht_he =  29.11 min
    0.999_719_6, // compartment  8  ht_he =  41.20 min
    0.99979069,  // compartment  9  ht_he =  55.19 min
    0.999_836_6, // compartment 10  ht_he =  70.69 min
    0.99987212,  // compartment 11  ht_he =  90.34 min
    0.999_899_8, // compartment 12  ht_he = 115.29 min
    0.999_921_6, // compartment 13  ht_he = 147.42 min
    0.99993864,  // compartment 14  ht_he = 188.24 min
    0.999_951_9, // compartment 15  ht_he = 240.03 min
];

/// Pre-computed `exp(-k_n2[i] * 1.0)` — decay factor for a 1-minute Haldane step.
pub const EXP_1MIN_N2: [f32; 16] = [
    0.870_550_6, // compartment  0
    0.91700404,  // compartment  1
    0.946_057_7, // compartment  2
    0.963_225_8, // compartment  3
    0.974_654_6, // compartment  4
    0.982_064_2, // compartment  5
    0.987_316,   // compartment  6
    0.991_038_5, // compartment  7
    0.99366103,  // compartment  8
    0.995_263_7, // compartment  9
    0.99630019,  // compartment 10
    0.997_104_2, // compartment 11
    0.99772997,  // compartment 12
    0.99822454,  // compartment 13
    0.998_609_1, // compartment 14
    0.99890903,  // compartment 15
];

/// Pre-computed `exp(-k_he[i] * 1.0)` — decay factor for a 1-minute Haldane step.
pub const EXP_1MIN_HE: [f32; 16] = [
    0.691_635_4, // compartment  0
    0.79491587,  // compartment  1
    0.863_420_9, // compartment  2
    0.90559508,  // compartment  3
    0.934_364_2, // compartment  4
    0.95325866,  // compartment  5
    0.96680061,  // compartment  6
    0.97647025,  // compartment  7
    0.983_316_7, // compartment  8
    0.98751855,  // compartment  9
    0.990_242_9, // compartment 10
    0.99235636,  // compartment 11
    0.99400604,  // compartment 12
    0.99530904,  // compartment 13
    0.996_324_8, // compartment 14
    0.99711617,  // compartment 15
];

/// Pre-computed `exp(-k_n2[i] * 2.0)` — decay factor for a 2-minute Haldane step.
pub const EXP_2MIN_N2: [f32; 16] = [
    0.757_858_3, // compartment  0
    0.840_896_4, // compartment  1
    0.895_025_1, // compartment  2
    0.92780394,  // compartment  3
    0.949_951_6, // compartment  4
    0.96445005,  // compartment  5
    0.97479286,  // compartment  6
    0.982_157_3, // compartment  7
    0.98736224,  // compartment  8
    0.990_549_8, // compartment  9
    0.992_614_1, // compartment 10
    0.994_216_9, // compartment 11
    0.995_465_1, // compartment 12
    0.996_452_2, // compartment 13
    0.99722015,  // compartment 14
    0.99781924,  // compartment 15
];

/// Pre-computed `exp(-k_he[i] * 2.0)` — decay factor for a 2-minute Haldane step.
pub const EXP_2MIN_HE: [f32; 16] = [
    0.478_359_5, // compartment  0
    0.63189123,  // compartment  1
    0.745_495_6, // compartment  2
    0.82010246,  // compartment  3
    0.87303643,  // compartment  4
    0.908_702_1, // compartment  5
    0.934_703_4, // compartment  6
    0.95349414,  // compartment  7
    0.966_911_8, // compartment  8
    0.975_192_9, // compartment  9
    0.98058103,  // compartment 10
    0.98477115,  // compartment 11
    0.988_048,   // compartment 12
    0.990_640_1, // compartment 13
    0.992_663,   // compartment 14
    0.99424065,  // compartment 15
];

/// Pre-computed `exp(-k_n2[i] * 0.3)` — decay factor for a 3 m ascent at 10 m/min.
pub const EXP_3M_ASCENT_N2: [f32; 16] = [
    0.959_264_1, // compartment  0
    0.97434189,  // compartment  1
    0.983_502_1, // compartment  2
    0.988_822_7, // compartment  3
    0.992_327_9, // compartment  4
    0.99458513,  // compartment  5
    0.996_177_8, // compartment  6
    0.99730307,  // compartment  7
    0.998_094_1, // compartment  8
    0.99857674,  // compartment  9
    0.998_888_6, // compartment 10
    0.99913039,  // compartment 11
    0.999_318_4, // compartment 12
    0.999_467,   // compartment 13
    0.999_582_5, // compartment 14
    0.999_672_6, // compartment 15
];

/// Pre-computed `exp(-k_he[i] * 0.3)` — decay factor for a 3 m ascent at 10 m/min.
pub const EXP_3M_ASCENT_HE: [f32; 16] = [
    0.895_288_8, // compartment  0
    0.93346137,  // compartment  1
    0.956_900_5, // compartment  2
    0.97068924,  // compartment  3
    0.979_839_3, // compartment  4
    0.985_741_9, // compartment  5
    0.989_922_2, // compartment  6
    0.99288215,  // compartment  7
    0.994_965_5, // compartment  8
    0.99623909,  // compartment  9
    0.997_062_8, // compartment 10
    0.99770075,  // compartment 11
    0.99819803,  // compartment 12
    0.998_590_4, // compartment 13
    0.998_896,   // compartment 14
    0.999_134,   // compartment 15
];

/// Pre-computed `exp(-k_n2[i] * 10/60)` — decay factor for a 10-second deco stop step.
pub const EXP_10S_N2: [f32; 16] = [
    0.977_16,    // compartment  0
    0.985_663_2, // compartment  1
    0.990_800_6, // compartment  2
    0.993_774_9, // compartment  3
    0.99573045,  // compartment  4
    0.996_988_1, // compartment  5
    0.99787474,  // compartment  6
    0.998_500_8, // compartment  7
    0.998_940_7, // compartment  8
    0.99920905,  // compartment  9
    0.99938241,  // compartment 10
    0.999_516_8, // compartment 11
    0.999_621_3, // compartment 12
    0.999_703_9, // compartment 13
    0.999_768_1, // compartment 14
    0.999_818_1, // compartment 15
];

/// Pre-computed `exp(-k_he[i] * 10/60)` — decay factor for a 10-second deco stop step.
pub const EXP_10S_HE: [f32; 16] = [
    0.94040053,  // compartment  0
    0.962_469_2, // compartment  1
    0.975_821_6, // compartment  2
    0.98360866,  // compartment  3
    0.98874894,  // compartment  4
    0.99205357,  // compartment  5
    0.99438864,  // compartment  6
    0.99603936,  // compartment  7
    0.99719993,  // compartment  8
    0.99790886,  // compartment  9
    0.998_367_2, // compartment 10
    0.99872198,  // compartment 11
    0.998_998_5, // compartment 12
    0.999_216_6, // compartment 13
    0.99938652,  // compartment 14
    0.99951878,  // compartment 15
];

/// He rate constants for all 16 compartments (min⁻¹).
pub const K_HE: [f32; 16] = [
    0.36869637, // ht_he =   1.88 min
    0.229_519,  // ht_he =   3.02 min
    0.146_853,  // ht_he =   4.72 min
    0.099_163,  // ht_he =   6.99 min
    0.067_889,  // ht_he =  10.21 min
    0.047_869,  // ht_he =  14.48 min
    0.033_763,  // ht_he =  20.53 min
    0.023_811,  // ht_he =  29.11 min
    0.016_824,  // ht_he =  41.20 min
    0.012_56,   // ht_he =  55.19 min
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
            assert_relative_eq!(K_N2[i], LN_2 / c.ht_n2, epsilon = EPS, max_relative = EPS,);
        }
    }

    #[test]
    fn k_he_values_match_ln2_over_half_time() {
        for (i, c) in ZHL16C.iter().enumerate() {
            assert_relative_eq!(K_HE[i], LN_2 / c.ht_he, epsilon = EPS, max_relative = EPS,);
        }
    }

    #[test]
    fn k_n2_are_strictly_decreasing() {
        // Slower compartments have smaller k values (longer half-times)
        for i in 1..K_N2.len() {
            assert!(
                K_N2[i] < K_N2[i - 1],
                "K_N2[{}] ({}) should be less than K_N2[{}] ({})",
                i,
                K_N2[i],
                i - 1,
                K_N2[i - 1]
            );
        }
    }

    #[test]
    fn k_he_are_strictly_decreasing() {
        for i in 1..K_HE.len() {
            assert!(
                K_HE[i] < K_HE[i - 1],
                "K_HE[{}] ({}) should be less than K_HE[{}] ({})",
                i,
                K_HE[i],
                i - 1,
                K_HE[i - 1]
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
