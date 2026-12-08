use std::error::Error;
use std::fmt;

pub(crate) type CommandResult = Result<(), Box<dyn Error>>;

#[derive(Debug)]
pub(crate) struct Command {
    name: String,
    action: fn() -> CommandResult,
}

impl Command {
    pub(crate) fn new(name: &str, action: fn() -> CommandResult) -> Self {
        Self {
            name: name.to_string(),
            action,
        }
    }

    pub(crate) fn execute(&self) -> CommandResult {
        (self.action)()
    }
}

impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f,"{}",self.name)
    }
}