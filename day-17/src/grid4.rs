use std::collections::HashMap;

use crate::{
	get_chunk_coordinate_for_cube_coordinate, get_chunk_inner_coordinate_for_cube_coordinate,
	Chunk, Point3, Point4, CHUNK_SIZE,
};

#[derive(Clone, Default)]
pub struct Grid {
	chunks: HashMap<Point4<i32>, Chunk>,
}

impl Grid {
	fn get_min_chunk_position_by_dimension<G: Fn(&Point3<i32>) -> i32>(
		&self,
		dimension_getter: G,
	) -> i32 {
		self.chunks
			.keys()
			.map(|key| dimension_getter(&(key.0, key.1, key.2)))
			.min()
			.unwrap_or_default()
	}

	fn get_min_cube_by_dimension<G: Fn(&Point3<i32>) -> i32>(&self, dimension_getter: &G) -> i32 {
		let min_chunk_dimension = self.get_min_chunk_position_by_dimension(dimension_getter);
		self.chunks
			.iter()
			.filter_map(|(key, chunk)| {
				let key = (key.0 as i32, key.1 as i32, key.2 as i32);
				if dimension_getter(&key) == min_chunk_dimension {
					Some(chunk.iter().map(move |point| {
						let point = (point.0 as i32, point.1 as i32, point.2 as i32);
						dimension_getter(&point) as i32 + dimension_getter(&key) * CHUNK_SIZE as i32
					}))
				} else {
					None
				}
			})
			.flatten()
			.min()
			.unwrap_or_default()
	}

	fn get_max_chunk_position_by_dimension<G: Fn(&Point3<i32>) -> i32>(
		&self,
		dimension_getter: G,
	) -> i32 {
		self.chunks
			.keys()
			.map(|key| dimension_getter(&(key.0, key.1, key.2)))
			.max()
			.unwrap_or_default()
	}

	fn get_max_cube_by_dimension<G: Fn(&Point3<i32>) -> i32>(&self, dimension_getter: &G) -> i32 {
		let max_chunk_dimension = self.get_max_chunk_position_by_dimension(dimension_getter);
		self.chunks
			.iter()
			.filter_map(|(key, chunk)| {
				let key = (key.0 as i32, key.1 as i32, key.2 as i32);
				if dimension_getter(&key) == max_chunk_dimension {
					Some(chunk.iter().map(move |point| {
						let point = (point.0 as i32, point.1 as i32, point.2 as i32);
						dimension_getter(&point) as i32 + dimension_getter(&key) * CHUNK_SIZE as i32
					}))
				} else {
					None
				}
			})
			.flatten()
			.max()
			.unwrap_or_default()
	}

	fn min_x(&self) -> i32 {
		self.get_min_cube_by_dimension(&|point| point.0)
	}

	fn max_x(&self) -> i32 {
		self.get_max_cube_by_dimension(&|point| point.0)
	}

	fn min_y(&self) -> i32 {
		self.get_min_cube_by_dimension(&|point| point.1)
	}

	fn max_y(&self) -> i32 {
		self.get_max_cube_by_dimension(&|point| point.1)
	}

	fn min_z(&self) -> i32 {
		self.get_min_cube_by_dimension(&|point| point.2)
	}

	fn max_z(&self) -> i32 {
		self.get_max_cube_by_dimension(&|point| point.2)
	}

	fn min_w(&self) -> i32 {
		self.chunks.keys().map(|key| key.3).min().unwrap()
	}

	fn max_w(&self) -> i32 {
		self.chunks.keys().map(|key| key.3).max().unwrap()
	}

	fn normalize(&mut self) {
		self.chunks.retain(|_, chunk| !chunk.is_empty());
	}

	fn get_chunk_position_for_cube_position(point: Point4<i32>) -> Point4<i32> {
		(
			get_chunk_coordinate_for_cube_coordinate(point.0),
			get_chunk_coordinate_for_cube_coordinate(point.1),
			get_chunk_coordinate_for_cube_coordinate(point.2),
			point.3,
		)
	}

	fn get_chunk_inner_position_for_cube_position(point: Point4<i32>) -> Point3<usize> {
		(
			get_chunk_inner_coordinate_for_cube_coordinate(point.0),
			get_chunk_inner_coordinate_for_cube_coordinate(point.1),
			get_chunk_inner_coordinate_for_cube_coordinate(point.2),
		)
	}

	pub fn set_cube_at(&mut self, point: Point4<i32>, cube: bool) {
		let chunk_point = Self::get_chunk_position_for_cube_position(point);
		let chunk_inner_point = Self::get_chunk_inner_position_for_cube_position(point);
		match self.chunks.get_mut(&chunk_point) {
			Some(chunk) => {
				chunk.set_cube_at(chunk_inner_point, cube);
			}
			None => {
				let mut chunk = Chunk::default();
				chunk.set_cube_at(chunk_inner_point, cube);
				self.chunks.insert(chunk_point, chunk);
			}
		}
	}

	fn get_cube_at(&self, point: Point4<i32>) -> bool {
		let chunk_point = Self::get_chunk_position_for_cube_position(point);
		match self.chunks.get(&chunk_point) {
			Some(chunk) => {
				let chunk_inner_point = Self::get_chunk_inner_position_for_cube_position(point);
				chunk.get_cube_at(chunk_inner_point)
			}
			None => false,
		}
	}

	fn get_min_point(&self) -> Point4<i32> {
		(self.min_x(), self.min_y(), self.min_z(), self.min_w())
	}

	fn get_max_point(&self) -> Point4<i32> {
		(self.max_x(), self.max_y(), self.max_z(), self.max_w())
	}

	pub fn cycle(&mut self) {
		let mut new_grid = self.clone();
		let min_point = self.get_min_point();
		let max_point = self.get_max_point();
		for w in min_point.3 - 1..=max_point.3 + 1 {
			for z in min_point.2 - 1..=max_point.2 + 1 {
				for y in min_point.1 - 1..=max_point.1 + 1 {
					for x in min_point.0 - 1..=max_point.0 + 1 {
						let current_cube_position = (x, y, z, w);

						let number_of_neighbours =
							Self::get_point4_neighbours(current_cube_position)
								.filter(|neighbour| self.get_cube_at(*neighbour))
								.count();
						let is_current_cube_active = self.get_cube_at(current_cube_position);

						let new_active = if is_current_cube_active {
							number_of_neighbours == 2 || number_of_neighbours == 3
						} else {
							number_of_neighbours == 3
						};

						new_grid.set_cube_at(current_cube_position, new_active);
					}
				}
			}
		}
		self.chunks = new_grid.chunks;
		self.normalize();
	}

	fn get_point4_neighbours(point: Point4<i32>) -> impl std::iter::Iterator<Item = Point4<i32>> {
		(0..81).filter_map(move |i| {
			if i == 40 {
				None
			} else {
				let offset_x = (i % 3) - 1;
				let offset_y = (i / 3 % 3) - 1;
				let offset_z = (i / 9 % 3) - 1;
				let offset_w = (i / 27) - 1;
				Some((
					point.0 + offset_x,
					point.1 + offset_y,
					point.2 + offset_z,
					point.3 + offset_w,
				))
			}
		})
	}

	pub fn get_number_of_cubes(&self) -> usize {
		self.chunks
			.values()
			.map(|chunk| chunk.iter().count())
			.sum::<usize>()
	}
}

impl std::fmt::Display for Grid {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		if self.chunks.is_empty() {
			write!(f, "empty 4D grid")
		} else {
			let min_x = self.min_x();
			let max_x = self.max_x();
			let min_y = self.min_y();
			let max_y = self.max_y();
			let min_z = self.min_z();
			let max_z = self.max_z();
			let min_w = self.min_w();
			let max_w = self.max_w();

			writeln!(f, "offset: x {} y {}", min_x, min_y)?;

			for w in min_w..=max_w {
				for z in min_z..=max_z {
					writeln!(f, "depth: {} / w: {}", z, w)?;
					for y in min_y..=max_y {
						for x in min_x..=max_x {
							write!(
								f,
								"{}",
								if self.get_cube_at((x, y, z, w)) {
									'#'
								} else {
									'.'
								}
							)?;
						}
						writeln!(f)?;
					}
				}
			}
			Ok(())
		}
	}
}
