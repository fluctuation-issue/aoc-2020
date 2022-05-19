mod grid3;
pub use grid3::Grid as Grid3;
mod grid4;
pub use grid4::Grid as Grid4;

pub const CHUNK_SIZE: usize = 16;

#[derive(Copy, Clone)]
pub struct Chunk {
	cubes: [bool; CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE],
}

impl Chunk {
	fn iter(&self) -> impl std::iter::Iterator<Item = Point3<usize>> + '_ {
		(0..CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE).filter_map(|i| {
			let x = i % CHUNK_SIZE;
			let y = i / CHUNK_SIZE % CHUNK_SIZE;
			let z = i / CHUNK_SIZE / CHUNK_SIZE;
			if self.get_cube_at((x, y, z)) {
				Some((x, y, z))
			} else {
				None
			}
		})
	}

	fn get_cube_at(&self, point: Point3<usize>) -> bool {
		self.cubes[point.0 + point.1 * CHUNK_SIZE + point.2 * CHUNK_SIZE * CHUNK_SIZE]
	}

	fn set_cube_at(&mut self, point: Point3<usize>, cube: bool) {
		self.cubes[point.0 + point.1 * CHUNK_SIZE + point.2 * CHUNK_SIZE * CHUNK_SIZE] = cube;
	}

	fn is_empty(&self) -> bool {
		!self.cubes.iter().any(|cube| *cube)
	}
}

impl Default for Chunk {
	fn default() -> Self {
		Self {
			cubes: [false; CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE],
		}
	}
}

type Point3<T> = (T, T, T);
type Point4<T> = (T, T, T, T);

fn abs_modulus(a: i32, m: i32) -> i32 {
	((a % m) + m) % m
}

fn get_chunk_inner_coordinate_for_cube_coordinate(coordinate: i32) -> usize {
	abs_modulus(coordinate, CHUNK_SIZE as i32) as usize
}

fn get_chunk_coordinate_for_cube_coordinate(cube_coordinate: i32) -> i32 {
	if cube_coordinate < 0 {
		cube_coordinate / CHUNK_SIZE as i32 - 1
	} else {
		cube_coordinate / CHUNK_SIZE as i32
	}
}
