//! Generates GMAT Scripts with input parameters

use tracing::{debug, info};
use std::{fs};
use inquire::{Confirm, Text};
use crate::commands::CommandResult;
use crate::shortutil::current_dir;

/// Entrypoint for the script generator. Uses template.script as a template.
/// 
/// Input: Altitudes, Eccentricities, Inclinations
///
/// Output: Result
pub fn init() -> CommandResult {
    info!("Initialized ingestor");
    let altitudes: Vec<f64> = Text::new("What are the desired altitudes?").with_placeholder("List with comma separated values no spaces").with_help_message("Example: 400,450,500").prompt()?.split(",").map(|x| x.parse::<f64>().unwrap()).collect();
    let eccentricities: Vec<f64> = Text::new("What are the desired eccentricities?").with_placeholder("List with comma separated values no spaces").with_help_message("Example: 0.00001,0.0001,0.001").prompt()?.split(",").map(|x| x.parse::<f64>().unwrap()).collect();
    let inclinations: Vec<f64> = Text::new("What are the desired inclinations?").with_placeholder("List with comma separated values no spaces").with_help_message("Example: 85,90,95").prompt()?.split(",").map(|x| x.parse::<f64>().unwrap()).collect();

    // The GMAT template is in template.script.
    let template = include_str!("template.script");
    // Create/fail the path to generated
    fs::create_dir_all("generated")?;
    // Get the directory called generated.
    let generated_directory = current_dir() + "/generated";

    debug!("Generated directory: {}", generated_directory);

    // Earth radius
    let earth_radius_km = 6378.1363;
    // Case initializer
    let mut case = 1;

    
    //TODO: See if this horror can be fixed.
    for alt in altitudes.clone() {
        for ecc in eccentricities.clone() {
            for inc in inclinations.clone() {
                // Assuming all orbits are ecc>0.
                let sma = (earth_radius_km + alt) / (1.0 - ecc);

                let case_id = format!("{case:03}");
                let script = template
                    .replace("{{SMA}}", &format!("{sma:.6}").trim_end_matches("0").trim_end_matches("."))
                    .replace("{{ECC}}", &format!("{ecc:.6}").trim_end_matches("0").trim_end_matches("."))
                    .replace("{{INC}}", &format!("{inc:.1}").trim_end_matches("0").trim_end_matches("."))
                    .replace("{{CASE}}", &case_id)
                    .replace("{{GENDIR}}", &generated_directory);

                let filename = format!("generated/case_{case_id}.script");
                fs::write(&filename, script)?;

                debug!(
                    "Wrote {filename}: altitude={alt}, ecc={ecc}, inc={inc}"
                );

                case += 1;
            }
        }
    }

    if Confirm::new("LaTeX template needed?").with_help_message("y/n").prompt()? {
        latex_writer(altitudes,eccentricities,inclinations);
    }

    Ok(())
}


/// A LaTeX writer for the iterator.
/// Result can be copy-pasted into Word or TeX files.
/// 
/// Input: Altitudes, Eccentricities, Inclinations
/// Output: print to standard out. else: null.
pub fn latex_writer(t_alt: Vec<f64>, t_ecc: Vec<f64>, t_inc: Vec<f64>) {
    let mut x = 1;

    print!("\\begin{{matrix}}");
    for alt in t_alt.clone() {
        for ecc in t_ecc.clone() {
            for inc in t_inc.clone() {
                print!("\\text{{X {}}} & \\text{{Alt {} km}} & \\text{{Ecc {}}} & \\text{{Inc {} degs}} \\\\ ", x, alt, ecc, inc);
                x += 1;
            }
        }
    }
    print!("\\end{{matrix}}");

    println!(" ");
}

/// A Makefile writer
///
/// Part of the CommandResult system
pub(crate) fn makefile_writer() -> CommandResult {
    fs::create_dir_all("generated")?;

    let makefile = include_str!("Makefile");
    let filename = "generated/Makefile".to_string();

    fs::write(&filename, makefile)?;

    Ok(())
}