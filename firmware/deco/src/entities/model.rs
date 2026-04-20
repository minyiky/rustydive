//! ZHL-16C tissue compartment coefficients.
//!
//! Compile-time constants stored separately from [`crate::entities::TissueState`]
//! so the coefficient table lives in flash (ROM) on embedded targets, while
//! only the mutable state array lives in RAM.
//!
//! Values sourced from the OSTC4 open-source firmware (Heinrichs Weikamp).

/// ZHL-16C coefficients for a single tissue compartment.
///
/// Each compartment models a different tissue speed — fast compartments
/// (short half-times) dominate shallow decompression; slow compartments
/// dominate deep or long exposures.
#[derive(Clone, Copy, Debug)]
pub struct CompartmentConfig {
    /// N2 half-time in minutes.
    pub ht_n2: f32,
    /// He half-time in minutes.
    pub ht_he: f32,
    /// N2 a-coefficient in bar — intercept of the Buhlmann M-value line.
    pub a_n2: f32,
    /// N2 b-coefficient (dimensionless) — slope of the Buhlmann M-value line.
    pub b_n2: f32,
    /// He a-coefficient in bar.
    pub a_he: f32,
    /// He b-coefficient (dimensionless).
    pub b_he: f32,
}

/// Full ZHL-16C coefficient table — 16 compartments ordered fastest to slowest.
pub const ZHL16C: [CompartmentConfig; 16] = [
    CompartmentConfig {
        ht_n2: 5.0,
        ht_he: 1.88,
        a_n2: 1.1696,
        b_n2: 0.5578,
        a_he: 1.6189,
        b_he: 0.4770,
    },
    CompartmentConfig {
        ht_n2: 8.0,
        ht_he: 3.02,
        a_n2: 1.0000,
        b_n2: 0.6514,
        a_he: 1.3830,
        b_he: 0.5747,
    },
    CompartmentConfig {
        ht_n2: 12.5,
        ht_he: 4.72,
        a_n2: 0.8618,
        b_n2: 0.7222,
        a_he: 1.1919,
        b_he: 0.6527,
    },
    CompartmentConfig {
        ht_n2: 18.5,
        ht_he: 6.99,
        a_n2: 0.7562,
        b_n2: 0.7825,
        a_he: 1.0458,
        b_he: 0.7223,
    },
    CompartmentConfig {
        ht_n2: 27.0,
        ht_he: 10.21,
        a_n2: 0.6200,
        b_n2: 0.8126,
        a_he: 0.9220,
        b_he: 0.7582,
    },
    CompartmentConfig {
        ht_n2: 38.3,
        ht_he: 14.48,
        a_n2: 0.5043,
        b_n2: 0.8434,
        a_he: 0.8205,
        b_he: 0.7957,
    },
    CompartmentConfig {
        ht_n2: 54.3,
        ht_he: 20.53,
        a_n2: 0.4410,
        b_n2: 0.8693,
        a_he: 0.7305,
        b_he: 0.8279,
    },
    CompartmentConfig {
        ht_n2: 77.0,
        ht_he: 29.11,
        a_n2: 0.4000,
        b_n2: 0.8910,
        a_he: 0.6502,
        b_he: 0.8553,
    },
    CompartmentConfig {
        ht_n2: 109.0,
        ht_he: 41.20,
        a_n2: 0.3750,
        b_n2: 0.9092,
        a_he: 0.5950,
        b_he: 0.8757,
    },
    CompartmentConfig {
        ht_n2: 146.0,
        ht_he: 55.19,
        a_n2: 0.3500,
        b_n2: 0.9222,
        a_he: 0.5545,
        b_he: 0.8903,
    },
    CompartmentConfig {
        ht_n2: 187.0,
        ht_he: 70.69,
        a_n2: 0.3295,
        b_n2: 0.9319,
        a_he: 0.5333,
        b_he: 0.8997,
    },
    CompartmentConfig {
        ht_n2: 239.0,
        ht_he: 90.34,
        a_n2: 0.3065,
        b_n2: 0.9403,
        a_he: 0.5189,
        b_he: 0.9073,
    },
    CompartmentConfig {
        ht_n2: 305.0,
        ht_he: 115.29,
        a_n2: 0.2835,
        b_n2: 0.9477,
        a_he: 0.5181,
        b_he: 0.9122,
    },
    CompartmentConfig {
        ht_n2: 390.0,
        ht_he: 147.42,
        a_n2: 0.2610,
        b_n2: 0.9544,
        a_he: 0.5176,
        b_he: 0.9171,
    },
    CompartmentConfig {
        ht_n2: 498.0,
        ht_he: 188.24,
        a_n2: 0.2480,
        b_n2: 0.9602,
        a_he: 0.5172,
        b_he: 0.9217,
    },
    CompartmentConfig {
        ht_n2: 635.0,
        ht_he: 240.03,
        a_n2: 0.2327,
        b_n2: 0.9653,
        a_he: 0.5119,
        b_he: 0.9267,
    },
];

// ─── Tests ───────────────────────────────────────────────────────────────────
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_has_sixteen_compartments() {
        // Assert
        assert_eq!(ZHL16C.len(), 16);
    }

    #[test]
    fn n2_half_times_are_strictly_increasing() {
        // Assert — each compartment is slower than the last
        for i in 1..ZHL16C.len() {
            assert!(
                ZHL16C[i].ht_n2 > ZHL16C[i - 1].ht_n2,
                "compartment {} ht_n2 ({}) not greater than compartment {} ({})",
                i,
                ZHL16C[i].ht_n2,
                i - 1,
                ZHL16C[i - 1].ht_n2
            );
        }
    }

    #[test]
    fn he_half_times_are_strictly_increasing() {
        // Assert — each compartment is slower than the last
        for i in 1..ZHL16C.len() {
            assert!(
                ZHL16C[i].ht_he > ZHL16C[i - 1].ht_he,
                "compartment {} ht_he ({}) not greater than compartment {} ({})",
                i,
                ZHL16C[i].ht_he,
                i - 1,
                ZHL16C[i - 1].ht_he
            );
        }
    }

    #[test]
    fn first_compartment_n2_half_time_is_5_minutes() {
        // Assert
        assert_eq!(ZHL16C[0].ht_n2, 5.0);
    }

    #[test]
    fn b_values_are_between_zero_and_one() {
        // Assert — b is a slope coefficient, must be in (0, 1) for valid M-values
        for (i, c) in ZHL16C.iter().enumerate() {
            assert!(
                c.b_n2 > 0.0 && c.b_n2 < 1.0,
                "compartment {} b_n2 out of range",
                i
            );
            assert!(
                c.b_he > 0.0 && c.b_he < 1.0,
                "compartment {} b_he out of range",
                i
            );
        }
    }
}
