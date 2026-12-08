//! Used to write the SRP and Atmospheric Drag files read by GMAT
//!
//! WIP

use crate::shortutil;
use std::fs;
use tracing::{debug, info};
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
    fs::create_dir_all("generated")?;
    let generated_directory = current_dir() + "/generated/spad";

    debug!("Generated directory: {}", generated_directory);

    let script = template
        .replace("{{SYSTEM_NAME}}", &system_name)
        .replace("{{CASE}}", &analysis_type);

    let filename = format!("generated/spad/case_{analysis_type}.spo");
    fs::write(&filename, script)?;

    debug!("Wrote {filename}");
    Ok(())
}

pub(crate) fn test_spad() -> CommandResult {
    info!("Testing spad");
    write_spad("Test Name".parse()?, "Aero".parse()?).expect("Unable to write SPAD");
    Ok(())
}