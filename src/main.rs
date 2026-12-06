//! Main.rs
//! 
//! This is where the main function is and all functions connect to.
mod scriptgen;
mod spadgen;
mod shortutil;

use std::any::Any;
use tracing::{error, info, Level};
use tracing_subscriber::FmtSubscriber;
use inquire::Select;
use crate::spadgen::generate_spads;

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
    match Select::new("Select a type", options_list).prompt() {
        Ok(choice) => {
            info!("Selected choice: {}", choice);
            if choice == "Generate Script Files" {
                info!("Generating template...");
                //TODO: Make this variable through inquire
                //TODO: Probably: let test: Vec<f32> = Vec::new();
                let t_alt = vec![400f32, 450f32, 500f32];
                let t_ecc = vec![0.00001f32, 0.0001f32, 0.001f32, 0.002f32, 0.005f32, 0.01f32];
                let t_inc = vec![80f32, 90f32, 98f32];

                scriptgen::init(&t_alt, &t_ecc, &t_inc).expect("Failed");
                scriptgen::latex_writer(&t_alt, &t_ecc, &t_inc);
                info!("Generated template.");
            }
            if choice == "Generate SPAD Files" {
                info!("Feature WIP");
                generate_spads();
            }
        }
        Err(_) => error!("There was an error in selecting an option."),
    }
}
