//! Specify how tiles should be positionned;

/// Orientation of a tile.
#[derive(Copy, Clone, Debug)]
pub struct Orientation {
	/// The flip is applied first.
	pub flip: Flip,
	/// The the rotation is beeing considered.
	pub rotation: Rotation,
}

/// Clockwise rotation.
#[repr(u8)]
#[derive(Copy, Clone, Debug)]
pub enum Rotation {
	/// Initial tile state.
	Deg0,
	/// Rotated 90 degrees clockwise.
	/// ```text
	/// A ┌───────┐ B   D ┌───────┐ A
	///   │       │       │       │
	///   │       │   →   │       │
	///   │       │       │       │
	/// D └───────┘ C   C └───────┘ B
	/// ```
	Deg90,
	/// Rotated 180 degrees.
	/// ```text
	/// A ┌───────┐ B   C ┌───────┐ D
	///   │       │       │       │
	///   │       │   →   │       │
	///   │       │       │       │
	/// D └───────┘ C   B └───────┘ A
	/// ```
	Deg180,
	/// Rotated 270 degrees clockwise.
	/// ```text
	/// A ┌───────┐ B   B ┌───────┐ C
	///   │       │       │       │
	///   │       │   →   │       │
	///   │       │       │       │
	/// D └───────┘ C   A └───────┘ D
	/// ```
	Deg270,
}

/// Tile flip along x or y axis.
#[repr(u8)]
#[derive(Copy, Clone, Debug)]
pub enum Flip {
	/// Flip around the horizontal axis, from top to bottom.
	/// ```text
	/// A ┌───────┐ B   D ┌───────┐ C
	///   │       │       │       │
	///   │┈┈┈┈┈┈┈│   →   │       │
	///   │       │       │       │
	/// D └───────┘ C   A └───────┘ B
	/// ```
	Vertical,
	/// Flip around the vertical axis, from left to right.
	/// ```text
	/// A ┌───────┐ B   B ┌───────┐ A
	///   │   ┊   │       │       │
	///   │   ┊   │   →   │       │
	///   │   ┊   │       │       │
	/// D └───────┘ C   C └───────┘ D
	/// ```
	Horizontal,
	/// Not flipped.
	Initial,
}

pub const ORIENTATIONS: [Orientation; 12] = [
	Orientation {
		flip: Flip::Initial,
		rotation: Rotation::Deg0,
	},
	Orientation {
		flip: Flip::Initial,
		rotation: Rotation::Deg90,
	},
	Orientation {
		flip: Flip::Initial,
		rotation: Rotation::Deg180,
	},
	Orientation {
		flip: Flip::Initial,
		rotation: Rotation::Deg270,
	},
	Orientation {
		flip: Flip::Vertical,
		rotation: Rotation::Deg0,
	},
	Orientation {
		flip: Flip::Vertical,
		rotation: Rotation::Deg90,
	},
	Orientation {
		flip: Flip::Vertical,
		rotation: Rotation::Deg180,
	},
	Orientation {
		flip: Flip::Vertical,
		rotation: Rotation::Deg270,
	},
	Orientation {
		flip: Flip::Horizontal,
		rotation: Rotation::Deg0,
	},
	Orientation {
		flip: Flip::Horizontal,
		rotation: Rotation::Deg90,
	},
	Orientation {
		flip: Flip::Horizontal,
		rotation: Rotation::Deg180,
	},
	Orientation {
		flip: Flip::Horizontal,
		rotation: Rotation::Deg270,
	},
];

pub fn apply_orientation_to_pixels(
	pixels: &[bool],
	dimensions: (usize, usize),
	orientation: Orientation,
) -> ((usize, usize), Vec<bool>) {
	let new_pixels = match orientation.flip {
		Flip::Vertical => flip_vertical(pixels, dimensions.0, dimensions.1),
		Flip::Horizontal => flip_horizontal(pixels, dimensions.0, dimensions.1),
		Flip::Initial => pixels.iter().copied().collect(),
	};
	match orientation.rotation {
		Rotation::Deg0 => (dimensions, new_pixels),
		Rotation::Deg90 => (
			(dimensions.1, dimensions.0),
			rotate_clockwise_deg90(&new_pixels, dimensions.0, dimensions.1),
		),
		Rotation::Deg180 => (
			dimensions,
			rotate_deg180(&new_pixels, dimensions.0, dimensions.1),
		),
		Rotation::Deg270 => (
			(dimensions.1, dimensions.0),
			rotate_counter_clockwise_deg90(&new_pixels, dimensions.0, dimensions.1),
		),
	}
}

/// Flip pixels from top to bottom.
fn flip_vertical(pixels: &[bool], width: usize, height: usize) -> Vec<bool> {
	transform_pixels((width, height), (width, height), pixels, |(x, y)| {
		(x, height - y - 1)
	})
}

/// Flip pixels from right to left.
fn flip_horizontal(pixels: &[bool], width: usize, height: usize) -> Vec<bool> {
	transform_pixels((width, height), (width, height), pixels, |(x, y)| {
		(width - x - 1, y)
	})
}

/// Rotate 180 degrees.
fn rotate_deg180(pixels: &[bool], width: usize, height: usize) -> Vec<bool> {
	transform_pixels((width, height), (width, height), pixels, |(x, y)| {
		(width - x - 1, height - y - 1)
	})
}

/// Rotate clockwise 90 degrees.
fn rotate_clockwise_deg90(pixels: &[bool], width: usize, height: usize) -> Vec<bool> {
	transform_pixels((width, height), (height, width), pixels, |(x, y)| {
		(height - y - 1, x)
	})
}

/// Rotate counter clockwise 90 degrees.
fn rotate_counter_clockwise_deg90(pixels: &[bool], width: usize, height: usize) -> Vec<bool> {
	transform_pixels((width, height), (height, width), pixels, |(x, y)| {
		(y, width - x - 1)
	})
}

fn transform_pixels<M: Fn((usize, usize)) -> (usize, usize)>(
	initial_dimensions: (usize, usize),
	new_dimensions: (usize, usize),
	pixels: &[bool],
	coordinates_mapper: M,
) -> Vec<bool> {
	let mut new_pixels = vec![false; initial_dimensions.0 * initial_dimensions.1];
	for y in 0..initial_dimensions.1 {
		for x in 0..initial_dimensions.0 {
			let (new_x, new_y) = coordinates_mapper((x, y));
			new_pixels[new_x + new_y * new_dimensions.0] = pixels[x + y * initial_dimensions.0];
		}
	}
	new_pixels
}

#[cfg(test)]
mod tests {
	use super::{
		flip_horizontal, flip_vertical, rotate_clockwise_deg90, rotate_counter_clockwise_deg90,
		rotate_deg180,
	};

	#[test]
	fn test_flip_vertical() {
		assert_eq!(
			flip_vertical(
				&[true, true, false, false, true, false, false, true, false, false, false, true],
				4,
				3
			),
			vec![false, false, false, true, true, false, false, true, true, true, false, false,]
		);

		assert_eq!(
			flip_vertical(
				&[
					true, true, false, false, true, false, false, true, false, false, false, true,
					true, true, true, false, false, false, false, true,
				],
				5,
				4
			),
			vec![
				false, false, false, false, true, false, true, true, true, true, false, false,
				true, false, false, true, true, false, false, true,
			]
		);
	}

	#[test]
	fn test_flip_horizontal() {
		assert_eq!(
			flip_horizontal(&[true, true, false, false, true, false,], 3, 2),
			vec![false, true, true, false, true, false,]
		);
		assert_eq!(
			flip_horizontal(&[true, true, false, false, false, true, false, true], 4, 2),
			vec![false, false, true, true, true, false, true, false,]
		);
	}

	#[test]
	fn test_rotate_deg180() {
		assert_eq!(
			rotate_deg180(&[true, true, false, false, true, true], 3, 2),
			vec![true, true, false, false, true, true]
		);
		assert_eq!(
			rotate_deg180(
				&[
					true, true, false, false, true, true, false, true, false, false, true, false,
					true, true, false, true
				],
				4,
				4
			),
			vec![
				true, false, true, true, false, true, false, false, true, false, true, true, false,
				false, true, true
			]
		);
	}

	#[test]
	fn test_rotate_clockwise_deg90() {
		assert_eq!(
			rotate_clockwise_deg90(&[true, true, false, false, true, true], 3, 2),
			vec![false, true, true, true, true, false]
		);
		assert_eq!(
			rotate_clockwise_deg90(&[true, false, true, true, true, false], 3, 2),
			vec![true, true, true, false, false, true]
		);
	}

	#[test]
	fn test_rotate_counter_clockwise_deg90() {
		assert_eq!(
			rotate_counter_clockwise_deg90(&[true, true, false, false, true, true], 3, 2),
			vec![false, true, true, true, true, false]
		);
		assert_eq!(
			rotate_counter_clockwise_deg90(&[true, false, true, true, true, false], 3, 2),
			vec![true, false, false, true, true, true]
		);
	}
}
