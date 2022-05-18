use path_finding::map_2d::{compass::Direction, Point};

enum NavigationInstruction {
	Direction(Direction, u32),
	Right(u32),
	Left(u32),
	Forward(u32),
}

#[derive(Debug)]
enum ParseNavigationInstructionError {
	StringEmpty,
	InstructionUnknown(char),
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseNavigationInstructionError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::StringEmpty => write!(
				f,
				"could not parse navigation instruction from empty string"
			),
			Self::InstructionUnknown(character) => {
				write!(f, "instruction not known for `{}`", character)
			}
			Self::ParseInt(parse_int_error) => write!(f, "error parsing int: {}", parse_int_error),
		}
	}
}

impl std::error::Error for ParseNavigationInstructionError {}

impl std::str::FromStr for NavigationInstruction {
	type Err = ParseNavigationInstructionError;
	fn from_str(input: &str) -> Result<Self, Self::Err> {
		if input.is_empty() {
			return Err(Self::Err::StringEmpty);
		}
		let value = input[1..].parse::<u32>().map_err(Self::Err::ParseInt)?;
		let instruction_letter_id = input.chars().next().unwrap();
		match instruction_letter_id {
			'F' => Ok(Self::Forward(value)),
			'R' => Ok(Self::Right((value / 90) % 4)),
			'L' => Ok(Self::Left((value / 90) % 4)),
			'N' => Ok(Self::Direction(Direction::North, value)),
			'S' => Ok(Self::Direction(Direction::South, value)),
			'W' => Ok(Self::Direction(Direction::West, value)),
			'E' => Ok(Self::Direction(Direction::East, value)),
			_ => Err(Self::Err::InstructionUnknown(instruction_letter_id)),
		}
	}
}

fn move_ship_using_direction(ship_position: &mut Point<i32>, direction: &Direction, amount: i32) {
	match direction {
		Direction::North => ship_position.y += amount,
		Direction::South => ship_position.y -= amount,
		Direction::East => ship_position.x += amount,
		Direction::West => ship_position.x -= amount,
	}
}

fn execute_navigation_instructions(instructions: &[NavigationInstruction]) -> i32 {
	let mut ship_position = Point::<i32>::origin();
	let mut ship_faces_direction = Direction::East;
	for instruction in instructions {
		match instruction {
			NavigationInstruction::Direction(direction, amount) => {
				move_ship_using_direction(&mut ship_position, direction, *amount as i32)
			}
			NavigationInstruction::Forward(amount) => {
				move_ship_using_direction(&mut ship_position, &ship_faces_direction, *amount as i32)
			}
			NavigationInstruction::Right(times) => {
				for _ in 0..*times {
					ship_faces_direction = ship_faces_direction.right();
				}
			}
			NavigationInstruction::Left(times) => {
				for _ in 0..*times {
					ship_faces_direction = ship_faces_direction.left();
				}
			}
		}
	}
	ship_position.taxicab_distance_to(&Point::origin())
}

fn rotate_right_once(point: Point<i32>) -> Point<i32> {
	Point {
		x: point.y,
		y: -point.x,
	}
}

fn rotate_180_degrees(point: Point<i32>) -> Point<i32> {
	Point {
		x: -point.x,
		y: -point.y,
	}
}

fn rotate_left_once(point: Point<i32>) -> Point<i32> {
	Point {
		x: -point.y,
		y: point.x,
	}
}

fn rotate_right(point: Point<i32>, times: u32) -> Point<i32> {
	match times % 4 {
		0 => point,
		1 => rotate_right_once(point),
		2 => rotate_180_degrees(point),
		3 => rotate_left_once(point),
		_ => unreachable!(),
	}
}

fn rotate_left(point: Point<i32>, times: u32) -> Point<i32> {
	rotate_right(point, (4 - (times % 4)) % 4)
}

fn execute_navigation_instructions_interpreting_with_waypoint(
	instructions: &[NavigationInstruction],
) -> i32 {
	let mut ship_position = Point::<i32>::origin();
	let mut waypoint = Point::new(10, 1);
	for instruction in instructions {
		match instruction {
			NavigationInstruction::Direction(direction, amount) => {
				let amount = *amount as i32;
				match direction {
					Direction::North => waypoint.y += amount,
					Direction::South => waypoint.y -= amount,
					Direction::East => waypoint.x += amount,
					Direction::West => waypoint.x -= amount,
				}
			}
			NavigationInstruction::Forward(amount) => {
				ship_position.x += (*amount as i32) * waypoint.x;
				ship_position.y += (*amount as i32) * waypoint.y;
			}
			NavigationInstruction::Right(times) => {
				waypoint = rotate_right(waypoint, *times);
			}
			NavigationInstruction::Left(times) => {
				waypoint = rotate_left(waypoint, *times);
			}
		}
	}
	ship_position.taxicab_distance_to(&Point::origin())
}

fn main() -> aoc_utils::Result {
	let navigation_instructions: Vec<NavigationInstruction> =
		aoc_utils::parse::try_load_lines(aoc_utils::input::read_lines()?)?;
	let ship_ends_at_taxicab_distance_from_origin =
		execute_navigation_instructions(&navigation_instructions);
	println!(
		"ship ends at taxicab distance from origin: {}",
		aoc_utils::output::highlight(ship_ends_at_taxicab_distance_from_origin)
	);
	let ship_ends_at_taxicab_distance_from_origin =
		execute_navigation_instructions_interpreting_with_waypoint(&navigation_instructions);
	println!(
		"ship ends at taxicab distance from origin while interpreting with waypoint: {}",
		aoc_utils::output::highlight(ship_ends_at_taxicab_distance_from_origin)
	);
	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{
		execute_navigation_instructions,
		execute_navigation_instructions_interpreting_with_waypoint, NavigationInstruction,
	};

	#[test]
	fn test_execute_navigation_instructions() {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				let navigation_instructions: Vec<NavigationInstruction> =
					aoc_utils::parse::try_load_lines(lines)?;
				Ok(execute_navigation_instructions(&navigation_instructions))
			},
			aoc_utils::test::ExampleInputFilePath::Default,
			25,
		)
		.expect("could not run example for part 1");
	}

	#[test]
	fn test_execute_navigation_instructions_interpreting_with_waypoint() {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				let navigation_instructions: Vec<NavigationInstruction> =
					aoc_utils::parse::try_load_lines(lines)?;
				Ok(execute_navigation_instructions_interpreting_with_waypoint(&navigation_instructions))
			},
			aoc_utils::test::ExampleInputFilePath::Default,
			286,
		)
		.expect("could not run example for part 2");
	}
}
