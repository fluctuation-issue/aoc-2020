fn transform_subject_number(value: u64, subject_number: u64) -> u64 {
	(value * subject_number) % 20201227
}

fn generate_public_key(subject_number: u64, secret_loop_size: u64) -> u64 {
	let mut value = 1;
	for _ in 0..secret_loop_size {
		value = transform_subject_number(value, subject_number);
	}
	value
}

fn break_private_key(public_key: u64) -> u64 {
	let mut inner_loop_size = 0;
	let mut value = 1;
	while value != public_key {
		value = transform_subject_number(value, 7);
		inner_loop_size += 1;
	}
	inner_loop_size
}

fn main() -> aoc_utils::Result {
	let mut lines = aoc_utils::input::read_lines()?;
	let door_public_key = lines
		.next()
		.ok_or("could not load door public key")??
		.parse::<u64>()?;
	let card_public_key = lines
		.next()
		.ok_or("could not load card public key")??
		.parse::<u64>()?;

	let card_inner_loop_size = break_private_key(card_public_key);
	println!(
		"card inner loop size is {}",
		aoc_utils::output::highlight_soft(card_inner_loop_size)
	);
	let encryption_key = generate_public_key(door_public_key, card_inner_loop_size);
	println!("encryption key is: {}", aoc_utils::output::highlight(encryption_key));
	Ok(())
}
