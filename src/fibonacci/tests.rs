//! # Arithmetics.
//! src/fibonacci/tests.rs

use std::path;

use super::sequence;

pub fn basic1(write_path: path::PathBuf) -> () {
	let mut s1 = sequence::FibonacciIterative::new(write_path, true);

	for _ in 0..100 {
		let rank = s1.get_rank();
		let value = s1.compute_one();
		println!("F({}) = {}", rank, value);
	}
}
