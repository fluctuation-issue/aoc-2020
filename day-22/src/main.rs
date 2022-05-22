#[derive(Default, Clone)]
struct PlayerDeck {
	cards: Vec<u32>,
}

fn parse_decks(lines: aoc_utils::input::Lines) -> aoc_utils::Result<(PlayerDeck, PlayerDeck)> {
	let mut parse_player_1 = true;
	let mut deck_1 = PlayerDeck::default();
	let mut deck_2 = PlayerDeck::default();
	for line in lines {
		let line = line?;
		if line.as_str() == "Player 1:" || line.is_empty() {
			continue;
		} else if line.as_str() == "Player 2:" {
			parse_player_1 = false;
		} else if parse_player_1 {
			deck_1.cards.push(line.parse::<u32>().unwrap());
		} else {
			deck_2.cards.push(line.parse::<u32>().unwrap());
		}
	}
	Ok((deck_1, deck_2))
}

fn make_round(deck_1: &mut PlayerDeck, deck_2: &mut PlayerDeck) {
	let top_card_1 = deck_1.cards.remove(0);
	let top_card_2 = deck_2.cards.remove(0);
	if top_card_1 > top_card_2 {
		deck_1.cards.push(top_card_1);
		deck_1.cards.push(top_card_2);
	} else {
		deck_2.cards.push(top_card_2);
		deck_2.cards.push(top_card_1);
	}
}

fn combat(deck_1: &mut PlayerDeck, deck_2: &mut PlayerDeck) {
	while !deck_1.cards.is_empty() && !deck_2.cards.is_empty() {
		make_round(deck_1, deck_2);
	}
}

fn get_winner_score(cards: &[u32]) -> u32 {
	cards
		.iter()
		.rev()
		.enumerate()
		.map(|(index, card)| (index as u32 + 1) * *card)
		.sum::<u32>()
}

fn make_recursive_round(deck_1: &mut PlayerDeck, deck_2: &mut PlayerDeck) {
	let top_card_1 = deck_1.cards.remove(0);
	let top_card_2 = deck_2.cards.remove(0);

	let winner_is_determined_by_recursive_combat =
		deck_1.cards.len() >= top_card_1 as usize && deck_2.cards.len() >= top_card_2 as usize;
	if winner_is_determined_by_recursive_combat {
		let mut new_deck_1 = PlayerDeck {
			cards: deck_1.cards[..top_card_1 as usize]
				.iter()
				.copied()
				.collect(),
		};
		let mut new_deck_2 = PlayerDeck {
			cards: deck_2.cards[..top_card_2 as usize]
				.iter()
				.copied()
				.collect(),
		};
		if does_player_one_win_recursive_combat(&mut new_deck_1, &mut new_deck_2) {
			deck_1.cards.push(top_card_1);
			deck_1.cards.push(top_card_2);
		} else {
			deck_2.cards.push(top_card_2);
			deck_2.cards.push(top_card_1);
		}
	} else if top_card_1 > top_card_2 {
		deck_1.cards.push(top_card_1);
		deck_1.cards.push(top_card_2);
	} else {
		deck_2.cards.push(top_card_2);
		deck_2.cards.push(top_card_1);
	}
}

fn does_player_one_win_recursive_combat(deck_1: &mut PlayerDeck, deck_2: &mut PlayerDeck) -> bool {
	let mut deck_1_states = Vec::new();
	let mut deck_2_states = Vec::new();
	while !deck_1.cards.is_empty() && !deck_2.cards.is_empty() {
		if deck_1_states.contains(&deck_1.cards) || deck_2_states.contains(&deck_2.cards) {
			return true;
		}
		deck_1_states.push(deck_1.cards.iter().copied().collect::<Vec<u32>>());
		deck_2_states.push(deck_2.cards.iter().copied().collect::<Vec<u32>>());
		make_recursive_round(deck_1, deck_2);
	}
	deck_2.cards.is_empty()
}

fn main() -> aoc_utils::Result {
	let (mut deck_1, mut deck_2) = parse_decks(aoc_utils::input::read_lines()?)?;
	let (initial_deck_1, initial_deck_2) = (deck_1.clone(), deck_2.clone());

	combat(&mut deck_1, &mut deck_2);
	let winner_score = if deck_1.cards.is_empty() {
		get_winner_score(&deck_2.cards)
	} else {
		get_winner_score(&deck_1.cards)
	};
	println!(
		"winner score: {}",
		aoc_utils::output::highlight(winner_score)
	);

	let (mut deck_1, mut deck_2) = (initial_deck_1, initial_deck_2);
	does_player_one_win_recursive_combat(&mut deck_1, &mut deck_2);
	let winner_score = if deck_1.cards.is_empty() {
		get_winner_score(&deck_2.cards)
	} else {
		get_winner_score(&deck_1.cards)
	};
	println!(
		"winner score of recursive combat: {}",
		aoc_utils::output::highlight(winner_score)
	);

	Ok(())
}
