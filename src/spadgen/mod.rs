use inquire::{Select, Text};
use tracing::info;
use crate::commands::{Command, CommandResult};

mod spadwriter;
mod stl_handler;

pub fn init() -> CommandResult {
    let subcommands: Vec<Command> = vec![
      Command::new("Read STL", trigger_read_stl),
      Command::new("Write SPAD", spadwriter::test_spad),
      Command::new("Azi Elev Test Function",azi_elev_iter),
    ];

    let sub_query = Select::new("Select a type", subcommands).prompt()?;
    sub_query.execute()?;
    Ok(())
}

fn trigger_read_stl() -> CommandResult {
    stl_handler::read_stl(&Text::new("What STL file are you trying to read?").with_help_message("Named stl file in stl folder").with_placeholder("file.stl").prompt()?);
    Ok(())
}

pub fn azi_elev_iter() -> CommandResult {
    let azi_parameters = spadwriter::azi_min_max_step();
    let elev_parameters = spadwriter::elev_min_max_step();

    for i in azi_parameters {
        info!("{}", i);
    }
    for i in elev_parameters {
        info!("{}", i);
    }

    Ok(())
}

