use std::collections::HashMap;

#[derive(Clone, Debug)]
enum Rule {
	Or(Box<Rule>, Box<Rule>),
	And(Box<Rule>, Box<Rule>),
	Character(char),
	Ref(u32),
}

impl std::fmt::Display for Rule {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Or(a, b) => write!(f, "{} || {}", a, b),
			Self::And(a, b) => write!(f, "{} && {}", a, b),
			Self::Character(c) => write!(f, "\"{}\"", c),
			Self::Ref(reference) => write!(f, "{}", reference),
		}
	}
}

impl Rule {
	fn generate_solutions(
		&self,
		buffer: &mut HashMap<u32, Vec<String>>,
		rules: &HashMap<u32, Rule>,
	) -> Vec<String> {
		match self {
			Self::Character(character) => vec![character.to_string()],
			Self::Or(a, b) => {
				let solutions_a: Vec<String> = a.generate_solutions(buffer, rules);
				let solutions_b: Vec<String> = b.generate_solutions(buffer, rules);
				solutions_a.into_iter().chain(solutions_b).collect()
			}
			Self::And(a, b) => {
				let mut solutions = Vec::new();
				let solutions_a: Vec<String> = a.generate_solutions(buffer, rules);
				let solutions_b: Vec<String> = b.generate_solutions(buffer, rules);
				for solution_a in solutions_a {
					for solution_b in &solutions_b {
						solutions.push(format!("{}{}", solution_a, solution_b));
					}
				}
				solutions
			}
			Self::Ref(rule_id) => {
				let rule = rules.get(rule_id).unwrap();
				let solutions = rule.generate_solutions(buffer, rules);
				buffer.insert(*rule_id, solutions.clone());
				solutions
			}
		}
	}
}

fn join_rules_with_and(mut rules: Vec<Rule>) -> Rule {
	if rules.len() == 1 {
		return rules.remove(0);
	}
	let b = Box::new(rules.remove(1));
	let a = Box::new(rules.remove(0));
	let mut current_rule = Rule::And(a, b);
	while !rules.is_empty() {
		current_rule = Rule::And(Box::new(current_rule), Box::new(rules.remove(0)));
	}
	current_rule
}

fn join_rules_with_or(mut rules: Vec<Rule>) -> Rule {
	if rules.len() == 1 {
		return rules.remove(0);
	}
	let b = Box::new(rules.remove(1));
	let a = Box::new(rules.remove(0));
	let mut current_rule = Rule::Or(a, b);
	while !rules.is_empty() {
		current_rule = Rule::Or(Box::new(current_rule), Box::new(rules.remove(0)));
	}
	current_rule
}

fn create_and_rules_with_refs_string(input: &str) -> Rule {
	let and_rules = input
		.split_whitespace()
		.map(|component| Rule::Ref(component.parse::<u32>().unwrap()))
		.collect::<Vec<_>>();
	join_rules_with_and(and_rules)
}

fn parse_rules_and_words(
	lines: aoc_utils::input::Lines,
) -> aoc_utils::Result<(HashMap<u32, Rule>, Vec<String>)> {
	let mut rules = HashMap::<u32, Rule>::new();
	let mut parse_rules = true;
	let mut words = Vec::new();
	for line in lines {
		let line = line?;
		if parse_rules {
			if line.is_empty() {
				parse_rules = false;
			} else {
				let components = line.split(':').collect::<Vec<_>>();
				let rule_id = components[0].parse::<u32>().unwrap();
				let rule_string = components[1].trim();

				if rule_string.starts_with('"') {
					let letter = rule_string
						.strip_prefix('"')
						.unwrap()
						.chars()
						.next()
						.unwrap();
					rules.insert(rule_id, Rule::Character(letter));
				} else if rule_string.contains('|') {
					let or_rule = join_rules_with_or(
						rule_string
							.split('|')
							.map(|component| create_and_rules_with_refs_string(component.trim()))
							.collect(),
					);
					rules.insert(rule_id, or_rule);
				} else {
					let and_rules = create_and_rules_with_refs_string(rule_string);
					rules.insert(rule_id, and_rules);
				}
			}
		} else {
			words.push(line);
		}
	}
	Ok((rules, words))
}

fn get_solutions_for_rule_zero(rules: &HashMap<u32, Rule>) -> Vec<String> {
	let mut buffer = HashMap::new();
	let rule_zero = rules.get(&0).unwrap();
	rule_zero.generate_solutions(&mut buffer, rules)
}

fn get_number_of_words_matching_rule_zero(solutions: &[String], words: &[String]) -> usize {
	words.iter().filter(|word| solutions.contains(word)).count()
}

fn get_number_of_words_matching_rule_zero_after_overwriting_rules_8_and_11(
	rules: &HashMap<u32, Rule>,
	words: &[String],
) -> usize {
	let mut buffer = HashMap::new();
	let rule_42 = rules.get(&42).unwrap();
	let rule_42_solutions = rule_42.generate_solutions(&mut buffer, rules);
	let rule_31 = rules.get(&31).unwrap();
	let rule_31_solutions = rule_31.generate_solutions(&mut buffer, rules);
	let mut words_matching = 0;
	for word in words {
		let mut word = word.as_str();
		let mut rule_42_matches = 0;
		while let Some(prefix) = rule_42_solutions
			.iter()
			.find(|solution| word.starts_with(*solution))
		{
			rule_42_matches += 1;
			word = word.strip_prefix(prefix).unwrap();
		}
		let mut rule_31_matches = 0;
		while let Some(prefix) = rule_31_solutions
			.iter()
			.find(|solution| word.starts_with(*solution))
		{
			rule_31_matches += 1;
			word = word.strip_prefix(prefix).unwrap();
		}
		if word.is_empty()
			&& rule_42_matches > 1
			&& rule_31_matches > 0
			&& rule_42_matches > rule_31_matches
		{
			words_matching += 1;
		}
	}
	words_matching
}

fn main() -> aoc_utils::Result {
	let lines = aoc_utils::input::read_lines()?;
	let (rules, words) = parse_rules_and_words(lines)?;

	let solutions = get_solutions_for_rule_zero(&rules);
	let words_matching_rule_zero = get_number_of_words_matching_rule_zero(&solutions, &words);
	println!(
		"{} words matchings rule {}",
		aoc_utils::output::highlight(words_matching_rule_zero),
		aoc_utils::output::highlight_soft("0")
	);
	let new_words_matching_rule_zero =
		get_number_of_words_matching_rule_zero_after_overwriting_rules_8_and_11(&rules, &words);
	println!(
		"{} words matchings rule {}",
		aoc_utils::output::highlight(new_words_matching_rule_zero),
		aoc_utils::output::highlight_soft("0")
	);
	Ok(())
}
