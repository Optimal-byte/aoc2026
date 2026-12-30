use std::array;
use std::iter::once;
use std::cmp::Ordering::*;
use std::collections::HashMap;
use std::simd::{StdFloat, prelude::*};
use std::sync::atomic;
use utils::*;

pub mod day_1;
pub mod day_10;
pub mod day_11;
pub mod day_12;
pub mod day_2;
pub mod day_3;
pub mod day_4;
pub mod day_5;
pub mod day_6;
pub mod day_7;
pub mod day_8;
pub mod day_9;

// This is simply to make sure I don't break the solutions while optimising.
// Of course these tests are only valid with my specific puzzle inputs.
#[cfg(test)]
mod tests {
    use crate::INPS;

    macro_rules! test_day {
        ( $day:ident, $inp:expr, $p1:literal, $p2:literal ) => {
            #[test]
            fn $day() {
                let (a, b) = super::$day::solve($inp);
                assert_eq!(a, $p1, "Part 1 result didn't match");
                assert_eq!(b, $p2, "Part 2 result didn't match");
            }
        };
    }

    test_day!(day_1, &INPS[0], 112105312, 142554384);
    test_day!(day_2, &INPS[1], 3840, 6493);
    test_day!(day_3, &INPS[2], 349, 1862);
    test_day!(day_4, &INPS[3], 8001, 1597);
    test_day!(day_5, &INPS[4], 21813, 41811222);
    test_day!(day_6, &INPS[5], 1245, "39,40");
    test_day!(day_7, &INPS[6], "16372,16681", "17808,14704");
    test_day!(day_8, &INPS[7], "kqrbhfpvqrpfkqrb", "bhffprqvpbhqkfqv");
    test_day!(day_9, &INPS[8], 8049128194, 8696750819);
    test_day!(day_10, &INPS[9], 35693199360, 881654400);
    test_day!(day_11, &INPS[10], 11308179, 195379483428990);

    #[test]
    fn day_12() {
        let res = super::day_12::solve(&INPS[11]);
        assert_eq!(res, 809333875420282, "Final result doesn't match");
    }
}
