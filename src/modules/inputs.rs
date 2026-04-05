//! # Arithmetics.
//! src/modules/inputs.rs

use std::env;
use std::sync;
use std::sync::atomic;

use ctrlc;


pub fn var(name: &str, default: &str) -> String {
    match env::var(name) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("(!) main::main() No env value for `{}` ({}).", name, error);
            String::from(default)
        }
    }
}

/// Run a closure `code` until CTRL+C is pressed.
pub fn ctrlc_loop<F>(mut code: F) -> () 
where 
    F: FnMut() -> ()
{
    let running = sync::Arc::new(atomic::AtomicBool::new(true));
    let r = running.clone();

    ctrlc::set_handler(move || {
        r.store(false, atomic::Ordering::SeqCst);
    }).expect("Error setting Ctrl-C handler");

    println!("(?) Opened a loop. Terminate it with CTRL+C.");
    while running.load(atomic::Ordering::SeqCst) {
        code()
    }
    println!("(?) Loop terminated with CTRL+C.");
}