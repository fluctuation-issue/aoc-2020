struct PasswordEntry {
	up: usize,
	down: usize,
	letter: char,
	password: String,
}

#[derive(Debug)]
enum ParsePasswordEntryError {
	RangeMissing,
	UpBoundMissing,
	DownBoundMissing,
	UpInt(std::num::ParseIntError),
	DownInt(std::num::ParseIntError),
	LetterMissing,
	PasswordMissing,
}

impl std::fmt::Display for ParsePasswordEntryError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::RangeMissing => write!(f, "range is missing"),
			Self::UpBoundMissing => write!(f, "up bound is missing"),
			Self::DownBoundMissing => write!(f, "downbound is missing"),
			Self::UpInt(up_int_error) => write!(f, "error parsing up int: {}", up_int_error),
			Self::DownInt(down_int_error) => {
				write!(f, "error parsing down int: {}", down_int_error)
			}
			Self::LetterMissing => write!(f, "letter is missing"),
			Self::PasswordMissing => write!(f, "password is missing"),
		}
	}
}

impl std::error::Error for ParsePasswordEntryError {}

impl PasswordEntry {
	fn matches_first_policy(&self) -> bool {
		password_has_letter_count_in_range(&(self.down..=self.up), &self.password, self.letter)
	}

	fn matches_second_policy(&self) -> bool {
		(self.password.chars().nth(self.down - 1) == Some(self.letter))
			^ (self.password.chars().nth(self.up - 1) == Some(self.letter))
	}
}

impl std::str::FromStr for PasswordEntry {
	type Err = ParsePasswordEntryError;
	fn from_str(string: &str) -> Result<Self, Self::Err> {
		let mut components = string.split_whitespace();
		let range = components.next().ok_or(Self::Err::RangeMissing)?;
		let mut range_components = range.split('-');
		let down = range_components
			.next()
			.ok_or(Self::Err::DownBoundMissing)?
			.parse::<usize>()
			.map_err(Self::Err::DownInt)?;
		let up = range_components
			.next()
			.ok_or(Self::Err::UpBoundMissing)?
			.parse::<usize>()
			.map_err(Self::Err::UpInt)?;
		let letter = components
			.next()
			.ok_or(Self::Err::LetterMissing)?
			.strip_suffix(':')
			.ok_or(Self::Err::LetterMissing)?;
		let letter = letter.chars().next().ok_or(Self::Err::LetterMissing)?;
		let password = String::from(components.next().ok_or(Self::Err::PasswordMissing)?);
		Ok(Self {
			up,
			down,
			letter,
			password,
		})
	}
}

fn password_has_letter_count_in_range(
	range: &std::ops::RangeInclusive<usize>,
	password: &str,
	letter: char,
) -> bool {
	let letter_occurrences = password
		.chars()
		.filter(|character| character == &letter)
		.count();
	range.contains(&letter_occurrences)
}

fn main() -> aoc_utils::Result {
	let password_entries: Vec<PasswordEntry> =
		aoc_utils::parse::try_load_lines(aoc_utils::input::read_lines()?)?;
	let (passwords_matching, passwords_matching_second_policy) =
		password_entries.into_iter().fold((0, 0), |acc, current| {
			(
				acc.0 + if current.matches_first_policy() { 1 } else { 0 },
				acc.1
					+ if current.matches_second_policy() {
						1
					} else {
						0
					},
			)
		});
	println!(
		"{} passwords matching",
		aoc_utils::output::highlight(passwords_matching)
	);
	println!(
		"{} passwords matching the second policy",
		aoc_utils::output::highlight(passwords_matching_second_policy)
	);
	Ok(())
}
