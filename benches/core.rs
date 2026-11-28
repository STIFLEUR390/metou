use criterion::{black_box, criterion_group, criterion_main, Criterion};
use metou::{track, tracks};

fn core(c: &mut Criterion) {
    c.bench_function("generate_green_hills", |b| b.iter(|| tracks::make_data(black_box(0), false)));
    let ctrl = [macroquad::math::vec2(0.0, 0.0), macroquad::math::vec2(60.0, 0.0), macroquad::math::vec2(60.0, 60.0), macroquad::math::vec2(0.0, 60.0)];
    c.bench_function("resample_square", |b| b.iter(|| track::resample_loop(black_box(&ctrl), 3.0)));
}

criterion_group!(benches, core);
criterion_main!(benches);
