use std::collections::HashMap;

mod constants;
mod map_assembly;
mod monster;
mod position;

use constants::BITS_REVERSE_LOOKUP;
use monster::{get_sea_monster, Monster};

/// Tile to locate.
pub struct Tile {
	/// Unique identifier.
	id: u32,
	/// Size: both width and height.
	size: usize,
	pixels: Vec<bool>,
}

pub struct Map {
	width: usize,
	height: usize,
	pixels: Vec<bool>,
}

impl std::fmt::Display for Map {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		for y in 0..self.height {
			for x in 0..self.width {
				let pixel = self.pixels[x + y * self.width];
				let pixel_character = if pixel { '#' } else { '.' };
				write!(f, "{}", pixel_character)?;
			}
			writeln!(f)?;
		}
		Ok(())
	}
}

impl Tile {
	pub fn id(&self) -> &u32 {
		&self.id
	}

	pub fn borders(&self) -> [u16; 8] {
		[
			self.top_border(),
			self.right_border(),
			self.bottom_border(),
			self.left_border(),
			self.reversed_top_border(),
			self.reversed_right_border(),
			self.reversed_bottom_border(),
			self.reversed_left_border(),
		]
	}

	fn convert_pixels_to_border<'a, I: std::iter::Iterator<Item = &'a bool>>(i: I) -> u16 {
		i.fold(0, |acc, current| (acc << 1) + if *current { 1 } else { 0 })
	}

	fn top_border(&self) -> u16 {
		Self::convert_pixels_to_border(self.pixels[..self.size].iter())
	}

	fn right_border(&self) -> u16 {
		Self::convert_pixels_to_border(
			(0..self.size).map(|y| &self.pixels[self.size - 1 + self.size * y]),
		)
	}

	fn left_border(&self) -> u16 {
		Self::convert_pixels_to_border((0..self.size).map(|y| &self.pixels[self.size * y]))
	}

	fn bottom_border(&self) -> u16 {
		self.pixels[(self.size - 1) * self.size..]
			.iter()
			.fold(0, |acc, current| (acc << 1) + if *current { 1 } else { 0 })
	}

	fn reversed_top_border(&self) -> u16 {
		self.reversed_border(self.top_border())
	}

	fn reversed_bottom_border(&self) -> u16 {
		self.reversed_border(self.bottom_border())
	}

	fn reversed_right_border(&self) -> u16 {
		self.reversed_border(self.right_border())
	}

	fn reversed_left_border(&self) -> u16 {
		self.reversed_border(self.left_border())
	}

	fn reversed_border(&self, border: u16) -> u16 {
		BITS_REVERSE_LOOKUP[border as usize] >> (16 - self.size)
	}

	fn pixels_without_borders(&self) -> Vec<bool> {
		let size = self.size - 2;
		let mut result = vec![false; size * size];
		for y in 1..self.size - 1 {
			for x in 1..self.size - 1 {
				if self.pixels[x + y * self.size] {
					result[x - 1 + (y - 1) * size] = true;
				}
			}
		}
		result
	}
}

/// Tile parsing went wrong.
#[derive(Debug)]
pub enum ParseTileError {
	IdMissing,
	IdPrefixInvalid,
	IdSuffixInvalid,
	ParseInt(std::num::ParseIntError),
	WidthInvalid,
}

impl std::fmt::Display for ParseTileError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::IdMissing => write!(f, "id is missing"),
			Self::IdPrefixInvalid => write!(f, "id prefix is invalid"),
			Self::IdSuffixInvalid => write!(f, "id suffix is invalid"),
			Self::ParseInt(parse_int_error) => {
				write!(f, "parse int error: {}", parse_int_error)
			}
			Self::WidthInvalid => write!(f, "width is invalid and should equal height"),
		}
	}
}

impl std::error::Error for ParseTileError {}

impl std::str::FromStr for Tile {
	type Err = ParseTileError;
	fn from_str(input: &str) -> Result<Self, Self::Err> {
		let mut lines = input.split('\n');
		let id = lines
			.next()
			.ok_or(Self::Err::IdMissing)?
			.strip_prefix("Tile")
			.ok_or(Self::Err::IdPrefixInvalid)?
			.strip_suffix(':')
			.ok_or(Self::Err::IdSuffixInvalid)?
			.trim()
			.parse::<u32>()
			.map_err(Self::Err::ParseInt)?;
		let rows = lines
			.map(|line| line.chars().map(|character| character == '#').collect())
			.collect::<Vec<Vec<bool>>>();
		let height = rows.len();
		let mut pixels = vec![false; height * height];
		for (y, row) in rows.into_iter().enumerate() {
			if row.len() != height {
				return Err(Self::Err::WidthInvalid);
			}
			for (x, pixel) in row.into_iter().enumerate() {
				pixels[x + y * height] = pixel;
			}
		}
		Ok(Self {
			id,
			size: height,
			pixels,
		})
	}
}

pub fn find_corner_tiles(tiles: &[Tile]) -> Vec<&Tile> {
	let border_occurrences = get_border_occurrences(tiles);
	let border_occurrences_scores =
		get_border_occurrences_score_per_tile(tiles, &border_occurrences);
	let min_border_occurrences_score = border_occurrences_scores.iter().min().unwrap();
	border_occurrences_scores
		.iter()
		.enumerate()
		.filter_map(|(index, count)| {
			if count == min_border_occurrences_score {
				Some(&tiles[index])
			} else {
				None
			}
		})
		.collect()
}

fn get_border_occurrences(tiles: &[Tile]) -> HashMap<u16, u16> {
	let increment_border_occurrences_count_or_insert_one = |mut acc: HashMap<u16, u16>, current| {
		match acc.get_mut(&current) {
			Some(count) => *count += 1,
			None => {
				acc.insert(current, 1);
			}
		}
		acc
	};
	tiles.iter().map(|tile| tile.borders()).flatten().fold(
		HashMap::new(),
		increment_border_occurrences_count_or_insert_one,
	)
}

fn get_border_occurrences_score_per_tile(
	tiles: &[Tile],
	border_occurences: &HashMap<u16, u16>,
) -> Vec<u16> {
	tiles
		.iter()
		.map(|tile| {
			tile.borders()
				.iter()
				.map(|border| *border_occurences.get(border).unwrap())
				.sum::<u16>()
		})
		.collect()
}

fn get_maps(map: &Map) -> Vec<Map> {
	position::ORIENTATIONS
		.iter()
		.map(|orientation| {
			let (new_dimensions, new_pixels) = position::apply_orientation_to_pixels(
				&map.pixels,
				(map.width, map.height),
				*orientation,
			);
			Map {
				width: new_dimensions.0,
				height: new_dimensions.1,
				pixels: new_pixels,
			}
		})
		.collect()
}

#[derive(Copy, Clone)]
enum SeaTile {
	Black,
	White,
	Monster,
}

fn get_monster_coordinates_with_offset(
	monster: &'_ Monster,
	offset: (usize, usize),
) -> impl std::iter::Iterator<Item = (usize, usize)> + '_ {
	monster.coordinates.iter().map(move |monster_coordinate| {
		(
			(offset.0 + monster_coordinate.0),
			(offset.1 + monster_coordinate.1),
		)
	})
}

struct MonsterMap {
	sea_tiles: Vec<SeaTile>,
	detected_monsters_count: usize,
}

impl MonsterMap {
	fn roughness(&self) -> usize {
		self.sea_tiles
			.iter()
			.filter(|tile| matches!(tile, SeaTile::Black))
			.count()
	}
}

fn detect_monsters(map: &Map, monster: &Monster) -> MonsterMap {
	let mut monsters_count = 0;
	let mut sea_tiles = vec![SeaTile::White; map.width * map.height];
	for y in 0..map.height {
		for x in 0..map.width {
			if map.pixels[x + y * map.width] {
				sea_tiles[x + y * map.height] = SeaTile::Black;
			}
		}
	}

	for y in 0..map.height {
		for x in 0..map.width {
			if !monster_fits(map, monster, (x, y)) {
				continue;
			}
			monsters_count += 1;
			for (monster_x, monster_y) in get_monster_coordinates_with_offset(monster, (x, y)) {
				sea_tiles[monster_x + monster_y * map.width] = SeaTile::Monster;
			}
		}
	}
	MonsterMap {
		sea_tiles,
		detected_monsters_count: monsters_count,
	}
}

fn monster_fits(map: &Map, monster: &Monster, offset: (usize, usize)) -> bool {
	if map.height < offset.1 + monster.height || map.width < offset.0 + monster.width {
		return false;
	}
	get_monster_coordinates_with_offset(monster, offset).all(|(x, y)| map.pixels[x + y * map.width])
}

pub fn determine_water_roughness(tiles: &[Tile], corner_tiles: &[&Tile]) -> usize {
	let reassembled_map = map_assembly::reassemble_map(tiles, corner_tiles);
	let monster = get_sea_monster();
	let all_orientation_maps = get_maps(&reassembled_map);

	let (max_roughness_map, max_roughness_monster_map) = all_orientation_maps
		.iter()
		.map(|map| (map, detect_monsters(map, &monster)))
		.max_by_key(|(_, monster_map)| monster_map.detected_monsters_count)
		.unwrap();

	for y in 0..max_roughness_map.height {
		for x in 0..max_roughness_map.width {
			let tile_character =
				match max_roughness_monster_map.sea_tiles[x + y * max_roughness_map.width] {
					SeaTile::White => '.',
					SeaTile::Black => '#',
					SeaTile::Monster => 'O',
				};
			print!("{}", tile_character);
		}
		println!();
	}

	max_roughness_monster_map.roughness()
}
