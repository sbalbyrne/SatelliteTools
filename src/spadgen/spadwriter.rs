use crate::utils;
use std::fs;
use tracing::{debug, info};
use utils::current_dir;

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