use path_finding::map_2d::{
	generator::{
		DiagonalNeighboursSelector, EqualKindNeighbourRule, MapGenerator, MinKindNeighbourRule,
		NeighbourRulesBuildable, NeighbourRulesBuilder, NeighboursSelector, NewTileChooser,
		NewTileNeighboursChooser, SizePreservation,
	},
	Map, ParseTileError, Point,
};

#[derive(Copy, Clone, Hash, Eq, PartialEq)]
enum PlaneCase {
	Floor,
	OccupiedSeat,
	EmptySeat,
}

impl std::convert::TryFrom<char> for PlaneCase {
	type Error = ParseTileError;
	fn try_from(character: char) -> Result<Self, Self::Error> {
		match character {
			'.' => Ok(Self::Floor),
			'#' => Ok(Self::OccupiedSeat),
			'L' => Ok(Self::EmptySeat),
			_ => Err(Self::Error::UnknownTileCharacter(character)),
		}
	}
}

impl std::fmt::Display for PlaneCase {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Floor => write!(f, "."),
			Self::OccupiedSeat => write!(f, "#"),
			Self::EmptySeat => write!(f, "L"),
		}
	}
}

fn get_plane_case_rules_builder() -> NeighbourRulesBuilder<PlaneCase> {
	NeighbourRulesBuilder::new()
		.adding_rule(
			PlaneCase::EmptySeat,
			PlaneCase::OccupiedSeat,
			EqualKindNeighbourRule::new(PlaneCase::OccupiedSeat, 0),
		)
		.adding_rule(
			PlaneCase::OccupiedSeat,
			PlaneCase::EmptySeat,
			MinKindNeighbourRule::new(PlaneCase::OccupiedSeat, 4),
		)
}

fn get_plane_case_rules_builder_more_tolerant_people() -> NeighbourRulesBuilder<PlaneCase> {
	NeighbourRulesBuilder::new()
		.adding_rule(
			PlaneCase::EmptySeat,
			PlaneCase::OccupiedSeat,
			EqualKindNeighbourRule::new(PlaneCase::OccupiedSeat, 0),
		)
		.adding_rule(
			PlaneCase::OccupiedSeat,
			PlaneCase::EmptySeat,
			MinKindNeighbourRule::new(PlaneCase::OccupiedSeat, 5),
		)
}

fn get_number_of_occupied_seats_once_pattern_has_stabilized<C: NewTileChooser<PlaneCase>>(
	map: &Map<PlaneCase>,
	tile_chooser: C,
) -> usize {
	let mut generator = MapGenerator::new(
		map.clone(),
		PlaneCase::Floor,
		tile_chooser,
		SizePreservation::Keep,
	);
	let mut previous_map = generator.get_current_map().clone();
	generator.next();
	while &previous_map != generator.get_current_map() {
		previous_map = generator.get_current_map().clone();
		generator.next();
	}
	generator
		.get_current_map()
		.iter()
		.filter_map(|(_, tile)| {
			if matches!(tile, PlaneCase::OccupiedSeat) {
				Some(tile)
			} else {
				None
			}
		})
		.count()
}

fn get_number_of_occupied_seats_once_pattern_has_stabilized_using_diagonal_neighbours(
	map: &Map<PlaneCase>,
) -> usize {
	get_number_of_occupied_seats_once_pattern_has_stabilized(
		map,
		NewTileNeighboursChooser::from_builder(DiagonalNeighboursSelector, get_plane_case_rules_builder()),
	)
}

fn get_number_of_occupied_seats_once_pattern_has_stabilized_using_distant_neighbours(
	map: &Map<PlaneCase>,
) -> usize {
	get_number_of_occupied_seats_once_pattern_has_stabilized(
		map,
		NewTileNeighboursChooser::from_builder(DistantNeighboursSelector, get_plane_case_rules_builder_more_tolerant_people()),
	)
}

struct DistantNeighboursSelector;

impl NeighboursSelector<PlaneCase> for DistantNeighboursSelector {
	fn select_neighbours<'a>(
		&self,
		map: &'a Map<PlaneCase>,
		position: Point<i32>,
	) -> Vec<&'a PlaneCase> {
		[
			Point::new(-1, -1), // top left
			Point::new(0, -1),  // top
			Point::new(1, -1),  // top right
			Point::new(1, 0),   // right
			Point::new(1, 1),   // bottom right
			Point::new(0, 1),   // bottom
			Point::new(-1, 1),  // bottom left
			Point::new(-1, 0),  // left
		]
		.into_iter()
		.filter_map(|offset| {
			first_neighbour_with_offset_matching(map, position, offset, |tile| {
				matches!(tile, PlaneCase::EmptySeat | PlaneCase::OccupiedSeat)
			})
		})
		.collect()
	}
}

fn first_neighbour_with_offset_matching<P: Fn(&PlaneCase) -> bool>(
	map: &Map<PlaneCase>,
	start: Point<i32>,
	offset: Point<i32>,
	predicate: P,
) -> Option<&PlaneCase> {
	fn is_position_valid(map: &Map<PlaneCase>, position: Point<i32>) -> bool {
		(0..map.width() as i32).contains(&position.x)
			&& (0..map.height() as i32).contains(&position.y)
	}
	let mut position = start + offset;
	while is_position_valid(map, position) {
		if predicate(map.get_tile(position.x as usize, position.y as usize)) {
			return Some(map.get_tile(position.x as usize, position.y as usize));
		}
		position += offset;
	}
	None
}

fn main() -> aoc_utils::Result {
	let map = Map::try_from_string_with_default(
		&aoc_utils::input::read_lines_to_vec()?.join("\n"),
		PlaneCase::Floor,
	)?;

	let number_of_occupied_seats_once_stabilized =
		get_number_of_occupied_seats_once_pattern_has_stabilized_using_diagonal_neighbours(&map);
	println!(
		"number of occupied seats when once the pattern has stabilized: {}",
		aoc_utils::output::highlight(number_of_occupied_seats_once_stabilized),
	);

	let number_of_occupied_seats_once_stabilized =
		get_number_of_occupied_seats_once_pattern_has_stabilized_using_distant_neighbours(&map);
	println!(
		"number of occupied seats when once the pattern has stabilized with distant chooser: {}",
		aoc_utils::output::highlight(number_of_occupied_seats_once_stabilized),
	);
	Ok(())
}

#[cfg(test)]
mod tests {
	use path_finding::map_2d::Map;

	use super::{
		get_number_of_occupied_seats_once_pattern_has_stabilized_using_diagonal_neighbours,
		get_number_of_occupied_seats_once_pattern_has_stabilized_using_distant_neighbours,
		PlaneCase,
	};

	#[test]
	fn test_get_number_of_occupied_seats_once_pattern_has_stabilized_using_diagonal_neighbours() {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				let map = Map::try_from_string_with_default(
					&lines.collect::<std::io::Result<Vec<String>>>()?.join("\n"),
					PlaneCase::Floor,
				)?;
				Ok(get_number_of_occupied_seats_once_pattern_has_stabilized_using_diagonal_neighbours(
					&map,
				))
			},
			aoc_utils::test::ExampleInputFilePath::Default,
			37,
		)
		.expect("could not parse example for part 1");
	}

	#[test]
	fn test_get_number_of_occupied_seats_once_pattern_has_stabilized_using_distant_neighbours() {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				let map = Map::try_from_string_with_default(
					&lines.collect::<std::io::Result<Vec<String>>>()?.join("\n"),
					PlaneCase::Floor,
				)?;
				Ok(get_number_of_occupied_seats_once_pattern_has_stabilized_using_distant_neighbours(
					&map,
				))
			},
			aoc_utils::test::ExampleInputFilePath::Default,
			26,
		)
		.expect("could not parse example for part 2");
	}
}
