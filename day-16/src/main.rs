use std::collections::HashMap;
use std::str::FromStr;

type Ticket = Vec<u32>;

struct Field {
	name: String,
	range_a: std::ops::RangeInclusive<u32>,
	range_b: std::ops::RangeInclusive<u32>,
}

impl Field {
	fn is_value_valid(&self, value: u32) -> bool {
		self.range_a.contains(&value) || self.range_b.contains(&value)
	}
}

#[derive(Debug)]
enum ParseFieldError {
	ClassMissing,
	RangesMissing,
	RangeLowMissing,
	RangeHighMissing,
	FirstRangeMissing,
	SecondRangeMissing,
	ParseInt(std::num::ParseIntError),
}

impl std::fmt::Display for ParseFieldError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::ClassMissing => write!(f, "class is missing"),
			Self::RangesMissing => write!(f, "ranges are missing"),
			Self::RangeLowMissing => write!(f, "range low value is missing"),
			Self::RangeHighMissing => write!(f, "range high value is missing"),
			Self::FirstRangeMissing => write!(f, "first range is missing"),
			Self::SecondRangeMissing => write!(f, "second range is missing"),
			Self::ParseInt(parse_int_error) => write!(f, "error parsing int: {}", parse_int_error),
		}
	}
}

impl std::error::Error for ParseFieldError {}

impl std::str::FromStr for Field {
	type Err = ParseFieldError;
	fn from_str(input: &str) -> Result<Self, Self::Err> {
		let mut components = aoc_utils::parse::get_non_empty_splitted_trimmed(input, ":");
		let name = String::from(components.next().ok_or(Self::Err::ClassMissing)?);
		let ranges_string = components.next().ok_or(Self::Err::RangesMissing)?;
		let mut components = aoc_utils::parse::get_non_empty_splitted_trimmed(ranges_string, "or");
		let range_a = try_parse_range(components.next().ok_or(Self::Err::FirstRangeMissing)?)?;
		let range_b = try_parse_range(components.next().ok_or(Self::Err::SecondRangeMissing)?)?;
		Ok(Self {
			name,
			range_a,
			range_b,
		})
	}
}

fn try_parse_range(range_string: &str) -> Result<std::ops::RangeInclusive<u32>, ParseFieldError> {
	let mut components = aoc_utils::parse::get_non_empty_splitted_trimmed(range_string, "-");
	let low = components
		.next()
		.ok_or(ParseFieldError::RangeLowMissing)?
		.parse::<u32>()
		.map_err(ParseFieldError::ParseInt)?;
	let high = components
		.next()
		.ok_or(ParseFieldError::RangeHighMissing)?
		.parse::<u32>()
		.map_err(ParseFieldError::ParseInt)?;
	Ok(low..=high)
}

struct Notes {
	fields: Vec<Field>,
	your_ticket: Ticket,
	nearby_tickets: Vec<Ticket>,
}

#[derive(Debug)]
enum ParseNotesError {
	FieldsSectionMissing,
	YourTicketSectionMissing,
	YourTicketMissing,
	NearbyTicketsSectionMissing,
	ParseField(ParseFieldError),
	ParseWord(aoc_utils::parse::ParseWordError),
	ParseInt(std::num::ParseIntError),
	InvalidTicketLength { expected: usize, found: usize },
}

impl std::fmt::Display for ParseNotesError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::FieldsSectionMissing => write!(f, "fields section is missing"),
			Self::YourTicketSectionMissing => write!(f, "your ticket section is missing"),
			Self::NearbyTicketsSectionMissing => write!(f, "nearby tickets section is missing"),
			Self::YourTicketMissing => write!(f, "your ticket is missing"),
			Self::ParseField(parse_field_error) => {
				write!(f, "error parsing field: {}", parse_field_error)
			}
			Self::ParseWord(parse_word_error) => {
				write!(f, "error parsing word: {}", parse_word_error)
			}
			Self::ParseInt(parse_int_error) => write!(f, "error parsing int: {}", parse_int_error),
			Self::InvalidTicketLength { expected, found } => write!(
				f,
				"invalid ticket length: found {} / expected {}",
				found, expected
			),
		}
	}
}

impl std::error::Error for ParseNotesError {}

impl std::str::FromStr for Notes {
	type Err = ParseNotesError;
	fn from_str(input: &str) -> Result<Self, Self::Err> {
		let mut parse_sections = input.split("\n\n");

		let fields_section = parse_sections
			.next()
			.ok_or(Self::Err::FieldsSectionMissing)?;
		let your_ticket_section = parse_sections
			.next()
			.ok_or(Self::Err::YourTicketSectionMissing)?;
		let nearby_tickets_section = parse_sections
			.next()
			.ok_or(Self::Err::NearbyTicketsSectionMissing)?;

		let fields = fields_section
			.split('\n')
			.map(Field::from_str)
			.collect::<Result<Vec<Field>, ParseFieldError>>()
			.map_err(Self::Err::ParseField)?;

		let mut lines = your_ticket_section.split('\n');
		aoc_utils::parse::try_parse_exact_word("your ticket:", &mut lines)
			.map_err(Self::Err::ParseWord)?;
		let your_ticket = parse_ticket(
			lines.next().ok_or(Self::Err::YourTicketMissing)?,
			fields.len(),
		)?;

		let mut lines = nearby_tickets_section.split('\n');
		aoc_utils::parse::try_parse_exact_word("nearby tickets:", &mut lines)
			.map_err(Self::Err::ParseWord)?;
		let nearby_tickets = lines
			.map(|line| parse_ticket(line, fields.len()))
			.collect::<Result<Vec<Ticket>, ParseNotesError>>()?;

		Ok(Self {
			fields,
			your_ticket,
			nearby_tickets,
		})
	}
}

fn parse_ticket(input: &str, expected_fields_count: usize) -> Result<Ticket, ParseNotesError> {
	let result = aoc_utils::parse::get_non_empty_splitted_trimmed(input, ",")
		.map(|component| component.parse::<u32>())
		.collect::<Result<Vec<u32>, std::num::ParseIntError>>()
		.map_err(ParseNotesError::ParseInt)?;
	if result.len() != expected_fields_count {
		Err(ParseNotesError::InvalidTicketLength {
			expected: expected_fields_count,
			found: result.len(),
		})
	} else {
		Ok(result)
	}
}

fn get_values_invalid_for_any_field<'a>(
	fields: &'a [Field],
	ticket: &'a Ticket,
) -> impl std::iter::Iterator<Item = &'a u32> {
	ticket.iter().filter(|ticket_value| {
		fields
			.iter()
			.all(|field| !field.is_value_valid(**ticket_value))
	})
}

fn find_ticket_scanning_error_rate(notes: &Notes) -> u32 {
	notes
		.nearby_tickets
		.iter()
		.map(|nearby_ticket| get_values_invalid_for_any_field(&notes.fields, nearby_ticket))
		.flatten()
		.sum::<u32>()
}

fn is_column_valid_for_tickets_and_field(column: usize, tickets: &[Ticket], field: &Field) -> bool {
	tickets
		.iter()
		.all(|ticket| field.is_value_valid(ticket[column]))
}

fn map_columns_to_fields(notes: &Notes) -> Vec<String> {
	let tickets = notes
		.nearby_tickets
		.iter()
		.filter(|ticket| {
			get_values_invalid_for_any_field(&notes.fields, ticket)
				.next()
				.is_none()
		})
		.map(Clone::clone)
		.collect::<Vec<Ticket>>();

	let mut matching_columns = Vec::new();
	let columns_to_map: Vec<usize> = (0..notes.fields.len()).collect();

	for field in &notes.fields {
		matching_columns.push(
			columns_to_map
				.iter()
				.copied()
				.filter(|column| is_column_valid_for_tickets_and_field(*column, &tickets, field))
				.collect::<Vec<usize>>(),
		);
	}

	let mut mapped_fields = HashMap::<String, usize>::new();
	while mapped_fields.len() < notes.fields.len() {
		let (mapped_field_index, mapped_column) = matching_columns
			.iter()
			.enumerate()
			.find_map(|(field_index, columns)| {
				if columns.len() == 1 {
					Some((field_index, columns[0]))
				} else {
					None
				}
			})
			.expect("could not find next column to map");
		for matching_column in matching_columns.iter_mut() {
			let position_to_remove = matching_column
				.iter()
				.position(|column| *column == mapped_column);
			if let Some(to_remove) = position_to_remove {
				matching_column.remove(to_remove);
			}
		}

		mapped_fields.insert(notes.fields[mapped_field_index].name.clone(), mapped_column);
	}
	let mut result = mapped_fields.into_iter().collect::<Vec<(String, usize)>>();
	result.sort_by_key(|entry| entry.1);
	result.into_iter().map(|entry| entry.0).collect()
}

fn main() -> aoc_utils::Result {
	let input = aoc_utils::input::read_lines_to_vec()?.join("\n");
	let notes = Notes::from_str(&input)?;

	let ticket_scanning_error_rate = find_ticket_scanning_error_rate(&notes);
	println!(
		"ticket scanning error rate: {}",
		aoc_utils::output::highlight(ticket_scanning_error_rate)
	);

	let mapped_columns = map_columns_to_fields(&notes);
	let your_field_values_starting_with_departure = mapped_columns
		.into_iter()
		.enumerate()
		.filter_map(|(column, field_name)| {
			if field_name.starts_with("departure") {
				Some(notes.your_ticket[column] as u64)
			} else {
				None
			}
		});
	let your_field_values_product = your_field_values_starting_with_departure.product::<u64>();
	println!("your field values product: {}", aoc_utils::output::highlight(your_field_values_product));

	Ok(())
}
