use advent_of_code::{read_lines, to_int};

fn main() {
    let present_dimensions = present_dimensions_in("input");

    println!("{}", total_area_required(&present_dimensions));
    println!("{}", total_length_of_ribbon_required(&present_dimensions))
}

fn total_area_required(present_dimensions: &Vec<Dimensions>) -> u32 {
    present_dimensions
        .iter()
        .map(to_surface_area_with_slack)
        .sum()
}

fn present_dimensions_in(file_name: &str) -> Vec<Dimensions> {
    read_lines(file_name)
        .iter()
        .map(to_dimensions)
        .collect()
}

struct Dimensions {
    length: u32,
    width: u32,
    height: u32
}

fn to_dimensions(line: &String) -> Dimensions {
    let dimensions_as_strings: Vec<&str> = line.split('x').collect();

    Dimensions {
        length: to_int(dimensions_as_strings[0]),
        width: to_int(dimensions_as_strings[1]),
        height: to_int(dimensions_as_strings[2])
    }
}

fn to_surface_area_with_slack(dimensions: &Dimensions) -> u32 {
    let mut side_areas = [
        dimensions.width * dimensions.height,
        dimensions.length * dimensions.height,
        dimensions.width * dimensions.length
    ];

    let surface_area =
        side_areas
            .into_iter()
            .fold(
                0,
                |total, side_area| { total + 2 * side_area }
            );
    
    let slack = {
        side_areas.sort();
        side_areas[0]
    };

    surface_area + slack
}

fn total_length_of_ribbon_required(dimensions: &Vec<Dimensions>) -> u32 {
    dimensions
        .iter()
        .map(to_ribbon_length)
        .sum()
}

fn to_ribbon_length(dimensions: &Dimensions) -> u32 {
    let mut side_perimeters = [
        2 * dimensions.length + 2 * dimensions.height,
        2 * dimensions.length + 2 * dimensions.width,
        2 * dimensions.width + 2 * dimensions.height
    ];

    let smallest_perimeter = {
        side_perimeters.sort();
        side_perimeters[0]
    };

    let volume =
        dimensions.length * dimensions.width * dimensions.height;
    
    smallest_perimeter + volume
}
