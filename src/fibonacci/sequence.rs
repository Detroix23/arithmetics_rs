//! # Arithmetics.
//! src/fibonacci/sequence.rs

use std::{error, path, time};

use num::{BigUint, One};

use crate::modules::{inputs, writer, logging};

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
	name: String,
	rank: BigUint,
	u1: BigUint,
	u2: BigUint, 
	writer: writer::Writer,
	/// To write in the `write_path` with `writer`.
	write_enabled: bool,
	/// Milliseconds between logs, `0` disable it.
	logger: logging::Logger,
}

impl FibonacciIterative {
	/// Instantiate a new `FibonacciIterative`.
	/// 
	/// Parameters:
	/// - `write_path`: Doesn't include Fibonacci directory itself. 
	pub fn new(
		name: String,
		write_path: path::PathBuf, 
		write_enabled: bool,
		log_frequency: u128,
	) -> FibonacciIterative {
		let name_clone: String = name.clone();

		let mut fibonacci: FibonacciIterative = FibonacciIterative {
			name,
			rank: BigUint::parse_bytes(b"3", 10).unwrap(),
			u1: BigUint::one(),
			u2: BigUint::one(),
			writer: writer::Writer::new(
				writer::Strategy::PRESERVE,
				write_path.join(name_clone),
			),
			write_enabled,
			logger: logging::Logger::new(log_frequency),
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
			self.name.clone(), 
			&BigUint::ZERO, 
			&BigUint::ZERO
		)?;
		self.writer.save_number(
			self.name.clone(), 
			&(BigUint::parse_bytes(b"1", 10).unwrap()), 
			&self.u1,
		)?;
		self.writer.save_number(
			self.name.clone(), 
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
			let write_result: Result<(), Box<dyn error::Error>> = self.writer.save_number(
				self.name.clone(), 
				&self.rank, 
				&self.u2
			);
			if let Result::Err(write_error) = write_result {
				println!("(X) FibonacciIterative.compute_one() Couldn't write rank={}, error={}", self.rank, write_error);
			};
		}
		self.rank += BigUint::one();
		&self.u2
	}

	/// Compute the fibonacci sequence for `iterations`.
	pub fn compute_iterations(self: &mut Self, iterations: BigUint) -> &BigUint {
		self.logger.title(format!("FibonacciIterative: starting i={} iterations", iterations));
		let start: time::Instant = time::Instant::now();
		let rank: BigUint = &self.rank + &iterations - BigUint::one();
		while self.rank < rank {
			let value: &BigUint = self.compute_one();
			let message: String = format!("{}", value); 
			self.logger.log(message);
		}

		let elapsed: time::Duration = start.elapsed();
		self.logger.title(format!(
			"FibonacciIterative: finished i={} iterations in {:.2}s", 
			iterations, elapsed.as_secs_f64()
		));
		self.compute_one()
	}

	/// Compute the fibonacci sequence for an infinite amount of time.
	pub fn compute_infinite(self: &mut Self) -> &BigUint {
		self.logger.title(format!("FibonacciIterative: starting i=∞ iterations."));
		let start: time::Instant = time::Instant::now();

		inputs::ctrlc_loop(|| {
			let value: &BigUint = self.compute_one();
			let message: String = format!("{}", value); 
			self.logger.log(message);
		});

		let elapsed: time::Duration = start.elapsed();
		self.logger.title(format!(
			"FibonacciIterative: terminated after {:.2}s", 
			elapsed.as_secs_f64()
		));
		self.compute_one()
	}
} 
