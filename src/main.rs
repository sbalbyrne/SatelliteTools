//! Main.rs
//! 
//! This is where the main function is and all functions connect to.
mod scriptgen;
mod shortutil;

use std::any::Any;
use tracing::{error, info, Level};
use tracing_subscriber::FmtSubscriber;
use inquire::Select;

/// This is the main entry point to the entire program.
/// 
/// Asks for inputs, while guiding the user through all the potential choices.
fn main() {
    // Creates a subscriber
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::TRACE)
        .finish();
    // Makes the subscriber default for tracing lib.
    tracing::subscriber::set_global_default(subscriber).expect("Setting default subscriber failed");
    info!("Subscriber created");
    
    // List of options
    let options_list: Vec<&str> = vec!["Generate Script Files","Generate SPAD Files"];
    
    // Asks for user to select through list of choices
    let query = Select::new("Select a type", options_list.clone()).prompt();
}
