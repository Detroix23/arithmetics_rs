//! # Arithmetics.
//! src/main.rs

use std::path;
use dotenv;

mod modules;
mod fibonacci;

fn main() {
    println!("# Arithmetics.");

    dotenv::dotenv()
        .expect("(X) main() Failed to read `.env`.");

    let result_path_string: String = modules::inputs::var("RESULT_PATH_FIBONACCI", ".");
    let result_path = path::PathBuf::from(result_path_string);

    println!("{:?}", result_path);

    fibonacci::tests::iterations1(result_path);
}
