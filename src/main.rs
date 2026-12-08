//! Main.rs
//! 
//! This is where the main function is and all functions connect to.
mod scriptgen;
mod shortutil;
mod commands;

use commands::{Command, CommandResult};
use tracing::{info, warn};
use inquire::{Select, Text};
use tracing_indicatif::IndicatifLayer;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// This is the main entry point to the entire program.
/// 
/// Asks for inputs, while guiding the user through all the potential choices.
fn main() -> CommandResult {
    // Creates a subscriber
    //let subscriber = FmtSubscriber::builder()
    //    .with_max_level(Level::TRACE)
    //    .finish();
    // Makes the subscriber default for tracing lib.
    let indicatif_layer = IndicatifLayer::new();

    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer().with_writer(indicatif_layer.get_stderr_writer()))
        .with(indicatif_layer)
        .init();
    //tracing::subscriber::set_global_default(subscriber).expect("Setting default subscriber failed");
    info!("Subscriber created");
    
    // List of options
    let options_list: Vec<Command> = vec![
        Command::new("Make Scripts for GMAT", scriptgen::init),
        Command::new("Make Makefile for Scripts",scriptgen::makefile_writer),
        Command::new("Process Command Test", processing_str_to_f32),
        Command::new("Null Command Test", null_command),
    ];
    
    // Asks for user to select through list of choices
    let query = Select::new("Select a type", options_list).prompt()?;
    query.execute()?;
    Ok(())
}

fn null_command() -> CommandResult {
    warn!("This command is currently broken!");
    Ok(())
}

fn processing_str_to_f32() -> CommandResult {
    let query = Text::new("Input comma separated values: ").prompt()?;
    let nums: Vec<f32> = query.split(",").map(|x| x.parse::<f32>().unwrap()).collect();

    let nums_convert: Vec<f32> = Text::new("test").prompt()?.split(",").map(|x| x.parse::<f32>().unwrap()).collect();
    info!("Number of values: {}", nums.len());
    nums.iter().for_each(|x| info!("Values: {}", x));
    Ok(())
}