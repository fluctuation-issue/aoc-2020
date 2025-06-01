use day_17::{Grid3, Grid4};

fn load_initial_grid(
	lines: aoc_utils::input::Lines,
) -> aoc_utils::Result<(usize, usize, Vec<bool>)> {
	let rows = lines
		.map(|line| {
			Ok(line?
				.chars()
				.map(|character| character == '#')
				.collect::<Vec<bool>>())
		})
		.collect::<std::io::Result<Vec<Vec<bool>>>>()?;
	let width = rows.iter().map(|row| row.len()).max().unwrap();
	let height = rows.len();
	let mut result = vec![false; width * height];
	for (y, row) in rows.into_iter().enumerate() {
		for (x, cube) in row.into_iter().enumerate() {
			result[x + y * width] = cube;
		}
	}
	Ok((width, height, result))
}

fn load_grid3(initial_grid: &[bool], width: usize, height: usize) -> Grid3 {
	let mut result = Grid3::default();
	for y in 0..height {
		for x in 0..width {
			result.set_cube_at((x as i32, y as i32, 0), initial_grid[x + y * width]);
		}
	}
	result
}

fn load_grid4(initial_grid: &[bool], width: usize, height: usize) -> Grid4 {
	let mut result = Grid4::default();
	for y in 0..height {
		for x in 0..width {
			result.set_cube_at((x as i32, y as i32, 0, 0), initial_grid[x + y * width]);
		}
	}
	result
}

fn make_cycles_grid3(initial_grid: &[bool], width: usize, height: usize) {
	let mut grid = load_grid3(initial_grid, width, height);
	eprintln!("before any cycle");
	eprintln!("{}\n", grid);

	for _ in 0..6 {
		grid.cycle();
	}
	eprintln!("after 6 cycles");
	eprintln!("{}", grid);

	println!(
		"number of cubes after {} cycles: {}",
		aoc_utils::output::highlight_soft(6),
		aoc_utils::output::highlight(grid.get_number_of_cubes())
	);
}

fn make_cycles_grid4(initial_grid: &[bool], width: usize, height: usize) {
	let mut grid = load_grid4(initial_grid, width, height);
	eprintln!("before any cycle");
	eprintln!("{}\n", grid);

	for _ in 0..6 {
		grid.cycle();
	}
	eprintln!("after 6 cycles");
	eprintln!("{}", grid);

	println!(
		"number of cubes after {} cycles: {}",
		aoc_utils::output::highlight_soft(6),
		aoc_utils::output::highlight(grid.get_number_of_cubes())
	);
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let (width, height, initial_grid) = load_initial_grid(lines)?;

	make_cycles_grid3(&initial_grid, width, height);
	make_cycles_grid4(&initial_grid, width, height);

	Ok(())
}
