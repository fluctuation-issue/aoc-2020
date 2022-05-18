fn get_number_of_paths(adapters: &[u32]) -> usize {
	let mut number_of_paths = vec![0; adapters.len()];
	*number_of_paths.last_mut().unwrap() = 1;
	for path_index in (0..number_of_paths.len() - 1).rev() {
		let mut other_index = path_index + 1;
		while other_index < adapters.len() && adapters[other_index] - adapters[path_index] < 4 {
			number_of_paths[path_index] += number_of_paths[other_index];
			other_index += 1;
		}
	}
	number_of_paths[0]
}

fn setup_adapters(mut adapters: Vec<u32>) -> Vec<u32> {
	adapters.sort_unstable();
	adapters.insert(0, 0);
	adapters.push(adapters.last().unwrap() + 3);
	adapters
}

fn parse_adpaters(lines: aoc_utils::input::Lines) -> aoc_utils::Result<Vec<u32>> {
	lines
		.map(|line| Ok(line?.parse::<u32>()?))
		.collect::<aoc_utils::Result<Vec<u32>>>()
		.map(setup_adapters)
}

fn main() -> aoc_utils::Result {
	let adapters = parse_adpaters(aoc_utils::input::read_lines()?)?;

	let (one_jolt_differences_count, three_jolt_differences_count) =
		adapters.windows(2).fold((0, 0), |acc, current_window| {
			let jolt_difference = current_window[1] - current_window[0];
			(
				acc.0 + if jolt_difference == 1 { 1 } else { 0 },
				acc.1 + if jolt_difference == 3 { 1 } else { 0 },
			)
		});
	println!(
		"number of differences of 1 jolt {} * number of differences of three jolts {} = {}",
		aoc_utils::output::highlight_soft(one_jolt_differences_count),
		aoc_utils::output::highlight_soft(three_jolt_differences_count),
		aoc_utils::output::highlight(one_jolt_differences_count * three_jolt_differences_count)
	);

	let number_of_paths = get_number_of_paths(&adapters);
	println!(
		"number of paths: {}",
		aoc_utils::output::highlight(number_of_paths)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{get_number_of_paths, parse_adpaters};

	#[test]
	fn test_get_number_of_paths() {
		fn test_example(version: u32, expected: usize) {
			aoc_utils::test::assert_solution_from_example(
				|line| Ok(get_number_of_paths(&parse_adpaters(line)?)),
				aoc_utils::test::ExampleInputFilePath::Version(version),
				expected,
			)
			.expect(&format!("could not run example {} for part 2", version));
		}

		test_example(1, 8);
		test_example(2, 19_208);
	}
}
