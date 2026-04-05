//! # Arithmetics.
//! src/modules/inputs.rs

use std::env;

pub fn var(name: &str, default: &str) -> String {
    match env::var(name) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("(!) main::main() No env value for `{}` ({}).", name, error);
            String::from(default)
        }
    }
}
