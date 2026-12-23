use std::{fs::File, io::{BufRead, BufReader}};

pub fn read_lines(file_name: &str) -> Vec<String> {
    let file = File::open(file_name).unwrap();
    let reader = BufReader::new(file);

    reader
        .lines()
        .map(|result| { result.unwrap() })
        .collect()
}

pub fn to_int(int_string: &str) -> u32 {
    u32::from_str_radix(int_string, 10).unwrap()
}
