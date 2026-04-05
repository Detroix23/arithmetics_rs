//! # Arithmetics.
//! src/fibonacci/sequence.rs

use std::{path, error};

use num::{BigUint, One};

use crate::modules::writer;

/// # `FibonacciIterative`: 
/// Sum of 2 inter-changing variables. 
/// Stores only `u2` (_u(n + 1)_) and `u1` (_u(n)_).
/// 
/// ## Maths.
/// Follow the classic Fibonacci sequence:
/// ```no_run
/// 	u(n + 2) = u(n + 1) + u(n)
/// ```
pub struct FibonacciIterative {
	rank: BigUint,
	u1: BigUint,
	u2: BigUint, 
	writer: writer::Writer,
	write_enabled: bool,
}

impl FibonacciIterative {
	pub fn new(write_path: path::PathBuf, write_enabled: bool) -> FibonacciIterative {
		let mut fibonacci = FibonacciIterative {
			rank: BigUint::parse_bytes(b"3", 10).unwrap(),
			u1: BigUint::one(),
			u2: BigUint::one(),
			writer: writer::Writer::new(
				writer::Strategy::PRESERVE,
				write_path,
			),
			write_enabled,
		};

		fibonacci
			.initialize_writer()
			.expect("(X) FibonacciIterative::new() Couldn't `initialize_writer`.");
		fibonacci
	}

	/// Create the `write_path` directory if didn't existed, 
	/// and save the the first `u1` `u2`.
	pub fn initialize_writer(self: &mut Self) -> Result<(), Box<dyn error::Error>> {
		self.writer.save_number(
			"fib".to_string(), 
			&BigUint::ZERO, 
			&BigUint::ZERO
		)?;
		self.writer.save_number(
			"fib".to_string(), 
			&(BigUint::parse_bytes(b"1", 10).unwrap()), 
			&self.u1,
		)?;
		self.writer.save_number(
			"fib".to_string(), 
			&(BigUint::parse_bytes(b"2", 10).unwrap()), 
			&self.u2,
		)?;

		Result::Ok(())
	}

	#[inline]
	pub fn get_rank(self: &Self) -> BigUint {
		self.rank.clone()
	}

	/// Compute one iteration, and increment the `rank`.
	#[inline]
	pub fn compute_one(self: &mut Self) -> &BigUint {
		let temp: BigUint = self.u2.clone();
		self.u2 += &self.u1;
		self.u1 = temp;

		if self.write_enabled {
			let write_result = self.writer.save_number("fib".to_string(), &self.rank, &self.u2);
			if let Result::Err(write_error) = write_result {
				println!("(X) FibonacciIterative.compute_one() Couldn't write rank={}, error={}", self.rank, write_error);
			};
		}
		self.rank += BigUint::one();
		&self.u2
	}

	pub fn compute_iterations(self: &mut Self, iterations: BigUint) -> &BigUint {
		let rank: BigUint = &self.rank + &iterations - BigUint::one();
		while self.rank < rank {
			self.compute_one();
		}

		self.compute_one()
	}
} 
