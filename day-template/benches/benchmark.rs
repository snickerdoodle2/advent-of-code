use {{crate_name}}::{part_one, part_two};

fn main() {
    divan::main();
}

#[divan::bench]
fn bench_part_one() {
    part_one::solution(divan::black_box(include_str!("../part-one.txt"))).unwrap();
}

#[divan::bench]
fn bench_part_two() {
    part_two::solution(divan::black_box(include_str!("../part-one.txt"))).unwrap();
}
