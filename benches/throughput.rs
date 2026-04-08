use criterion::{criterion_group, criterion_main, Criterion};
use hk_name_gen::{EnglishNameMode, Gender, GenerateParams, Generator, Style};

fn bench_generate(c: &mut Criterion) {
    let gen = Generator::new();
    let params = GenerateParams {
        birth_year: 1988,
        gender: Gender::Female,
        style: Style::UpperMiddleInternational,
        english_name_mode: EnglishNameMode::Auto,
        seed: Some(42),
    };
    c.bench_function("generate_one", |b| b.iter(|| gen.one(&params)));
    c.bench_function("generate_1000", |b| b.iter(|| gen.many(&params, 1000)));
}

criterion_group!(benches, bench_generate);
criterion_main!(benches);
