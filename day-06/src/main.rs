use std::collections::HashSet;

fn count_questions_anyone_answered_yes_in_group(group_answers: &str) -> usize {
	let questions = group_answers
		.chars()
		.filter(|character| ('a'..='z').contains(character))
		.collect::<HashSet<char>>();
	questions.len()
}

fn count_questions_everyone_answered_yes_in_group(group_answers: &str) -> usize {
	let questions = group_answers
		.chars()
		.filter(|character| ('a'..='z').contains(character))
		.collect::<HashSet<char>>();
	let all_individual_answers = group_answers.split('\n').collect::<Vec<&str>>();
	questions
		.into_iter()
		.filter(|question| {
			all_individual_answers
				.iter()
				.all(|individual_answer| individual_answer.contains(*question))
		})
		.count()
}

fn main() -> aoc_utils::Result {
	let all_group_answers = aoc_utils::input::read_lines_to_vec()?
		.join("\n")
		.split("\n\n")
		.map(String::from)
		.collect::<Vec<String>>();
	let number_of_questions_to_which_anyone_answered_yes = all_group_answers
		.iter()
		.map(|group_answers| count_questions_anyone_answered_yes_in_group(group_answers))
		.sum::<usize>();
	println!(
		"{} questions to which anyone answered yes",
		aoc_utils::output::highlight(number_of_questions_to_which_anyone_answered_yes)
	);

	let number_of_questions_to_which_everyone_answered_yes = all_group_answers
		.iter()
		.map(|group_answers| count_questions_everyone_answered_yes_in_group(group_answers))
		.sum::<usize>();
	println!(
		"{} questions to which everyone answered yes",
		aoc_utils::output::highlight(number_of_questions_to_which_everyone_answered_yes)
	);

	Ok(())
}

#[cfg(test)]
mod tests {}
