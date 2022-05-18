use combinatorics::combinations;
use partial_sums::PartialSums;

fn is_valid_xmas_next_number(previous: &[u64], next: u64) -> bool {
	combinations(previous, 2).any(|numbers| numbers.iter().copied().sum::<u64>() == next)
}

fn parse_numbers(lines: aoc_utils::input::Lines) -> aoc_utils::Result<Vec<u64>> {
	lines.map(|line| Ok(line?.parse::<u64>()?)).collect()
}

fn find_first_xmas_invalid_number(numbers: &[u64], preamble_size: usize) -> u64 {
	assert!(preamble_size < numbers.len());
	for window in numbers.windows(preamble_size + 1) {
		let number_to_check = window[preamble_size];
		let previous_numbers = &window[..preamble_size];
		if !is_valid_xmas_next_number(previous_numbers, number_to_check) {
			return number_to_check;
		}
	}
	0
}

fn find_xmas_encryption_weakness(numbers: &[u64], first_invalid_number: u64) -> u64 {
	let partial_sums = PartialSums::new(numbers);
	for i in 0..numbers.len() {
		for j in i..numbers.len() {
			if partial_sums.get_partial_sum(i, j) == first_invalid_number {
				let min = numbers[i..=j].iter().min().unwrap();
				let max = numbers[i..=j].iter().max().unwrap();
				return min + max;
			}
		}
	}
	panic!("did not find weakness")
}

fn main() -> aoc_utils::Result {
	let numbers = parse_numbers(aoc_utils::input::read_lines()?)?;
	let first_invalid_number = find_first_xmas_invalid_number(&numbers, 25);
	println!(
		"first invalid number: {}",
		aoc_utils::output::highlight(first_invalid_number)
	);

	let xmas_encryption_weakness = find_xmas_encryption_weakness(&numbers, first_invalid_number);
	println!(
		"xmas encryption weakness: {}",
		aoc_utils::output::highlight(xmas_encryption_weakness)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{
		find_first_xmas_invalid_number, find_xmas_encryption_weakness, is_valid_xmas_next_number,
		parse_numbers,
	};

	#[test]
	fn test_is_valid_next_number() {
		assert!(is_valid_xmas_next_number(
			&[
				1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
				24, 25
			],
			26
		));
		assert!(is_valid_xmas_next_number(
			&[
				1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
				24, 25
			],
			49
		));
		assert!(!is_valid_xmas_next_number(
			&[
				1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
				24, 25
			],
			50
		));
		assert!(!is_valid_xmas_next_number(
			&[
				1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
				24, 25
			],
			100
		));
	}

	#[test]
	fn test_find_first_xmas_invalid_number() {
		aoc_utils::test::assert_solution_from_example(
			|lines| Ok(find_first_xmas_invalid_number(&parse_numbers(lines)?, 5)),
			aoc_utils::test::ExampleInputFilePath::Default,
			127,
		)
		.expect("could not run example 1");
	}

	#[test]
	fn test_find_xmas_encryption_weakness() {
		aoc_utils::test::assert_solution_from_example(
			|lines| {
				let numbers = parse_numbers(lines)?;
				let first_invalid_number = find_first_xmas_invalid_number(&numbers, 5);
				Ok(find_xmas_encryption_weakness(
					&numbers,
					first_invalid_number,
				))
			},
			aoc_utils::test::ExampleInputFilePath::Default,
			62,
		)
		.expect("could not run example 1");
	}
}
