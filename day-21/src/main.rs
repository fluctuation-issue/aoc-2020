use std::collections::{HashMap, HashSet};

#[derive(Debug)]
enum ParseFoodError {
	IngredientsSectionMissing,
	AllergensSectionMissing,
	AllergensSectionInvalidSuffix,
	NoIngredients,
	NoAllergens,
}

impl std::fmt::Display for ParseFoodError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::IngredientsSectionMissing => write!(f, "ingredients section is missing"),
			Self::AllergensSectionMissing => write!(f, "allergens section is missing"),
			Self::AllergensSectionInvalidSuffix => write!(f, "allergens section must end with `)`"),
			Self::NoIngredients => write!(f, "no ingredients have been found"),
			Self::NoAllergens => write!(f, "no allergens have been found"),
		}
	}
}

impl std::error::Error for ParseFoodError {}

struct Food {
	ingredients: Vec<String>,
	allergens: Vec<String>,
}

impl std::str::FromStr for Food {
	type Err = ParseFoodError;
	fn from_str(input: &str) -> Result<Self, Self::Err> {
		let mut components = aoc_utils::parse::get_non_empty_splitted_trimmed(input, "(contains");
		let ingredients_section = components
			.next()
			.ok_or(Self::Err::IngredientsSectionMissing)?;

		let ingredients = ingredients_section
			.split_whitespace()
			.map(String::from)
			.collect::<Vec<_>>();
		if ingredients.is_empty() {
			return Err(Self::Err::NoIngredients);
		}

		let allergens_section = components
			.next()
			.ok_or(Self::Err::AllergensSectionMissing)?
			.strip_suffix(')')
			.ok_or(Self::Err::AllergensSectionInvalidSuffix)?;
		let allergens = aoc_utils::parse::get_non_empty_splitted_trimmed(allergens_section, ",")
			.map(String::from)
			.collect::<Vec<_>>();

		if allergens.is_empty() {
			return Err(Self::Err::NoAllergens);
		}

		Ok(Self {
			ingredients,
			allergens,
		})
	}
}

type PotentialAllergens<'a> = HashMap<&'a String, Vec<&'a String>>;

fn get_potential_allergens<'a>(
	all_allergens: &HashSet<&'a String>,
	foods: &'a [Food],
) -> PotentialAllergens<'a> {
	let mut potential_allergens = HashMap::new();
	for allergen in all_allergens.iter() {
		let foods_containing_allergen = foods
			.iter()
			.filter(|food| food.allergens.contains(allergen))
			.collect::<Vec<_>>();
		if foods_containing_allergen.is_empty() {
			continue;
		}

		let mut probable_ingredients: HashSet<&String> =
			foods_containing_allergen[0].ingredients.iter().collect();
		for food in &foods_containing_allergen[1..] {
			if !food.allergens.contains(allergen) {
				continue;
			}
			probable_ingredients = probable_ingredients
				.intersection(&food.ingredients.iter().collect())
				.copied()
				.collect();
		}
		potential_allergens.insert(*allergen, probable_ingredients.into_iter().collect());
	}
	potential_allergens
}

fn get_ingredients_that_can_not_contain_an_allergen_occurences(
	all_ingredients: &HashSet<&String>,
	foods: &[Food],
	potential_allergens: &PotentialAllergens<'_>,
) -> usize {
	let ingredients_that_could_contain_an_allergen: HashSet<&String> =
		potential_allergens.values().flatten().copied().collect();
	let ingredients_that_can_not_contain_an_allergen = all_ingredients
		.difference(&ingredients_that_could_contain_an_allergen)
		.collect::<HashSet<_>>();
	foods.iter().fold(0, |sum, food| {
		sum + food
			.ingredients
			.iter()
			.filter(|ingredient| ingredients_that_can_not_contain_an_allergen.contains(ingredient))
			.count()
	})
}

struct ResolveIngredientAllergen<'a> {
	ingredient: &'a String,
	allergen: &'a String,
}

fn get_resolved_ingredient_allergens(
	mut potential_allergens: PotentialAllergens<'_>,
) -> Vec<ResolveIngredientAllergen> {
	let mut mapped_ingredients = HashMap::new();
	while !potential_allergens.is_empty() {
		let single_ingredients = potential_allergens
			.iter()
			.filter_map(|(allergen, ingredients)| {
				if ingredients.len() == 1 {
					Some((
						<&std::string::String>::clone(allergen),
						<&std::string::String>::clone(&ingredients[0]),
					))
				} else {
					None
				}
			})
			.collect::<Vec<_>>();

		for (allergen, ingredient_to_remove) in single_ingredients {
			mapped_ingredients.insert(allergen, ingredient_to_remove);

			potential_allergens.remove(allergen);

			for ingredients in potential_allergens.values_mut() {
				if let Some(position) = ingredients
					.iter()
					.position(|ingredient| ingredient == &ingredient_to_remove)
				{
					ingredients.remove(position);
				}
			}
		}
	}
	mapped_ingredients
		.into_iter()
		.map(|(allergen, ingredient)| ResolveIngredientAllergen {
			ingredient,
			allergen,
		})
		.collect()
}

fn get_canonical_dangerous_ingredients_list(potential_allergens: PotentialAllergens<'_>) -> String {
	let mut resolved_allergens = get_resolved_ingredient_allergens(potential_allergens);
	resolved_allergens.sort_by_key(|resolved_allergen| resolved_allergen.allergen);
	resolved_allergens
		.iter()
		.map(|resolved_allergen| resolved_allergen.ingredient.clone())
		.collect::<Vec<String>>()
		.join(",")
}

fn main() -> aoc_utils::Result {
	let foods: Vec<Food> = aoc_utils::parse::try_load_lines(aoc_utils::input::read_lines()?)?;
	let mut all_allergens = HashSet::new();
	let mut all_ingredients = HashSet::new();
	for food in &foods {
		all_allergens.extend(food.allergens.iter());
		all_ingredients.extend(food.ingredients.iter());
	}

	let potential_allergens = get_potential_allergens(&all_allergens, &foods);
	let ingredients_that_can_not_contain_an_allergen_occurrences =
		get_ingredients_that_can_not_contain_an_allergen_occurences(
			&all_ingredients,
			&foods,
			&potential_allergens,
		);
	println!(
		"ingredients that can not contain an allergen occurences: {}",
		aoc_utils::output::highlight(ingredients_that_can_not_contain_an_allergen_occurrences)
	);

	let canonical_dangerous_ingredients_list =
		get_canonical_dangerous_ingredients_list(potential_allergens);
	println!(
		"canonical dangerous ingredients list: {}",
		aoc_utils::output::highlight(canonical_dangerous_ingredients_list)
	);
	Ok(())
}

#[cfg(test)]
mod tests {}
