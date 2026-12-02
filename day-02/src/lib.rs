pub mod part_one;
pub mod part_two;

fn calculate_steps(input: &str) -> i32 {
    let input = input.trim().chars().map(|c| match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!("unexpected input {c}"),
    });

    let mut current_pos: i32 = 0;
    let mut steps = 0;

    for next in input {
        let diff = next - current_pos;
        let diff = if diff <= 0 { 6 + diff } else { diff };

        steps += diff;
        current_pos = next;
    }

    steps
}
