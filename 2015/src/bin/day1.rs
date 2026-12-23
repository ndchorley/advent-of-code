use advent_of_code::read_lines;

fn main() {
    let instructions = instructions_in("input");

    println!("{}", final_floor_from(&instructions));
    println!("{}", position_of_first_entry_to_basement(&instructions))
}

fn instructions_in(file_name: &str) -> String {
    read_lines(file_name)
        .first()
        .unwrap()
        .to_string()
}

fn final_floor_from(instructions: &String) -> i32 {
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

fn position_of_first_entry_to_basement(instructions: &String) -> usize {
    fn recurse(current_floor: i32, mut instructions_with_indices: std::str::CharIndices<'_>) -> usize {
        let (position, direction) =
            next_direction_with_its_position(&mut instructions_with_indices);
        let next_floor = next_floor(current_floor, direction);

        if next_floor == -1 {
            position
        } else {
            recurse(next_floor, instructions_with_indices)
        }
    }

    recurse(0, instructions.char_indices())
}

fn next_direction_with_its_position(instructions_with_indices: &mut std::str::CharIndices<'_>) -> (usize, char) {
    let (index, direction) = instructions_with_indices.next().unwrap();
    let position = index + 1;

    (position, direction)
}
