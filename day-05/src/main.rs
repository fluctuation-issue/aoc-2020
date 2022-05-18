fn get_binary_encoded_number(input: &str, zero: char, one: char) -> u32 {
	input.chars().fold(0, |acc, current| {
		if current == zero {
			acc << 1
		} else if current == one {
			(acc << 1) + 1
		} else {
			panic!("wrong letter")
		}
	})
}

struct Seat {
	row: u32,
	column: u32,
}

impl Seat {
	fn id(&self) -> u32 {
		self.row * 8 + self.column
	}
}

fn find_missing_seat(seats: &[Seat]) -> u32 {
	let mut seats = seats.iter().collect::<Vec<_>>();
	seats.sort_by_key(|seat| seat.id());
	let mut previous_id = seats[0].id();
	for seat in &seats[1..] {
		if seat.id() > previous_id + 1 {
			return previous_id + 1;
		}
		previous_id = seat.id();
	}
	0
}

fn main() -> aoc_utils::Result {
	let mut seats = Vec::new();
	for line in aoc_utils::input::read_lines()? {
		let line = line?;
		let row = get_binary_encoded_number(&line[..7], 'F', 'B');
		let column = get_binary_encoded_number(&line[7..], 'L', 'R');
		let seat = Seat { row, column };

		seats.push(seat);
	}

	let highest_id = seats
		.iter()
		.map(|seat| seat.id())
		.max()
		.expect("could not find seat highest id");
	println!(
		"seat highest id: {}",
		aoc_utils::output::highlight(highest_id)
	);

	let my_seat_id = find_missing_seat(&seats);
	println!("my seat has id: {}", aoc_utils::output::highlight(my_seat_id));

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{get_binary_encoded_number, Seat};

	#[test]
	fn test_binary_encoded_number() {
		assert_eq!(get_binary_encoded_number("FBFBBFF", 'F', 'B'), 44);
		assert_eq!(get_binary_encoded_number("RLR", 'L', 'R'), 5);
	}

	#[test]
	fn test_seat_id() {
		let seat = Seat { row: 44, column: 5 };
		assert_eq!(seat.id(), 357);
	}
}
