use std::collections::HashMap;

fn get_nth_number_spoken(start_numbers: &[u32], n: usize) -> u32 {
	let mut last_spoken_number = *start_numbers.last().expect("need at least one number");
	let mut spoken_numbers = start_numbers
		.iter()
		.copied()
		.enumerate()
		.map(|(turn_index, number)| (number, (None, turn_index)))
		.collect::<HashMap<u32, (Option<usize>, usize)>>();
	let mut turn_index = spoken_numbers.len() - 1;

	while turn_index < n {
		turn_index += 1;
		let last_spoken_at_turn = spoken_numbers.get(&last_spoken_number);
		let to_speek = match last_spoken_at_turn
			.and_then(|(first, second)| first.as_ref().map(|first| (first, second)))
		{
			Some((first, second)) => second - first,
			None => 0,
		} as u32;
		last_spoken_number = to_speek;
		match spoken_numbers.remove(&to_speek) {
			Some((_, second)) => {
				spoken_numbers.insert(to_speek, (Some(second), turn_index));
			}
			None => {
				spoken_numbers.insert(to_speek, (None, turn_index));
			}
		}
	}
	last_spoken_number
}

fn main() -> aoc_utils::Result {
	let start_numbers = aoc_utils::parse::get_non_empty_splitted_trimmed(
		&aoc_utils::input::try_read_single_line()?,
		",",
	)
	.map(|component| component.parse::<u32>())
	.collect::<Result<Vec<u32>, std::num::ParseIntError>>()?;

	println!(
		"the {}th spoken number is: {}",
		aoc_utils::output::highlight_soft(2020),
		aoc_utils::output::highlight(get_nth_number_spoken(&start_numbers, 2019))
	);

	println!(
		"the {}th spoken number is: {}",
		aoc_utils::output::highlight_soft(30000000),
		aoc_utils::output::highlight(get_nth_number_spoken(&start_numbers, 29999999))
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::get_nth_number_spoken;

	#[test]
	fn test_nth_number_spoken() {
		assert_eq!(get_nth_number_spoken(&[0, 3, 6], 3), 0);
		assert_eq!(get_nth_number_spoken(&[0, 3, 6], 4), 3);
		assert_eq!(get_nth_number_spoken(&[0, 3, 6], 5), 3);
		assert_eq!(get_nth_number_spoken(&[0, 3, 6], 6), 1);
		assert_eq!(get_nth_number_spoken(&[0, 3, 6], 7), 0);
		assert_eq!(get_nth_number_spoken(&[0, 3, 6], 8), 4);
		assert_eq!(get_nth_number_spoken(&[0, 3, 6], 9), 0);
		assert_eq!(get_nth_number_spoken(&[0, 3, 6], 2019), 436);

		assert_eq!(get_nth_number_spoken(&[1, 3, 2], 2019), 1);

		assert_eq!(get_nth_number_spoken(&[2, 1, 3], 2019), 10);

		assert_eq!(get_nth_number_spoken(&[1, 2, 3], 2019), 27);

		assert_eq!(get_nth_number_spoken(&[2, 3, 1], 2019), 78);

		assert_eq!(get_nth_number_spoken(&[3, 2, 1], 2019), 438);

		assert_eq!(get_nth_number_spoken(&[3, 1, 2], 2019), 1836);
	}
}
