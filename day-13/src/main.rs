struct Bus {
	id: u32,
	offset: u32,
}

impl Bus {
	fn interval(&self) -> u32 {
		self.id
	}
}

fn extended_euclidean_algorithm(a: i64, b: i64) -> (i64, i64, i64) {
	fn update_with_quotient(old: &mut i64, new: &mut i64, quotient: i64) {
		let buffer = *new;
		*new = *old - quotient * *new;
		*old = buffer;
	}

	let (mut old_r, mut r) = (a, b);
	let (mut old_s, mut s) = (1, 0);
	let (mut old_t, mut t) = (0, 1);

	while r != 0 {
		let quotient = old_r / r;
		update_with_quotient(&mut old_r, &mut r, quotient);
		update_with_quotient(&mut old_s, &mut s, quotient);
		update_with_quotient(&mut old_t, &mut t, quotient);
	}

	(old_r, old_s, old_t)
}

fn modinv(a: i64, m: i64) -> Option<i64> {
	let (gcd, inv, _) = extended_euclidean_algorithm(a, m);
	if gcd == 1 {
		Some(abs_modulus(inv, m))
	} else {
		None
	}
}

fn abs_modulus(a: i64, m: i64) -> i64 {
	((a % m) + m) % m
}

fn find_contest_earliest_timestamp(buses: &[Bus]) -> i64 {
	/*
	 * Searching for T such that:
	 * T = (Bus.id<0> - Bus.offset<0>) % Bus.id<0> mod Bus.id<0>
	 * T = (Bus.id<n> - Bus.offset<n>) % Bus.id<n> mod Bus.id<n>
	 */
	let n = buses.iter().map(|bus| bus.id as i64).product::<i64>();
	let mut x = 0;
	for bus in buses {
		let ni = bus.id as i64;
		let not_ni = n / ni;
		let e = modinv(not_ni, ni).unwrap() * not_ni;
		x += e * ((3 * bus.id as i64 - bus.offset as i64) % bus.id as i64);
	}
	x %= n;
	x
}

fn main() -> aoc_utils::Result {
	let mut lines = aoc_utils::input::read_lines()?;
	let earliest_departure = lines
		.next()
		.ok_or("could not read earliest_departure")??
		.parse::<u32>()?;
	let buses = lines
		.next()
		.ok_or("could not get buses")??
		.split(',')
		.enumerate()
		.filter_map(|(index, id_string)| {
			if id_string == "x" {
				None
			} else {
				Some(id_string.parse::<u32>().map(|id| Bus {
					id,
					offset: index as u32,
				}))
			}
		})
		.collect::<Result<Vec<Bus>, std::num::ParseIntError>>()?;

	let (minimum_wait_time, min_bus_id) = buses
		.iter()
		.map(|bus| {
			(
				bus.interval() - (earliest_departure % bus.interval()) % bus.interval(),
				bus.id,
			)
		})
		.min_by_key(|(wait_time, _)| *wait_time)
		.unwrap();
	println!(
		"minimum wait time {} * minimum bus id {} = {}",
		aoc_utils::output::highlight_soft(minimum_wait_time),
		aoc_utils::output::highlight_soft(min_bus_id),
		aoc_utils::output::highlight(minimum_wait_time * min_bus_id),
	);

	let contest_earliest_timestamp = find_contest_earliest_timestamp(&buses);
	println!(
		"contest earliest timestamp: {}",
		aoc_utils::output::highlight(contest_earliest_timestamp)
	);

	Ok(())
}
