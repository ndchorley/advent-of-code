use advent_of_code::{read_lines, to_int};

fn main() {
   let total_area_required =
    read_lines("input")
        .map(to_dimensions)
        .map(to_surface_area_with_slack)
        .fold(
            0,
            |total, surface_area_with_slack| { total + surface_area_with_slack }
        );

    println!("{}", total_area_required)
}

struct Dimensions {
    length: u32,
    width: u32,
    height: u32
}

fn to_dimensions(result: Result<String, std::io::Error>) -> Dimensions {
    let line = result.unwrap();
    let dimensions_as_strings: Vec<&str> = line.split('x').collect();

    Dimensions {
        length: to_int(dimensions_as_strings.get(0).unwrap()),
        width: to_int(dimensions_as_strings.get(1).unwrap()),
        height: to_int(dimensions_as_strings.get(2).unwrap())
    }
}

fn to_surface_area_with_slack(dimensions: Dimensions) -> u32 {
    let side_areas = [
        dimensions.width * dimensions.height,
        dimensions.length * dimensions.height,
        dimensions.width * dimensions.length
    ];

    let surface_area =
        side_areas
            .into_iter()
            .fold(0, |total, side_area| { total + 2 * side_area });
    
    let slack = side_areas.into_iter().min().unwrap();

    surface_area + slack
}