use std::str::FromStr;

use day_20::{determine_water_roughness, find_corner_tiles, ParseTileError, Tile};

fn parse_tiles(input: &str) -> Result<Vec<Tile>, ParseTileError> {
	input.split("\n\n").map(Tile::from_str).collect()
}

fn main() -> aoc_utils::Result {
	let input = aoc_utils::input::read_lines_to_vec()?.join("\n");
	let tiles = parse_tiles(input.trim())?;

	let corner_tiles = find_corner_tiles(&tiles);
	println!(
		"coners ids product: {}",
		aoc_utils::output::highlight(
			corner_tiles
				.iter()
				.map(|tile| *tile.id() as u64)
				.product::<u64>()
		)
	);

	let water_roughness = determine_water_roughness(&tiles, &corner_tiles);
	println!(
		"water roughness is: {}",
		aoc_utils::output::highlight(water_roughness)
	);

	Ok(())
}
