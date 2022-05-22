use std::collections::HashSet;

enum HexDirection {
	NorthEast,
	NorthWest,
	East,
	West,
	SouthEast,
	SouthWest,
}

impl HexDirection {
	fn offset(&self) -> (i32, i32) {
		match self {
			Self::East => (1, 0),
			Self::NorthEast => (0, 1),
			Self::NorthWest => (-1, 1),
			Self::West => (-1, 0),
			Self::SouthWest => (0, -1),
			Self::SouthEast => (1, -1),
		}
	}
}

fn parse_directions(line: &str) -> Vec<HexDirection> {
	let mut result = Vec::new();
	let mut index = 0;
	while index < line.len() {
		match &line[index..index + 1] {
			"e" => {
				result.push(HexDirection::East);
				index += 1;
			}
			"w" => {
				result.push(HexDirection::West);
				index += 1;
			}
			_ => {
				match &line[index..index + 2] {
					"se" => result.push(HexDirection::SouthEast),
					"sw" => result.push(HexDirection::SouthWest),
					"ne" => result.push(HexDirection::NorthEast),
					"nw" => result.push(HexDirection::NorthWest),
					_ => panic!("unexpected character"),
				}
				index += 2;
			}
		}
	}
	result
}

fn get_tiles_the_crew_flipped(
	lines: aoc_utils::input::Lines,
) -> aoc_utils::Result<HashSet<(i32, i32)>> {
	let mut black_tiles = HashSet::new();
	for line in lines {
		let line = line?;
		let directions = parse_directions(&line);
		let mut coordinates = (0, 0);
		for direction in directions {
			let offset = direction.offset();
			coordinates.0 += offset.0;
			coordinates.1 += offset.1;
		}
		if black_tiles.contains(&coordinates) {
			black_tiles.remove(&coordinates);
		} else {
			black_tiles.insert(coordinates);
		}
	}
	Ok(black_tiles)
}

fn flip_black_tiles(black_tiles: HashSet<(i32, i32)>) -> HashSet<(i32, i32)> {
	let (min_x, max_x, min_y, max_y) =
		black_tiles
			.iter()
			.fold((i32::MAX, i32::MIN, i32::MAX, i32::MIN), |acc, current| {
				(
					std::cmp::min(acc.0, current.0),
					std::cmp::max(acc.1, current.0),
					std::cmp::min(acc.2, current.1),
					std::cmp::max(acc.3, current.1),
				)
			});

	let mut result = HashSet::new();
	for y in min_y - 1..max_y + 2 {
		for x in min_x - 1..max_x + 2 {
			let was_black = black_tiles.contains(&(x, y));
			let number_of_black_neighbours = get_black_neighbours(&black_tiles, x, y);
			let new_is_black = if was_black {
				number_of_black_neighbours == 1 || number_of_black_neighbours == 2
			} else {
				number_of_black_neighbours == 2
			};
			if new_is_black {
				result.insert((x, y));
			}
		}
	}
	result
}

fn get_black_neighbours(black_tiles: &HashSet<(i32, i32)>, x: i32, y: i32) -> usize {
	[
		HexDirection::East,
		HexDirection::NorthEast,
		HexDirection::NorthWest,
		HexDirection::SouthEast,
		HexDirection::SouthWest,
		HexDirection::West,
	]
	.iter()
	.map(|direction| {
		let offset = direction.offset();
		(x + offset.0, y + offset.1)
	})
	.filter(|coordinates| black_tiles.contains(coordinates))
	.count()
}

fn main() -> aoc_utils::Result {
	let mut black_tiles = get_tiles_the_crew_flipped(aoc_utils::input::read_lines()?)?;

	println!(
		"after instructions, there are {} black tiles",
		aoc_utils::output::highlight(black_tiles.len())
	);

	for _ in 0..100 {
		black_tiles = flip_black_tiles(black_tiles);
	}
	println!(
		"after 100 days, {} tiles would be black",
		aoc_utils::output::highlight(black_tiles.len())
	);
	Ok(())
}
