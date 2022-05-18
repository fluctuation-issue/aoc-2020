use combinatorics::combinations;

fn find_combinations_product_whose_sum_is(
	items: &[u32],
	number_of_items_in_combination: usize,
	target_sum: u32,
) -> u32 {
	combinations(items, number_of_items_in_combination)
		.find_map(|combination| {
			if combination.iter().copied().sum::<u32>() == target_sum {
				Some(combination.into_iter().product::<u32>())
			} else {
				None
			}
		})
		.expect("product could not be find")
}

fn main() -> aoc_utils::Result {
	let entries = aoc_utils::input::read_lines()?
		.map(|line| Ok(line?.parse::<u32>()?))
		.collect::<aoc_utils::Result<Vec<u32>>>()?;

	println!(
		"product of two entries adding up to {} is: {}",
		aoc_utils::output::highlight_soft(2020),
		aoc_utils::output::highlight(find_combinations_product_whose_sum_is(&entries, 2, 2020))
	);

	println!(
		"product of two entries adding up to {} is: {}",
		aoc_utils::output::highlight_soft(2020),
		aoc_utils::output::highlight(find_combinations_product_whose_sum_is(&entries, 3, 2020))
	);

	Ok(())
}
