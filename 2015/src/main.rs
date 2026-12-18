use std::{fs::File, io::{BufRead, BufReader, Lines}};

fn read_lines(file_name: &str) -> Lines<BufReader<File>> {
    let file = File::open(file_name).unwrap();
    let reader = BufReader::new(file);

    reader.lines()
}

fn main() {
    let instructions = read_lines("input").next().unwrap().unwrap();

    let floor = 
        instructions
            .chars()
            .fold(0, |current_floor, direction| {
                if direction == '(' {
                    current_floor + 1
                } else {
                    current_floor - 1
                }
            });

    println!("{}", floor);
}
