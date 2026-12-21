use file::read_lines;

mod file;

fn main() {
    let instructions =
        read_lines("input")
            .next()
            .unwrap()
            .unwrap();

    println!("{}", final_floor_from(instructions));
}

fn final_floor_from(instructions: String) -> i32 {
    instructions
        .chars()
        .fold(0, next_floor)
}

fn next_floor(current_floor: i32, direction: char) -> i32 {
    if direction == '(' {
        current_floor + 1
    } else {
        current_floor - 1
    }
}
