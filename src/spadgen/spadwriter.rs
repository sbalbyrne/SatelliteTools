//! Used to write the SRP and Atmospheric Drag files read by GMAT
//!
//! WIP

use crate::shortutil;
use std::fs;
use inquire::CustomType;
use tracing::{debug, error, info, warn};
use shortutil::current_dir;
use crate::commands::CommandResult;

/// Entrypoint for the GMAT formatted SPAD generator. Uses template.spo as a template.
///
/// Input: TODO: INPUT
///
/// Output: Result
pub fn write_spad(system_name: String, analysis_type: String) -> std::io::Result<()> {
    info!("Initialized ingestor");

    // Put the GMAT template in template.script.
    let template = include_str!("template.spo");
    fs::create_dir_all("generated/spad")?;
    let generated_directory = current_dir() + "/generated/spad";

    debug!("Generated directory: {}", generated_directory);

    let script = template
        .replace("{{SYSTEM_NAME}}", &system_name)
        .replace("{{PRESSURE}}", &analysis_type);

    let filename = format!("generated/spad/case_{analysis_type}.spo");
    fs::write(&filename, script)?;

    debug!("Wrote {filename}");
    Ok(())
}

pub fn test_spad() -> CommandResult {
    info!("Testing spad");
    write_spad("Test Name".parse()?, "Aero".parse()?).expect("Unable to write SPAD");
    Ok(())
}


pub fn azi_min_max_step() -> Vec<i16> {
    info!("Started collecting Azimuth");
    let min = CustomType::<i16>::new("What is the minimum desired azimuth?").prompt().unwrap();
    let max = CustomType::<i16>::new("What is the maximum desired azimuth?").prompt().unwrap();
    let step = CustomType::<i16>::new("What should the step be?").prompt().unwrap();

    info!("Finished collecting Azimuth");
    range_collector(div_check(min,max,step,false))
}

pub fn elev_min_max_step() -> Vec<i16> {
    info!("Started collecting Elevation");
    let min = CustomType::<i16>::new("What is the minimum desired elevation?").prompt().unwrap();
    let max = CustomType::<i16>::new("What is the maximum desired elevation?").prompt().unwrap();
    let step = CustomType::<i16>::new("What should the step be?").prompt().unwrap();

    info!("Finished collecting Elevation");
    range_collector(div_check(min,max,step,true))

}

fn div_check(min: i16, max: i16, step: i16, elev: bool) -> (i16,i16,i16) {
    if min>max {
        error!("Invalid input detected: Min is greater than Max");
        warn!("The program will not function as expected");
        return (-2i16,2i16,1i16)
    }
    if (min.abs()+max) % step == 0 {
        (min,max,step)
    } else {
        warn!("Invalid min/max step, does not divide cleanly.");
        info!("Setting defaults!");
        info!("Default is for elevation? {}", elev.to_string());
        if elev {
            (-90,90,5)
        } else {
            (-180,180,5)
        }
    }
}

fn range_collector(intake: (i16,i16,i16)) -> Vec<i16> {
    (intake.0..(intake.1 + 1)).filter(|i| i % intake.2 == 0).collect::<Vec<_>>()
}