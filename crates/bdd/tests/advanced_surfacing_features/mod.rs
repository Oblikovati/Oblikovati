// SPDX-License-Identifier: GPL-2.0-only
//! All pinned `advanced-surfacing` scenarios, in 32 parts, because one test has a time limit (#4405).

use oblikovati_bdd::{BddArea, run_area_scenarios_shard};

const PARTS: usize = 32;

macro_rules! surfacing_part_test {
    ($($fn_name:ident = $part:literal),+ $(,)?) => {
        $(
            #[test]
            fn $fn_name() {
                run_area_scenarios_shard(BddArea::AdvancedSurfacing, $part, PARTS)
                    .expect("advanced-surfacing black-box BDD scenarios");
            }
        )+
    };
}

surfacing_part_test!(
    advanced_surfacing_scenarios_part_00 = 0,
    advanced_surfacing_scenarios_part_01 = 1,
    advanced_surfacing_scenarios_part_02 = 2,
    advanced_surfacing_scenarios_part_03 = 3,
    advanced_surfacing_scenarios_part_04 = 4,
    advanced_surfacing_scenarios_part_05 = 5,
    advanced_surfacing_scenarios_part_06 = 6,
    advanced_surfacing_scenarios_part_07 = 7,
    advanced_surfacing_scenarios_part_08 = 8,
    advanced_surfacing_scenarios_part_09 = 9,
    advanced_surfacing_scenarios_part_10 = 10,
    advanced_surfacing_scenarios_part_11 = 11,
    advanced_surfacing_scenarios_part_12 = 12,
    advanced_surfacing_scenarios_part_13 = 13,
    advanced_surfacing_scenarios_part_14 = 14,
    advanced_surfacing_scenarios_part_15 = 15,
    advanced_surfacing_scenarios_part_16 = 16,
    advanced_surfacing_scenarios_part_17 = 17,
    advanced_surfacing_scenarios_part_18 = 18,
    advanced_surfacing_scenarios_part_19 = 19,
    advanced_surfacing_scenarios_part_20 = 20,
    advanced_surfacing_scenarios_part_21 = 21,
    advanced_surfacing_scenarios_part_22 = 22,
    advanced_surfacing_scenarios_part_23 = 23,
    advanced_surfacing_scenarios_part_24 = 24,
    advanced_surfacing_scenarios_part_25 = 25,
    advanced_surfacing_scenarios_part_26 = 26,
    advanced_surfacing_scenarios_part_27 = 27,
    advanced_surfacing_scenarios_part_28 = 28,
    advanced_surfacing_scenarios_part_29 = 29,
    advanced_surfacing_scenarios_part_30 = 30,
    advanced_surfacing_scenarios_part_31 = 31,
);
