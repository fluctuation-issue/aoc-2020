use std::str::FromStr;

struct Operation {
	lhs: Expression,
	rhs_members: Vec<(Operator, Expression)>,
}

impl std::fmt::Display for Operation {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}", self.lhs)?;
		for (operator, expression) in &self.rhs_members {
			write!(
				f,
				" {} {}",
				match operator {
					Operator::Add => '+',
					Operator::Multiply => '*',
				},
				expression
			)?;
		}
		Ok(())
	}
}

impl Operation {
	fn execute(&self) -> u64 {
		self.rhs_members.iter().fold(
			self.lhs.execute(),
			|acc, (current_operator, current_expression)| match current_operator {
				Operator::Add => acc + current_expression.execute(),
				Operator::Multiply => acc * current_expression.execute(),
			},
		)
	}

	fn execute_addition_before_multiplication(&self) -> u64 {
		let (mut operators, members): (Vec<Operator>, Vec<u64>) =
			self.rhs_members
				.iter()
				.fold((vec![], vec![]), |mut acc, current| {
					acc.0.push(current.0);
					acc.1
						.push(current.1.execute_addition_before_multiplication());
					acc
				});
		let mut values = std::iter::once(self.lhs.execute_addition_before_multiplication())
			.chain(members)
			.collect::<Vec<u64>>();

		while let Some(addition_position) = operators
			.iter()
			.position(|operator| matches!(operator, Operator::Add))
		{
			values[addition_position] += values.remove(addition_position + 1);
			operators.remove(addition_position);
		}
		values.into_iter().product::<u64>()
	}
}

impl std::fmt::Display for Expression {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Constant(value) => write!(f, "{}", value),
			Self::Operation(operation) => write!(f, "({})", operation),
		}
	}
}

impl Expression {
	fn execute(&self) -> u64 {
		match self {
			Self::Constant(value) => *value,
			Self::Operation(operation) => operation.execute(),
		}
	}

	fn execute_addition_before_multiplication(&self) -> u64 {
		match self {
			Self::Constant(value) => *value,
			Self::Operation(operation) => operation.execute_addition_before_multiplication(),
		}
	}
}

impl std::str::FromStr for Operation {
	type Err = ();
	fn from_str(input: &str) -> Result<Self, Self::Err> {
		let input = input.trim();
		let mut expression_strings = vec![String::from("")];
		let mut operators: Vec<Operator> = vec![];

		let mut current_expression_index = 0;
		let mut parenthesis_counter = 0;
		for character in input.chars() {
			match character {
				'(' => {
					parenthesis_counter += 1;
					expression_strings[current_expression_index].push(character);
				}
				')' => {
					parenthesis_counter -= 1;
					expression_strings[current_expression_index].push(character);
				}
				'*' | '+' => {
					let is_inside_parenthesis = parenthesis_counter > 0;
					if !is_inside_parenthesis {
						let operator = if character == '+' {
							Operator::Add
						} else {
							Operator::Multiply
						};
						operators.push(operator);
						expression_strings.push(String::new());
						current_expression_index += 1;
					} else {
						expression_strings[current_expression_index].push(character);
					}
				}
				_ => {
					expression_strings[current_expression_index].push(character);
				}
			}
		}

		assert!(expression_strings.len() == operators.len() + 1);
		let lhs = Expression::from_str(&expression_strings.remove(0)).unwrap();
		let rhs_members = operators
			.into_iter()
			.zip(expression_strings)
			.map(|(operator, expression_string)| {
				(operator, Expression::from_str(&expression_string).unwrap())
			})
			.collect();
		Ok(Self { lhs, rhs_members })
	}
}

enum Expression {
	Constant(u64),
	Operation(Box<Operation>),
}

impl std::str::FromStr for Expression {
	type Err = ();
	fn from_str(input: &str) -> Result<Self, Self::Err> {
		let input = input.trim();
		let is_constant = input.chars().all(|character| character.is_ascii_digit());
		if is_constant {
			Ok(Self::Constant(input.parse::<u64>().unwrap()))
		} else {
			let input = input.strip_prefix('(').or(Some(input)).unwrap();
			let input = input.strip_suffix(')').or(Some(input)).unwrap();
			Ok(Self::Operation(Box::new(
				Operation::from_str(input).unwrap(),
			)))
		}
	}
}

#[derive(Copy, Clone)]
enum Operator {
	Add,
	Multiply,
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines_to_vec()?;
	let mut sum = 0;
	let mut sum_addition_before_multiplication = 0;
	for line in lines {
		let operation = Operation::from_str(&line).unwrap();
		sum += operation.execute();
		sum_addition_before_multiplication += operation.execute_addition_before_multiplication();
	}
	println!(
		"sum of operations is: {}",
		aoc_utils::output::highlight(sum)
	);

	println!(
		"sum of operations addition before multiplication is: {}",
		aoc_utils::output::highlight(sum_addition_before_multiplication)
	);
	Ok(())
}
