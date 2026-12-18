use file::read_lines;

mod file;

fn main() {
    let instructions = read_lines("input").next().unwrap().unwrap();

    println!("{}", final_floor_from(instructions));
}

fn final_floor_from(instructions: String) -> i32 {
    instructions
            .chars()
            .fold(0, |current_floor, direction| {
                if direction == '(' {
                    current_floor + 1
                } else {
                    current_floor - 1
                }
            })
}
