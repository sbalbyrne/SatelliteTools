mod scriptgen;
mod spadgen;
mod utils;

use tracing::{error, info, Level};
use tracing_subscriber::FmtSubscriber;
use inquire::Select;
use crate::spadgen::generate_spads;

fn main() {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::TRACE)
        .finish();

    tracing::subscriber::set_global_default(subscriber).expect("Setting default subscriber failed");
    info!("Program loaded successfully.");


    let options_list: Vec<&str> = vec!["Generate Script Files","Generate SPAD Files"];

    match Select::new("Select a type", options_list).prompt() {
        Ok(choice) => {
            info!("Selected choice: {}", choice);
            if choice == "Generate Script Files" {
                info!("Generating template...");
                let t_alt = vec![400f32, 450f32, 500f32];
                let t_ecc = vec![0.00001f32, 0.0001f32, 0.001f32, 0.002f32, 0.005f32, 0.01f32];
                let t_inc = vec![80f32, 90f32, 98f32];

                scriptgen::init(&t_alt, &t_ecc, &t_inc).expect("Failed");
                scriptgen::cycler(&t_alt, &t_ecc, &t_inc);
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
