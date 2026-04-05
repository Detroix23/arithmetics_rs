//! # Arithmetics.
//! src/main.rs

use num;

mod fibonacci;

fn main() {
    println!("# Arithmetics.");

    let n1 = num::BigInt::parse_bytes(b"11111111111111111111111111111111111", 10).unwrap();
    let n2 = num::BigInt::parse_bytes(b"99999999999999999999999999999999999", 10).unwrap();
    let n3 = &n1 + &n2;

    println!(" 
  {} 
+ {} 
= {}", 
        n1, n2, n3
    );
}
