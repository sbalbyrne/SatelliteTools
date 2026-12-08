use inquire::{Select, Text};
use tracing::info;
use crate::commands::{Command, CommandResult};

mod spadwriter;
mod stl_handler;

pub(crate) fn init() -> CommandResult {
    let subcommands: Vec<Command> = vec![
      Command::new("Read STL", trigger_read_stl),
      Command::new("Write STL", spadwriter::test_spad),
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
    //let elev_parameters = elev_min_max_step();

    let test = ((azi_parameters.0)..(azi_parameters.1 + 1)).filter(|i| i % azi_parameters.2 == 0).collect::<Vec<_>>();

    for i in test {
        info!("{}", i);
    }

    Ok(())
}

