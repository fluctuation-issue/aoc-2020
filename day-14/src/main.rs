use std::collections::HashMap;

#[derive(Default, Copy, Clone)]
struct Mask {
	zeros_mask: u64,
	ones_mask: u64,
}

impl Mask {
	fn is_one_at_bit_position(&self, bit: usize) -> bool {
		((self.ones_mask >> bit) & 1) == 1
	}

	fn is_zero_at_bit_position(&self, bit: usize) -> bool {
		((self.zeros_mask >> bit) & 1) == 1
	}

	fn x_mask(&self) -> u64 {
		let truncate_mask = (1 << 36) - 1;
		(truncate_mask & !self.zeros_mask) & !self.ones_mask
	}
}

impl std::fmt::Display for Mask {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		for bit_position in (0..36).rev() {
			write!(
				f,
				"{}",
				if self.is_one_at_bit_position(bit_position) {
					'1'
				} else if self.is_zero_at_bit_position(bit_position) {
					'0'
				} else {
					'X'
				}
			)?;
		}
		Ok(())
	}
}

#[derive(Debug)]
enum ParseMaskError {
	InvalidLength { found: usize, expected: usize },
	InvalidCharacter(char),
}

impl std::fmt::Display for ParseMaskError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::InvalidLength { found, expected } => {
				write!(f, "found {} characters when expecting {}", found, expected)
			}
			Self::InvalidCharacter(invalid_character) => {
				write!(f, "found invalid character `{}`", invalid_character)
			}
		}
	}
}

impl std::error::Error for ParseMaskError {}

impl std::str::FromStr for Mask {
	type Err = ParseMaskError;
	fn from_str(input: &str) -> Result<Self, Self::Err> {
		if input.len() != 36 {
			return Err(Self::Err::InvalidLength {
				found: input.len(),
				expected: 36,
			});
		}
		if let Some(invalid_character) = input
			.chars()
			.find(|character| !['0', '1', 'X'].contains(character))
		{
			return Err(Self::Err::InvalidCharacter(invalid_character));
		}
		let (zeros_mask, ones_mask) =
			input
				.chars()
				.rev()
				.enumerate()
				.fold(
					(0, 0),
					|acc, (bit_index, current_character)| match current_character {
						'1' => (acc.0, acc.1 | (1 << bit_index)),
						'0' => (acc.0 | (1 << bit_index), acc.1),
						'X' => acc,
						_ => unreachable!(),
					},
				);
		Ok(Self {
			zeros_mask,
			ones_mask,
		})
	}
}

#[derive(Clone)]
enum Instruction {
	SetMask(Mask),
	SetMemory { address: u64, value: u64 },
}

#[derive(Debug)]
enum ParseInstructionError {
	ParseMask(ParseMaskError),
	LhsMissing,
	RhsMissing,
	UnknownLhs(String),
	InvalidAddressPrefix,
	InvalidAddressSuffix,
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseInstructionError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::ParseMask(parse_mask_error) => {
				write!(f, "parse mask error: {}", parse_mask_error)
			}
			Self::LhsMissing => write!(f, "lhs is missing"),
			Self::RhsMissing => write!(f, "rhs is missing"),
			Self::UnknownLhs(lhs) => write!(f, "lhs `{}̀` is not known", lhs),
			Self::InvalidAddressPrefix => write!(f, "invalid address prefix"),
			Self::InvalidAddressSuffix => write!(f, "invalid address suffix"),
			Self::ParseInt(parse_int_error) => write!(f, "parse int error: {}", parse_int_error),
		}
	}
}

impl std::error::Error for ParseInstructionError {}

impl std::str::FromStr for Instruction {
	type Err = ParseInstructionError;
	fn from_str(input: &str) -> Result<Self, Self::Err> {
		let mut components = input.split('=');
		let lhs = components.next().ok_or(Self::Err::LhsMissing)?.trim();
		let rhs = components.next().ok_or(Self::Err::RhsMissing)?.trim();

		match lhs {
			"mask" => {
				let mask = Mask::from_str(rhs).map_err(Self::Err::ParseMask)?;
				Ok(Self::SetMask(mask))
			}
			_ if lhs.starts_with("mem") => {
				let lhs = lhs.strip_prefix("mem").unwrap();
				let address = lhs
					.strip_prefix('[')
					.ok_or(Self::Err::InvalidAddressPrefix)?
					.strip_suffix(']')
					.ok_or(Self::Err::InvalidAddressSuffix)?
					.parse::<u64>()
					.map_err(Self::Err::ParseInt)?;
				let value = rhs.parse::<u64>().map_err(Self::Err::ParseInt)?;
				Ok(Self::SetMemory { address, value })
			}
			_ => Err(Self::Err::UnknownLhs(String::from(lhs))),
		}
	}
}

fn overwrite_value_using_mask(value: u64, mask: &Mask) -> u64 {
	let truncate_mask = (1 << 36) - 1;
	let result = value & truncate_mask;
	(result | mask.ones_mask) & (truncate_mask & !mask.zeros_mask)
}

fn execute_instructions_ferry_v1(instructions: &[Instruction]) -> u64 {
	let mut mask = Mask::default();
	let mut memory = HashMap::new();

	for instruction in instructions {
		match instruction {
			Instruction::SetMask(new_mask) => mask = *new_mask,
			Instruction::SetMemory { address, value } => {
				let new_value = overwrite_value_using_mask(*value, &mask);
				memory.insert(address, new_value);
			}
		}
	}
	memory.values().sum::<u64>()
}

fn get_addresses_using_mask(value: u64, mask: &Mask) -> Vec<u64> {
	let x_mask = mask.x_mask();
	let truncate_mask = (1 << 36) - 1;
	let mut base_value = value | mask.ones_mask;
	// force all floating bits to be zeros
	base_value &= truncate_mask & !x_mask;

	let mut result = vec![base_value];

	for bit_position in 0..36 {
		let is_floating_bit = (x_mask >> bit_position) & 1 == 1;
		if is_floating_bit {
			let new_values = result
				.iter()
				.copied()
				.map(|value| value | 1 << bit_position)
				.collect::<Vec<_>>();
			result.extend(new_values);
		}
	}

	result
}

fn execute_instructions_ferry_v2(instructions: &[Instruction]) -> u64 {
	let mut mask = Mask::default();
	let mut memory = HashMap::new();

	for instruction in instructions {
		match instruction {
			Instruction::SetMask(new_mask) => mask = *new_mask,
			Instruction::SetMemory { address, value } => {
				for address in get_addresses_using_mask(*address, &mask) {
					memory.insert(address, *value);
				}
			}
		}
	}
	memory.values().sum::<u64>()
}

fn main() -> aoc_utils::Result {
	let instructions: Vec<Instruction> =
		aoc_utils::parse::try_load_lines(aoc_utils::input::read_lines()?)?;

	let memory_values_sum = execute_instructions_ferry_v1(&instructions);
	println!(
		"sum of all values in memory: {}",
		aoc_utils::output::highlight(memory_values_sum)
	);
	let memory_values_sum = execute_instructions_ferry_v2(&instructions);
	println!(
		"sum of all values in memory after executing version 2: {}",
		aoc_utils::output::highlight(memory_values_sum)
	);

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::{Mask, get_addresses_using_mask};
	use std::str::FromStr;

	#[test]
	fn test_mask_display() {
		let mask = Mask {
			zeros_mask: 0b0001101,
			ones_mask: 0b1000010,
		};
		assert_eq!(mask.to_string(), "XXXXXXXXXXXXXXXXXXXXXXXXXXXXX1XX0010");
	}

	#[test]
	fn test_mask_from_str() {
		let mask = Mask::from_str("00X1011010111X01X1X010X01X1111X11100").unwrap();
		assert_eq!(
			mask.to_string().as_str(),
			"00X1011010111X01X1X010X01X1111X11100"
		);
	}

	#[test]
	fn test_get_addresses_using_mask() {
		let mask = Mask::from_str("000000000000000000000000000000X1001X").unwrap();
		assert_eq!(get_addresses_using_mask(42, &mask), vec![26, 27, 58, 59]);
	}
}
