use aoc2026::INPS;
use criterion::{AxisScale, Criterion, PlotConfiguration, criterion_group, criterion_main};
use ident_sub::format_substitute;
use std::{hint::black_box, sync::LazyLock};
use utils::par::init_global_threadpool;

fn bench_days(c: &mut Criterion) {
    let mut bg = c.benchmark_group("Aoc");
    bg.plot_config(PlotConfiguration::default().summary_scale(AxisScale::Logarithmic));

    LazyLock::force(&INPS);
    init_global_threadpool();

    format_substitute!(
        day_, day, 1..=12, 0;
        bg.bench_function(format!("day{:02}", day), |b| {
            b.iter(|| aoc2026::solutions::day_::solve(black_box(&INPS[day-1])));
        });
    );

    bg.finish();
}

criterion_group!(benches, bench_days);
criterion_main!(benches);
