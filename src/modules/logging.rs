//! # Arithmetics.
//! src/modules/logging.rs

use std::time;

use chrono;

/// # `Logger` in the console.
pub struct Logger {
	rate: u128,
	last_log: time::Instant,
}

impl Logger {
	#[must_use]
	pub fn new(rate: u128) -> Logger {
		Logger {
			rate,
			last_log: time::Instant::now(),
		}
	}

	/// Print ignoring the `rate`, appended with a (*)
	pub fn title(self: &mut Self, message: String) -> () {
		let message: String = format!(
			"(*) [{}] {}", 
			chrono::Utc::now().format("%H:%M:%S"),
			message
		);
		println!("{}", message);
		self.last_log = time::Instant::now();
	}

	/// `println` to the console only if the last message was at least `rate` milliseconds ago.
	pub fn log(self: &mut Self, message: String) -> () {
		let elapsed: time::Duration = self.last_log.elapsed();
		if elapsed.as_millis() > self.rate {
			let message: String = format!(
				"[{}] {}", 
				chrono::Utc::now().format("%H:%M:%S"),
				message
			);
			println!("{}", message);
			self.last_log = time::Instant::now();
		} 
	}
}