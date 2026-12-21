use file::read_lines;

mod file;

fn main() {
    let instructions = instructions_in("input");

    println!("{}", final_floor_from(&instructions));
    println!("{}", position_of_first_entry_to_basement(&instructions))
}

fn instructions_in(file_name: &str) -> String {
    read_lines(file_name)
        .next()
        .unwrap()
        .unwrap()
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

fn position_of_first_entry_to_basement(instructions: &String) -> i32 {
    fn recurse(current_floor: i32, mut indicies_and_instructions: std::str::CharIndices<'_>) -> i32 {
        let (position, direction) =
            next_direction_with_its_position(&mut indicies_and_instructions);
        let next_floor = next_floor(current_floor, direction);

        if next_floor == -1 {
            position.try_into().unwrap()
        } else {
            recurse(next_floor, indicies_and_instructions)
        }
    }

    recurse(0, instructions.char_indices())
}

fn next_direction_with_its_position(indicies_and_instructions: &mut std::str::CharIndices<'_>) -> (usize, char) {
    let (index, direction) = indicies_and_instructions.next().unwrap();
    let position = index + 1;

    (position, direction)
}
