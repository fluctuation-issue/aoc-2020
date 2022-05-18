use std::collections::HashMap;

fn has_passport_valid_fields(fields: &HashMap<&str, &str>) -> bool {
	let mut field_ids = fields.keys().copied().collect::<Vec<&str>>();
	field_ids.sort_unstable();
	field_ids == vec!["byr", "ecl", "eyr", "hcl", "hgt", "iyr", "pid"]
		|| field_ids == vec!["byr", "cid", "ecl", "eyr", "hcl", "hgt", "iyr", "pid"]
}

fn is_passport_valid(fields: &HashMap<&str, &str>) -> bool {
	has_passport_valid_fields(fields)
		&& is_birth_year_valid(fields.get("byr").unwrap())
		&& is_issue_year_valid(fields.get("iyr").unwrap())
		&& is_expiration_year_valid(fields.get("eyr").unwrap())
		&& is_height_valid(fields.get("hgt").unwrap())
		&& is_hair_color_valid(fields.get("hcl").unwrap())
		&& is_eye_color_valid(fields.get("ecl").unwrap())
		&& is_passport_id_valid(fields.get("pid").unwrap())
}

fn is_birth_year_valid(birth_year: &str) -> bool {
	match birth_year.parse::<u32>().ok() {
		Some(year) => (1920..=2002).contains(&year),
		None => false,
	}
}

fn is_issue_year_valid(issue_year: &str) -> bool {
	match issue_year.parse::<u32>().ok() {
		Some(year) => (2010..=2020).contains(&year),
		None => false,
	}
}

fn is_expiration_year_valid(expiration_year: &str) -> bool {
	match expiration_year.parse::<u32>().ok() {
		Some(year) => (2020..=2030).contains(&year),
		None => false,
	}
}

fn is_height_valid(height: &str) -> bool {
	match height
		.strip_suffix("cm")
		.and_then(|height| height.parse::<u32>().ok())
	{
		Some(centimeters) => (150..=193).contains(&centimeters),
		None => match height
			.strip_suffix("in")
			.and_then(|height| height.parse::<u32>().ok())
		{
			Some(inches) => (59..=76).contains(&inches),
			None => false,
		},
	}
}

fn is_hair_color_valid(hair_color: &str) -> bool {
	hair_color.len() == 7
		&& hair_color.starts_with('#')
		&& hair_color
			.chars()
			.skip(1)
			.all(|character| ('a'..='z').contains(&character) || character.is_ascii_digit())
}

fn is_eye_color_valid(eye_color: &str) -> bool {
	["amb", "blu", "brn", "gry", "grn", "hzl", "oth"].contains(&eye_color)
}

fn is_passport_id_valid(passport_id: &str) -> bool {
	passport_id.len() == 9
		&& passport_id
			.chars()
			.all(|character| character.is_ascii_digit())
}

fn main() -> aoc_utils::Result {
	let passport_strings = aoc_utils::input::read_lines_to_vec()?
		.join("\n")
		.split("\n\n")
		.map(String::from)
		.collect::<Vec<_>>();
	let mut valid_passports = 0;
	let mut valid_passports_fields = 0;
	for passport_string in passport_strings {
		let passport_fields = passport_string
			.split_whitespace()
			.map(|field| {
				let field_components = field.split(':').collect::<Vec<_>>();
				(field_components[0], field_components[1])
			})
			.collect::<HashMap<_, _>>();
		if has_passport_valid_fields(&passport_fields) {
			valid_passports_fields += 1;
		}
		if is_passport_valid(&passport_fields) {
			valid_passports += 1;
		}
	}
	println!(
		"{} valid passports fields",
		aoc_utils::output::highlight(valid_passports_fields)
	);
	println!(
		"{} valid passports",
		aoc_utils::output::highlight(valid_passports)
	);
	Ok(())
}
