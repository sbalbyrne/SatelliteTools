//! Main.rs
//! 
//! This is where the main function is and all functions connect to.
mod scriptgen;
mod shortutil;

use std::error::Error;
use std::fmt;
use tracing::{debug, error, info, warn, Level};
use tracing_subscriber::FmtSubscriber;
use inquire::{Select, Text};

/// This is the main entry point to the entire program.
/// 
/// Asks for inputs, while guiding the user through all the potential choices.
fn main() -> CommandResult {
    // Creates a subscriber
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::TRACE)
        .finish();
    // Makes the subscriber default for tracing lib.
    tracing::subscriber::set_global_default(subscriber).expect("Setting default subscriber failed");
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
    info!("test command");
    debug!("test command");
    error!("test command");
    warn!("test command");
    Ok(())
}

fn test_input() -> CommandResult {
    let number = Text::new("1").prompt()?;
    info!("test input with number {}", number);
    Ok(())
}