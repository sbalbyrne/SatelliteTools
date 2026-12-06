//! Generates GMAT Scripts with input parameters

use tracing::{debug, info};
use std::{fs};
use crate::shortutil::current_dir;

/// Entrypoint for the script generator. Uses template.script as a template.
/// 
/// Input: Altitudes, Eccentricities, Inclinations
///
/// Output: Result
pub fn init(altitudes: &[f32], eccentricities: &[f32], inclinations: &[f32]) -> std::io::Result<()> {
    info!("Initialized ingestor");

    // The GMAT template is in template.script.
    let template = include_str!("template.script");
    // Create/fail the path to generated
    fs::create_dir_all("generated")?;
    // Get the directory called generated.
    let generated_directory = current_dir() + "/generated";

    debug!("Generated directory: {}", generated_directory);

    // Earth radius
    let earth_radius_km = 6378.1363;
    // Case intializer
    let mut case = 1;

    
    //TODO: See if this horror can be fixed.
    for alt in altitudes {
        for ecc in eccentricities {
            for inc in inclinations {
                // Assuming all orbits are ecc>0.
                let sma = (earth_radius_km + alt) / (1.0 - ecc);

                let case_id = format!("{case:03}");
                let script = template
                    .replace("{{SMA}}", &format!("{sma:.10}"))
                    .replace("{{ECC}}", &format!("{ecc:.10}"))
                    .replace("{{INC}}", &format!("{inc:.1}"))
                    .replace("{{CASE}}", &case_id)
                    .replace("{{GENDIR}}",&generated_directory);

                let filename = format!("generated/case_{case_id}.script");
                fs::write(&filename, script)?;

                debug!(
                    "Wrote {filename}: altitude={alt}, ecc={ecc}, inc={inc}"
                );

                case += 1;
            }
        }
    }

    Ok(())
}


/// A LaTeX writer for the iterator.
/// Result can be copy-pasted into Word or TeX files.
/// 
/// Input: Altitudes, Eccentricities, Inclinations
/// Output: print to standard out. else: null.
pub fn latex_writer(t_alt: &[f32], t_ecc: &[f32], t_inc: &[f32]) {
    let mut x = 1;

    for alt in t_alt {
        for ecc in t_ecc {
            for inc in t_inc {
                print!("\\text{{X {}}} & \\text{{Alt {} km}} & \\text{{Ecc {}}} & \\text{{Inc {} degs}} \\\\ ", x, alt, ecc, inc);
                x += 1;
            }
        }
    }

    println!(" ");
}