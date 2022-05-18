use std::collections::HashSet;

#[derive(Copy, Clone)]
enum Instruction {
	Accumulate(i32),
	Jump(i32),
	NoOp(i32),
}

#[derive(Debug)]
enum ParseInstructionError {
	IdMissing,
	IdInvalid,
	ValueMissing,
	ParseValueInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseInstructionError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::IdMissing => write!(f, "id is missing"),
			Self::IdInvalid => write!(f, "id is invalid"),
			Self::ValueMissing => write!(f, "value is missing"),
			Self::ParseValueInt(parse_int_error) => {
				write!(f, "error parsing value int: {}", parse_int_error)
			}
		}
	}
}

impl std::str::FromStr for Instruction {
	type Err = ParseInstructionError;
	fn from_str(input: &str) -> Result<Self, Self::Err> {
		let mut components = input.split_whitespace();
		let instruction_id = components.next().ok_or(Self::Err::IdMissing)?;
		match instruction_id {
			"acc" => {
				let value = components
					.next()
					.ok_or(Self::Err::ValueMissing)?
					.parse::<i32>()
					.map_err(Self::Err::ParseValueInt)?;
				Ok(Self::Accumulate(value))
			}
			"jmp" => {
				let value = components
					.next()
					.ok_or(Self::Err::ValueMissing)?
					.parse::<i32>()
					.map_err(Self::Err::ParseValueInt)?;
				Ok(Self::Jump(value))
			}
			"nop" => {
				let value = components
					.next()
					.ok_or(Self::Err::ValueMissing)?
					.parse::<i32>()
					.map_err(Self::Err::ParseValueInt)?;
				Ok(Self::NoOp(value))
			}
			_ => Err(Self::Err::IdInvalid),
		}
	}
}

impl std::error::Error for ParseInstructionError {}

fn execute_instruction(
	instruction: &Instruction,
	instruction_pointer: &mut usize,
	accumulated: &mut i32,
) {
	match instruction {
		Instruction::Accumulate(value) => {
			*accumulated += value;
			*instruction_pointer += 1
		}
		Instruction::Jump(offset) => {
			if *offset < 0 {
				*instruction_pointer -= -offset as usize;
			} else {
				*instruction_pointer += *offset as usize;
			}
		}
		Instruction::NoOp(_) => *instruction_pointer += 1,
	}
}

fn identify_instructions_infinite_loop(instructions: &[Instruction]) -> Option<i32> {
	let mut accumulated = 0;
	let mut instruction_pointer = 0;
	let mut executed_instructions = HashSet::new();

	while instruction_pointer < instructions.len() {
		if executed_instructions.contains(&instruction_pointer) {
			return Some(accumulated);
		}
		let current_instruction = &instructions[instruction_pointer];
		executed_instructions.insert(instruction_pointer);
		execute_instruction(
			current_instruction,
			&mut instruction_pointer,
			&mut accumulated,
		);
	}
	None
}

fn execute_program(instructions: &[Instruction]) -> i32 {
	let mut accumulated = 0;
	let mut instruction_pointer = 0;

	while instruction_pointer < instructions.len() {
		let current_instruction = &instructions[instruction_pointer];
		execute_instruction(
			current_instruction,
			&mut instruction_pointer,
			&mut accumulated,
		);
	}
	accumulated
}

fn fix_program(instructions: &[Instruction]) -> i32 {
	let mut instructions: Vec<Instruction> = instructions.iter().copied().collect();
	for i in 0..instructions.len() {
		let previous_instruction = instructions[i];
		match instructions[i] {
			Instruction::Jump(offset) => {
				instructions[i] = Instruction::NoOp(offset);
			}
			Instruction::NoOp(value) => {
				if value == 0 {
					continue;
				}
				instructions[i] = Instruction::Jump(value);
			}
			Instruction::Accumulate(_) => continue,
		}

		if identify_instructions_infinite_loop(&instructions).is_none() {
			return execute_program(&instructions);
		}

		instructions[i] = previous_instruction;
	}
	panic!("did not fix program");
}

fn main() -> aoc_utils::Result {
	let instructions: Vec<Instruction> =
		aoc_utils::parse::try_load_lines(aoc_utils::input::read_lines()?)?;
	let accumulated = identify_instructions_infinite_loop(&instructions).unwrap();
	println!(
		"just before starting the loop, accumulated is: {}",
		aoc_utils::output::highlight(accumulated)
	);

	let accumulated_after_fixing_program = fix_program(&instructions);
	println!(
		"accumulated after fixing program: {}",
		aoc_utils::output::highlight(accumulated_after_fixing_program)
	);
	Ok(())
}
