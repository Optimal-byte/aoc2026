#![feature(portable_simd)]

use ident_sub::format_substitute;
use std::sync::LazyLock;

pub static INPS: LazyLock<Vec<String>> = LazyLock::new(|| {
    (1..=DAYS_AVAILABLE)
        .map(|day| std::fs::read_to_string(format!("./inputs/input{day}.txt")))
        .collect::<Result<_, _>>()
        .expect("Failed to load puzzle inputs")
});

pub const DAYS_AVAILABLE: usize = 12;

pub mod solutions;

pub mod output_sols {
    use super::solutions;

    const DAY_MAP: [&'static str; 12] = [
        "Dusty Shed",
        "Fulminating Farmland",
        "Foggy Forest",
        "Perilous Pier",
        "Rhythmic Factory",
        "Obscured Airfield",
        "Lava Flows",
        "Word Pass",
        "Peaceful Parlor",
        "Icy Expanse",
        "Sprawling Warehouse",
        "Unfathomable Workshop",
    ];

    pub const SOLS: [fn(&str) -> String; 12] = super::format_substitute![day_, , 1..=12, 1; day_];

    super::format_substitute! {day_, day, 1..12, 0;
        pub fn day_(inp: &str) -> String {
            let (p1, p2) = solutions::day_::solve(inp);
            format!(
                "Day {}: {day_name}\
                \n\tPart 1 result: {p1}\
                \n\tPart 2 result: {p2}\n",
                day,
                day_name = DAY_MAP[day-1],
            )
        }
    }

    pub fn day_12(inp: &str) -> String {
        let p1 = solutions::day_12::solve(inp);
        format!(
            "Final day: {day_name}\
            \n\tFinal result: {p1}\n",
            day_name = DAY_MAP[11],
        )
    }
}
