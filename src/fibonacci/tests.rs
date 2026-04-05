//! # Arithmetics.
//! src/fibonacci/tests.rs

use std::path;

use num::BigUint;

use super::sequence;

/// # Test: Fibonacci.
/// Manual loop.
#[allow(dead_code)]
pub fn manual_loop(write_path: path::PathBuf) -> () {
	let mut s = sequence::FibonacciIterative::new(
		"fib_iterative_manual".to_string(),
		write_path, 
		true,
		1000,
	);

	for _ in 0..100 {
		let rank = s.get_rank();
		let value = s.compute_one();
		println!("F({}) = {}", rank, value);
	}
}

/// # Test: Fibonacci.
/// Iterations 1.
#[allow(dead_code)]
pub fn iterations1(write_path: path::PathBuf) -> () {
	let mut s = sequence::FibonacciIterative::new(
		"fib_iter".to_string(),
		write_path, 
		true,
		1000,
	);

	s.compute_iterations(BigUint::from_slice(&[1000]));
}

/// # Test: Fibonacci.
/// Infinite 1.
#[allow(dead_code)]
pub fn infinite1(write_path: path::PathBuf) -> () {
	let mut s = sequence::FibonacciIterative::new(
		"fib_iter".to_string(),
		write_path, 
		true,
		1000,
	);

	s.compute_infinite();
}