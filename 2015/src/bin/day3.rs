use std::collections::HashSet;

use advent_of_code::read_lines;
use crate::Move::*;

fn main() {
    let moves = moves_in("input");
    println!("{}", number_of_houses_visited(&moves))
}

enum Move {
    North,
    South,
    East,
    West
}

fn moves_in(file_name: &str) -> Vec<Move> {
    read_lines(file_name)
        .first()
        .unwrap()
        .chars()
        .map(to_move)
        .collect()
}

fn to_move(move_char: char) -> Move {
    match move_char {
        '^' => North,
        'v' => South,
        '>' => East,
        '<' => West,
        _ => todo!()
    }
}

fn number_of_houses_visited(moves: &Vec<Move>) -> usize {
    let mut house_positions = HashSet::new();
    house_positions.insert((0, 0));

    moves
        .iter()
        .fold(
            (0, 0),
            |current_position, r#move| {
                let next_position = next_position(current_position, r#move);

                house_positions.insert(next_position);
                next_position
            }
        );

    house_positions.len()
}

fn next_position(current_position: (i32, i32), r#move: &Move) -> (i32, i32) {
    let (x, y) = current_position;

    let delta_x_delta_y =
        match r#move {
            North => (0, 1),
            South => (0, -1),
            East => (1, 0),
            West => (-1, 0),
        };
            
    let next_position =
        (x + delta_x_delta_y.0, y + delta_x_delta_y.1);

    next_position
}