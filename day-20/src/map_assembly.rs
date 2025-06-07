use std::collections::{HashMap, HashSet};

use super::constants::BORDER_INDICES_LOOKUP;
use super::position::{apply_orientation_to_pixels, Flip, Orientation, Rotation, ORIENTATIONS};
use super::{get_border_occurrences, Map, Tile};

#[derive(Copy, Clone, Debug)]
pub struct AssembledTile {
	pub location: (usize, usize),
	pub orientation: Orientation,
}

#[derive(Debug)]
struct AvailablePositionRequirements {
	required_top: Option<u16>,
	required_left: Option<u16>,
}

pub fn reassemble_map(tiles: &[Tile], corner_tiles: &[&Tile]) -> Map {
	let (map_size, tiles_positions) = get_tiles_positions(tiles, corner_tiles);
	constitute_map_with_positions(tiles, &tiles_positions, map_size)
}

fn constitute_map_with_positions(
	tiles: &[Tile],
	tiles_positions: &[AssembledTile],
	map_size: (usize, usize),
) -> Map {
	let new_tile_size = tiles[0].size - 2;
	let width = map_size.0 * new_tile_size;
	let height = map_size.1 * new_tile_size;
	let oriented_tiles_pixels = tiles
		.iter()
		.zip(tiles_positions)
		.map(|(tile, tile_position)| {
			let initial_tile_pixels = tile.pixels_without_borders();
			let new_pixels = apply_orientation_to_pixels(
				&initial_tile_pixels,
				(new_tile_size, new_tile_size),
				tile_position.orientation,
			)
			.1;
			(tile_position.location, new_pixels)
		});
	let mut pixels = vec![false; width * height];
	for (tile_coordinates, new_pixels) in oriented_tiles_pixels {
		let offset = (
			tile_coordinates.0 * new_tile_size,
			tile_coordinates.1 * new_tile_size,
		);
		copy_pixels(
			&new_pixels,
			(new_tile_size, new_tile_size),
			&mut pixels,
			offset,
			(width, height),
		);
	}
	Map {
		width,
		height,
		pixels,
	}
}

fn copy_pixels(
	source: &[bool],
	source_dimensions: (usize, usize),
	destination: &mut [bool],
	destination_offset: (usize, usize),
	destination_dimensions: (usize, usize),
) {
	for source_y in 0..source_dimensions.1 {
		for source_x in 0..source_dimensions.0 {
			let pixel = source[source_x + source_y * source_dimensions.0];
			let destination_x = destination_offset.0 + source_x;
			let destination_y = destination_offset.1 + source_y;
			destination[destination_x + destination_y * destination_dimensions.0] = pixel;
		}
	}
}

fn get_tiles_positions(
	tiles: &[Tile],
	corner_tiles: &[&Tile],
) -> ((usize, usize), Vec<AssembledTile>) {
	let map_sizes = get_possible_map_sizes(tiles.len());
	let start_corner = corner_tiles
		.iter()
		.next()
		.expect("need at least one corner to start");
	let start_corner_position = tiles
		.iter()
		.position(|tile| tile.id == start_corner.id)
		.expect("corner choosen as start was not in tiles list");
	for map_size in &map_sizes {
		if let Some(arrangement) =
			attempt_to_find_map_arrangment(tiles, start_corner_position, map_size)
		{
			return ((map_size.0 as usize, map_size.1 as usize), arrangement);
		}
	}
	panic!("unable to find a suitable tile pattern");
}

fn get_possible_map_sizes(tiles_count: usize) -> Vec<(u32, u32)> {
	let mut tiles_len_primes_composition = arithmetic::primes::get_primes_composition(tiles_count as u32);
	tiles_len_primes_composition.retain(|factor| *factor > 1);
	let mut possible_map_sizes = HashSet::<(u32, u32)>::new();
	for i in 0..tiles_len_primes_composition.len() {
		for factors_combinations in combinatorics::combinations(&tiles_len_primes_composition, i) {
			let a = factors_combinations.iter().copied().product::<u32>();
			let b = tiles_count as u32 / a;
			possible_map_sizes.insert((a, b));
			possible_map_sizes.insert((b, a));
		}
	}
	let mut possible_map_sizes: Vec<_> = possible_map_sizes.into_iter().collect();
	possible_map_sizes.sort_by_key(|map_size| {
		std::cmp::max(map_size.0, map_size.1) - std::cmp::min(map_size.0, map_size.1)
	});
	possible_map_sizes
}

fn attempt_to_find_map_arrangment(
	tiles: &[Tile],
	start_corner_position: usize,
	target_size: &(u32, u32),
) -> Option<Vec<AssembledTile>> {
	fn helper(
		borders: &[[u16; 8]],
		assembled_tiles: &mut Vec<Option<AssembledTile>>,
		map_size: &(u32, u32),
	) -> Option<Vec<AssembledTile>> {
		if are_all_tiles_assembled(assembled_tiles) {
			let assembly = assembled_tiles
				.iter()
				.copied()
				.flatten()
				.collect::<Vec<_>>();
			return if is_assembly_valid(&assembly) {
				Some(assembly)
			} else {
				None
			};
		}

		let tiles_to_assemble = get_tiles_to_assemble(assembled_tiles);
		let first_available_position =
			get_first_available_position(borders, assembled_tiles, map_size);
		let tiles_matching_position = tiles_to_assemble
			.iter()
			.copied()
			.filter(|tile_to_assemble| {
				let has_top_border = first_available_position.1.required_top.is_none()
					|| borders[*tile_to_assemble]
						.contains(&first_available_position.1.required_top.unwrap());
				let has_left_border = first_available_position.1.required_left.is_none()
					|| borders[*tile_to_assemble]
						.contains(&first_available_position.1.required_left.unwrap());
				has_top_border && has_left_border
			})
			.collect::<Vec<usize>>();

		for tile_matching_position in tiles_matching_position {
			for orientation in &ORIENTATIONS {
				let arrangment = arrange_borders(&borders[tile_matching_position], orientation);
				let (top, left) = (arrangment[0], arrangment[3]);
				let (available_position, requirements) =
					(&first_available_position.0, &first_available_position.1);

				if determine_whether_meets_requirement(requirements, top, left) {
					assembled_tiles[tile_matching_position] = Some(AssembledTile {
						location: *available_position,
						orientation: *orientation,
					});
					if let Some(end) = helper(borders, assembled_tiles, map_size) {
						return Some(end);
					}
					assembled_tiles[tile_matching_position] = None;
				}
			}
		}
		None
	}

	let borders = tiles.iter().map(|tile| tile.borders()).collect::<Vec<_>>();
	let first_tile_orientation = select_start_tile(tiles, start_corner_position);
	let mut assembled_tiles = vec![Option::<AssembledTile>::None; borders.len()];
	assembled_tiles[start_corner_position] = Some(AssembledTile {
		location: (0, 0),
		orientation: first_tile_orientation,
	});
	helper(&borders, &mut assembled_tiles, target_size)
}

fn select_start_tile(tiles: &[Tile], start_corner_position: usize) -> Orientation {
	let occurrences = get_border_occurrences(tiles);
	let corner_borders = tiles[start_corner_position].borders();
	let mut borders = arrange_borders(
		&corner_borders,
		&Orientation {
			flip: Flip::Initial,
			rotation: Rotation::Deg0,
		},
	);
	let max_border_occurrence = borders
		.iter()
		.map(|border| occurrences.get(border).unwrap())
		.max()
		.unwrap();
	let rotations = [
		Rotation::Deg0,
		Rotation::Deg90,
		Rotation::Deg180,
		Rotation::Deg270,
	];
	let mut rotation_index = 0;
	while occurrences.get(&borders[1]).unwrap() + occurrences.get(&borders[2]).unwrap()
		< 2 * max_border_occurrence
	{
		rotation_index += 1;
		borders = arrange_borders(
			&corner_borders,
			&Orientation {
				flip: Flip::Initial,
				rotation: rotations[rotation_index],
			},
		);
	}
	Orientation {
		flip: Flip::Initial,
		rotation: rotations[rotation_index],
	}
}

fn are_all_tiles_assembled(assembled_tiles: &mut [Option<AssembledTile>]) -> bool {
	!assembled_tiles
		.iter()
		.any(|assembled_tile| assembled_tile.is_none())
}

fn is_assembly_valid(assembled_tiles: &[AssembledTile]) -> bool {
	let locations = assembled_tiles
		.iter()
		.map(|assembled_tile| assembled_tile.location)
		.collect::<HashSet<_>>();
	let max_x = locations.iter().map(|location| location.0).max().unwrap();
	let max_y = locations.iter().map(|location| location.1).max().unwrap();
	for y in 0..=max_y {
		for x in 0..=max_x {
			if !locations.contains(&(x, y)) {
				return false;
			}
		}
	}
	true
}

fn get_tiles_to_assemble(assembled_tiles: &[Option<AssembledTile>]) -> Vec<usize> {
	assembled_tiles
		.iter()
		.enumerate()
		.filter_map(|(index, assembled)| {
			if assembled.is_none() {
				Some(index)
			} else {
				None
			}
		})
		.collect()
}

fn get_first_available_position(
	borders: &[[u16; 8]],
	assembled_tiles: &[Option<AssembledTile>],
	map_size: &(u32, u32),
) -> ((usize, usize), AvailablePositionRequirements) {
	let resolved_right_bottom_list = assembled_tiles
		.iter()
		.enumerate()
		.filter_map(|(index, assembled)| {
			if let Some(assembled) = assembled {
				let arranged_borders = arrange_borders(&borders[index], &assembled.orientation);
				let (right, bottom) = (arranged_borders[1], arranged_borders[2]);
				Some((assembled.location, (right, bottom)))
			} else {
				None
			}
		})
		.collect::<HashMap<(usize, usize), (u16, u16)>>();
	for y in 0..map_size.1 as usize {
		for x in 0..map_size.0 as usize {
			if !resolved_right_bottom_list.contains_key(&(x, y)) {
				let required_top = if y < 1 {
					None
				} else {
					resolved_right_bottom_list
						.get(&(x, y - 1))
						.map(|right_bottom| right_bottom.1)
				};
				let required_left = if x < 1 {
					None
				} else {
					resolved_right_bottom_list
						.get(&(x - 1, y))
						.map(|right_bottom| right_bottom.0)
				};
				let requirements = AvailablePositionRequirements {
					required_top,
					required_left,
				};
				return ((x, y), requirements);
			}
		}
	}
	panic!("could not find next available position");
}

fn determine_whether_meets_requirement(
	requirements: &AvailablePositionRequirements,
	top: u16,
	left: u16,
) -> bool {
	let meets_top_requirements =
		requirements.required_top.is_none() || Some(top) == requirements.required_top;
	let meets_left_requirements =
		requirements.required_left.is_none() || Some(left) == requirements.required_left;
	meets_top_requirements && meets_left_requirements
}

fn arrange_borders(borders: &[u16; 8], orientation: &Orientation) -> [u16; 4] {
	let flip_index = orientation.flip as u8 as usize;
	let rotation_index = orientation.rotation as u8 as usize;

	let indices = BORDER_INDICES_LOOKUP[flip_index][rotation_index];
	let mut new_borders = [0u16; 4];
	for (position, index) in indices.iter().enumerate() {
		new_borders[position] = borders[*index as usize];
	}
	new_borders
}
