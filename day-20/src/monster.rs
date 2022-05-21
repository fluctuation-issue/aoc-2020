const SEA_MONSTER: &str = r#"                  #
#    ##    ##    ###
 #  #  #  #  #  #   "#;

pub struct Monster {
	pub coordinates: Vec<(usize, usize)>,
	pub width: usize,
	pub height: usize,
}

impl Monster {
	fn from_str(input: &str) -> Self {
		let (coordinates, _, _) = input.chars().fold((vec![], 0, 0), |mut acc, current| {
			match current {
				' ' => acc.1 += 1,
				'#' => {
					acc.0.push((acc.1, acc.2));
					acc.1 += 1;
				}
				'\n' => {
					acc.2 += 1;
					acc.1 = 0;
				}
				_ => panic!("unexpected monster character"),
			}
			acc
		});
		let (width, height) = coordinates.iter().fold((0, 0), |acc, current| {
			(
				std::cmp::max(acc.0, current.0 + 1),
				std::cmp::max(acc.1, current.1 + 1),
			)
		});
		Self {
			coordinates,
			width,
			height,
		}
	}
}

pub fn get_sea_monster() -> Monster {
	Monster::from_str(SEA_MONSTER)
}

#[cfg(test)]
mod tests {
	use super::Monster;

	#[test]
	fn test_monster_from_str() {
		let monster = Monster::from_str(
			r#"###
  # # #
##"#,
		);
		assert_eq!(monster.width, 7);
		assert_eq!(monster.height, 3);
		assert_eq!(
			monster.coordinates,
			vec![
				(0, 0),
				(1, 0),
				(2, 0),
				(2, 1),
				(4, 1),
				(6, 1),
				(0, 2),
				(1, 2),
			]
		);
	}
}
