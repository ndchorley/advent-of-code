use std::collections::HashSet;

use advent_of_code::read_lines;
use crate::Move::*;

fn main() {
    let all_moves = moves_in("input");

    println!("{}", houses_visited(&all_moves).len());

    let (santas_moves, robo_santas_moves) =
        separate_moves_for_santa_and_robo_santa(&all_moves);

    let santas_visits = houses_visited(&santas_moves);
    let robo_santas_visits = houses_visited(&robo_santas_moves);
    let unique_houses_visited = santas_visits.union(&robo_santas_visits);
    println!("{}", unique_houses_visited.count())
}

#[derive(Debug, Clone, Copy)]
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

fn houses_visited(moves: &Vec<Move>) -> HashSet<(i32, i32)> {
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

    house_positions
}

fn next_position(current_position: (i32, i32), r#move: &Move) -> (i32, i32) {
    let (x, y) = current_position;

    let (delta_x, delta_y) =
        match r#move {
            North => (0, 1),
            South => (0, -1),
            East => (1, 0),
            West => (-1, 0),
        };
            
    (x + delta_x , y + delta_y)
}

fn separate_moves_for_santa_and_robo_santa(all_moves: &[Move]) -> (Vec<Move>, Vec<Move>) {
    let mut santas_moves = Vec::new();
    let mut robo_santas_moves = Vec::new();

    for (index, a_move) in all_moves.iter().enumerate() {
        if index % 2 == 0 { 
            santas_moves.push(*a_move); 
        } else {
            robo_santas_moves.push(*a_move);
        }
    };

    (santas_moves, robo_santas_moves)
}
