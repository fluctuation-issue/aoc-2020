use std::collections::HashMap;

struct Bag {
	name: String,
	content: Vec<BagEntry>,
}

#[derive(Debug)]
enum ParseBagError {
	NameMissing,
	ContentMissing,
	ParseBagEntry(ParseBagEntryError),
}

impl std::fmt::Display for ParseBagError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::NameMissing => write!(f, "bag name is missing"),
			Self::ContentMissing => write!(f, "bag content is missing"),
			Self::ParseBagEntry(parse_bag_entry_error) => {
				write!(f, "error parsing bag entry: {}", parse_bag_entry_error)
			}
		}
	}
}

impl std::error::Error for ParseBagError {}

impl std::str::FromStr for Bag {
	type Err = ParseBagError;
	fn from_str(input: &str) -> Result<Self, Self::Err> {
		let mut components = aoc_utils::parse::get_non_empty_splitted_trimmed(input, "contain");
		let name = components
			.next()
			.ok_or(Self::Err::NameMissing)?
			.strip_suffix("bags")
			.ok_or(Self::Err::NameMissing)?
			.trim()
			.to_string();
		let content_string = components.next().ok_or(Self::Err::ContentMissing)?;
		let content = if content_string == "no other bags." {
			vec![]
		} else {
			aoc_utils::parse::get_non_empty_splitted_trimmed(
				content_string
					.strip_suffix('.')
					.ok_or(Self::Err::ContentMissing)?,
				",",
			)
			.map(BagEntry::from_str)
			.collect::<Result<Vec<BagEntry>, ParseBagEntryError>>()
			.map_err(Self::Err::ParseBagEntry)?
		};
		Ok(Self { name, content })
	}
}

struct BagEntry {
	name: String,
	quantity: u32,
}

#[derive(Debug)]
enum ParseBagEntryError {
	ParseQuantityInt(std::num::ParseIntError),
	InvalidSuffix,
	QuantityMissing,
	NameMissing,
}

impl std::fmt::Display for ParseBagEntryError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::NameMissing => write!(f, "bag entry name is missing"),
			Self::ParseQuantityInt(parse_int_error) => {
				write!(f, "error parsing bag entry int: {}", parse_int_error)
			}
			Self::InvalidSuffix => write!(f, "bag entry has invalid suffix"),
			Self::QuantityMissing => write!(f, "bag entry quantity is missing"),
		}
	}
}

impl std::error::Error for ParseBagEntryError {}

impl std::str::FromStr for BagEntry {
	type Err = ParseBagEntryError;
	fn from_str(input: &str) -> Result<Self, Self::Err> {
		let input = input
			.strip_suffix("bag")
			.or_else(|| input.strip_suffix("bags"))
			.ok_or(Self::Err::InvalidSuffix)?
			.trim();
		let mut components = input.split_whitespace();
		let quantity = components
			.next()
			.ok_or(Self::Err::QuantityMissing)?
			.parse::<u32>()
			.map_err(Self::Err::ParseQuantityInt)?;
		let name = components.collect::<Vec<_>>().join(" ");
		if name.is_empty() {
			Err(Self::Err::NameMissing)
		} else {
			Ok(Self { name, quantity })
		}
	}
}

fn bag_can_contain_color<'a>(
	buffer: &mut HashMap<&'a str, bool>,
	bags: &'a HashMap<String, Vec<BagEntry>>,
	bag: &'a str,
	target_color: &str,
) -> bool {
	match buffer.get(&bag) {
		Some(can_contain) => *can_contain,
		None => {
			let can_contain = bags.get(bag).unwrap().iter().any(|child| {
				child.name == target_color
					|| bag_can_contain_color(buffer, bags, &child.name, target_color)
			});
			buffer.insert(bag, can_contain);
			can_contain
		}
	}
}

fn get_number_of_contained_bags(
	bags: &HashMap<String, Vec<BagEntry>>,
	bag: &str,
	coefficient: usize,
) -> usize {
	coefficient
		+ bags
			.get(bag)
			.unwrap()
			.iter()
			.map(|entry| {
				get_number_of_contained_bags(
					bags,
					&entry.name,
					coefficient * entry.quantity as usize,
				) + 1
			})
			.sum::<usize>()
		- 1
}

fn main() -> aoc_utils::Result {
	let bags: Vec<Bag> = aoc_utils::parse::try_load_lines(aoc_utils::input::read_lines()?)?;
	let bags = bags
		.into_iter()
		.map(|bag| (bag.name, bag.content))
		.collect::<HashMap<String, Vec<BagEntry>>>();
	let mut buffer = HashMap::new();
	let number_of_bags_that_can_contain_shiny_gold_bag = bags
		.keys()
		.filter(|bag| bag_can_contain_color(&mut buffer, &bags, bag, "shiny gold"))
		.count();
	println!(
		"{} can contain at least one shiny gold bag",
		aoc_utils::output::highlight(number_of_bags_that_can_contain_shiny_gold_bag)
	);
	println!(
		"shiny gold bag contains at least {} other bags",
		aoc_utils::output::highlight(get_number_of_contained_bags(&bags, "shiny gold", 1))
	);
	Ok(())
}

#[cfg(test)]
mod tests {}
