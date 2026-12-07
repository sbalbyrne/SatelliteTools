//! Main.rs
//! 
//! This is where the main function is and all functions connect to.
mod scriptgen;
mod shortutil;

use std::error::Error;
use std::fmt;
use std::thread::sleep;
use std::time::Duration;
use indicatif::{ProgressIterator, ProgressStyle};
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;
use inquire::{Select, Text};
use tracing_indicatif::IndicatifLayer;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// This is the main entry point to the entire program.
/// 
/// Asks for inputs, while guiding the user through all the potential choices.
fn main() -> CommandResult {
    // Creates a subscriber
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::TRACE)
        .finish();
    // Makes the subscriber default for tracing lib.
    let indicatif_layer = IndicatifLayer::new();

    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer().with_writer(indicatif_layer.get_stderr_writer()))
        .with(indicatif_layer)
        .init();
    //tracing::subscriber::set_global_default(subscriber).expect("Setting default subscriber failed");
    info!("Subscriber created");
    
    // List of options
    let options_list = vec![
        Command::new("Test Command", test_command),
        Command::new("Test Input", test_input),
    ];
    
    // Asks for user to select through list of choices
    let query = Select::new("Select a type", options_list).prompt()?;
    query.execute()?;
    Ok(())
}

type CommandResult = Result<(), Box<dyn Error>>;

#[derive(Debug)]
struct Command {
    name: String,
    action: fn() -> CommandResult,
}

impl Command {
    fn new(name: &str, action: fn() -> CommandResult) -> Self {
        Self {
            name: name.to_string(),
            action,
        }
    }

    fn execute(&self) -> CommandResult {
        (self.action)()
    }
}

impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f,"{}",self.name)
    }
}

fn test_command() -> CommandResult {
    let numbers = Text::new("Numbers:").prompt()?;
    let stv = numbers.split(",").collect::<Vec<&str>>();
    let _: Vec<_> = stv.iter().progress_with_style(ProgressStyle::default_bar()).map(|x| sleep(Duration::new(x.parse().unwrap(), 0))).collect();
    Ok(())
}

fn test_input() -> CommandResult {
    let number = Text::new("1").prompt()?;
    info!("test input with number {}", number);
    Ok(())
}