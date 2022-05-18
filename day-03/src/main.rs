fn count_trees_encountered<S: AsRef<str>>(tree_rows: &[S], slope: (usize, usize)) -> usize {
	let mut coordinates = (0, 0);
	let mut trees = 0;
	while coordinates.1 < tree_rows.len() {
		let tree_row = tree_rows[coordinates.1].as_ref();
		trees += if tree_row.chars().nth(coordinates.0) == Some('#') {
			1
		} else {
			0
		};
		coordinates.0 = (coordinates.0 + slope.0) % tree_row.len();
		coordinates.1 += slope.1;
	}
	trees
}

fn main() -> aoc_utils::Result {
	let tree_rows = aoc_utils::input::read_lines_to_vec()?;
	let trees = count_trees_encountered(&tree_rows, (3, 1));
	println!("encountered {} trees", aoc_utils::output::highlight(trees));

	let product = [(1, 1), (3, 1), (5, 1), (7, 1), (1, 2)]
		.iter()
		.map(|slope| count_trees_encountered(&tree_rows, *slope))
		.product::<usize>();
	println!("product of trees encountered for slopes is: {}", aoc_utils::output::highlight(product));
	Ok(())
}
