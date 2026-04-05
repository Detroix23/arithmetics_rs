//! # Arithmetics.
//! src/modules/writer.rs

use std::{error, fs, io::Write, path};

use num::BigUint;

/// # Define a `Strategy` for `Writer`.
/// Available:
/// - `PRESERVE`,
/// - `OVERWRITE`.
pub enum Strategy {
	PRESERVE,
	OVERWRITE,
}

/// # File `Writer` in a fixed directory.
pub struct Writer {
	strategy: Strategy,
	directory: path::PathBuf,
	history: Vec<String>,
}

impl Writer {
	#[must_use]
	pub fn new(strategy: Strategy, directory: path::PathBuf) -> Writer {
		let writer = Writer { 
			strategy, 
			directory,
			history: Vec::new() 
		};

		if !writer.directory.is_dir() {
			fs::create_dir(&writer.directory)
				.expect("(X) Writer::new() Couldn't create missing directory for `directory`.");
		}
		
		writer
	}

	/// Write a number `value` in a single file named `{family}{rank}.number`.
	pub fn save_number(
		self: &mut Self,
		family: String, 
		rank: &BigUint,
		value: &BigUint,
	) -> Result<(), Box<dyn error::Error>> {
		let name: String = format!("{}{}.number", family, rank);
		let mut file: fs::File = fs::File::create(self.directory.join(&name))?;
		file.write_all(value.to_string().as_bytes())?;

		self.history.push(name);
		Result::Ok(())
	}
}
