use std::io::Write;

fn crab_move(min_cup: usize, max_cup: usize, cups: &mut Vec<usize>, current_cup: &mut usize) {
	let current_cup_position = cups.iter().position(|cup| *cup == *current_cup).unwrap();
	let picked_up_cups = pick_up_cups(cups, current_cup_position);
	let destination_cup = select_destination_cup(min_cup, max_cup, &picked_up_cups, *current_cup);
	let destination_cup_position = cups.iter().position(|cup| *cup == destination_cup).unwrap();
	cups.splice(
		destination_cup_position + 1..destination_cup_position + 1,
		picked_up_cups,
	);

	let current_cup_position = cups.iter().position(|cup| *cup == *current_cup).unwrap();
	let new_cup_position = (current_cup_position + 1) % cups.len();
	*current_cup = cups[new_cup_position];
}

fn pick_up_cups(cups: &mut Vec<usize>, current_cup_position: usize) -> Vec<usize> {
	let cup_indices_to_pick = (1..=3)
		.map(|offset| (current_cup_position + offset) % cups.len());
	let mut picked_up_cups = cup_indices_to_pick
		.enumerate()
		.into_iter()
		.collect::<Vec<_>>();
	picked_up_cups.sort_by_key(|(_, cup_position)| *cup_position);
	let mut picked_up_cups = picked_up_cups
		.into_iter()
		.rev()
		.map(|(index, cup_position)| (index, cups.remove(cup_position)))
		.collect::<Vec<_>>();
	picked_up_cups.sort_by_key(|(index, _)| *index);

	picked_up_cups.into_iter().map(|(_, cup)| cup).collect()
}

fn select_destination_cup(
	min_cup: usize,
	max_cup: usize,
	picked_up_cups: &[usize],
	current_cup_label: usize,
) -> usize {
	let mut destination_cup = decrement_cup(min_cup, max_cup, current_cup_label);
	while picked_up_cups.contains(&destination_cup) {
		destination_cup = decrement_cup(min_cup, max_cup, destination_cup)
	}
	destination_cup
}

fn get_cups_clockwise_from(cups: &[usize], target: usize) -> Vec<usize> {
	let position = cups.iter().position(|cup| *cup == target).unwrap();
	let mut result = Vec::new();
	result.extend(cups[position + 1..].iter().copied());
	result.extend(cups[..position].iter().copied());
	result
}

fn get_cups_from_circle_label(circle_label: &str) -> Vec<usize> {
	circle_label
		.chars()
		.filter_map(|circle| circle.to_digit(10).map(|digit| digit as usize))
		.collect()
}

fn find_cups_clockwise_from_1(circle_label: &str) -> String {
	let mut cups = get_cups_from_circle_label(circle_label);
	let highest_cup_label = *cups.iter().max().unwrap();
	let lowest_cup_label = *cups.iter().min().unwrap();
	let mut current_cup = cups[0];

	for _ in 0..100 {
		crab_move(
			lowest_cup_label,
			highest_cup_label,
			&mut cups,
			&mut current_cup,
		);
	}

	get_cups_clockwise_from(&cups, 1)
		.into_iter()
		.map(|digit| char::from_digit(digit as u32, 10).unwrap())
		.collect()
}

fn decrement_cup(min_cup: usize, max_cup: usize, current_cup: usize) -> usize {
	let new_cup = current_cup - 1;
	if new_cup < min_cup {
		max_cup
	} else {
		new_cup
	}
}

fn perform_crab_move_updating_circle(
	circle: &mut Vec<usize>,
	min_cup: usize,
	max_cup: usize,
	tail: &mut usize,
) {
	assert_eq!(circle[*tail], 0);

	let current_cup = circle[0];
	let mut picked_up_cups = [0usize; 3];
	let mut cup_label = current_cup;
	for picked_up_cup in picked_up_cups.iter_mut() {
		cup_label = circle[cup_label];
		*picked_up_cup = cup_label;
	}
	circle[current_cup] = circle[cup_label];

	let selection = select_destination_cup(min_cup, max_cup, &picked_up_cups, current_cup);
	let next = circle[selection];
	circle[selection] = picked_up_cups[0];
	circle[picked_up_cups[2]] = next;

	if next == 0 {
		*tail = picked_up_cups[2];
	}

	circle[0] = circle[current_cup];
	circle[*tail] = current_cup;
	*tail = current_cup;
	circle[current_cup] = 0;
}

fn perform_crab_moves(circle_label: &str, steps_count: usize, cups_count: usize) -> Vec<usize> {
	let mut circle = vec![0; cups_count + 1];

	let cups = get_cups_from_circle_label(circle_label);
	let min_cup = cups.iter().copied().min().unwrap();
	let highest_cup_label = cups.iter().copied().max().unwrap();
	for labels in std::iter::once(0)
		.chain(cups.into_iter())
		.chain(highest_cup_label + 1..=cups_count)
		.chain(std::iter::once(0))
		.collect::<Vec<usize>>()
		.windows(2)
	{
		let (previous, next) = (labels[0], labels[1]);
		circle[previous] = next;
	}

	let mut stdout = std::io::stdout();

	let mut tail = circle.iter().position(|label| *label == 0).unwrap();
	for step in 0..steps_count {
		if step % 1_000 == 0 {
			print!("\x1b[1K\x1b[1Gstep: {}", step);
			stdout.flush().unwrap();
		}
		perform_crab_move_updating_circle(&mut circle, min_cup, cups_count, &mut tail);
	}
	circle
}

fn main() -> aoc_utils::Result {
	let circle_label = aoc_utils::input::try_read_single_line()?;
	let cups_clockwise_from_1 = find_cups_clockwise_from_1(&circle_label);
	println!(
		"cups clockwise from {}: {}",
		aoc_utils::output::highlight_soft(1),
		aoc_utils::output::highlight(cups_clockwise_from_1)
	);

	let circle = perform_crab_moves(&circle_label, 10_000_000, 1_000_000);
	//let circle = perform_crab_moves(&circle_label, 9, circle_label.len());
	let after_1 = circle[1];
	let after_after_1 = circle[after_1];
	println!(
		"labels ending after 1: {} * {} = {}",
		aoc_utils::output::highlight_soft(after_1),
		aoc_utils::output::highlight_soft(after_after_1),
		aoc_utils::output::highlight(after_1 * after_after_1)
	);

	Ok(())
}
