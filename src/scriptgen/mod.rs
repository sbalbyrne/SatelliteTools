use tracing::{debug, info};
use std::{env, fs};

pub fn init(altitudes: &[f32], eccentricities: &[f32], inclinations: &[f32]) -> std::io::Result<()> {
    info!("Initialized ingestor");

    // Put the GMAT template in template.script.
    let template = include_str!("template.script");
    fs::create_dir_all("generated")?;
    let gendir = env::current_dir()?.to_str().unwrap().to_owned().replace("\\","/") + "/generated";

    debug!("Generated directory: {}", gendir);

    let earth_radius_km = 6378.1363;
    let mut case = 1;

    for alt in altitudes {
        for ecc in eccentricities {
            for inc in inclinations {
                // Assuming all orbits are circular.
                let sma = (earth_radius_km + alt) / (1.0 - ecc);

                let case_id = format!("{case:03}");
                let script = template
                    .replace("{{SMA}}", &format!("{sma:.10}"))
                    .replace("{{ECC}}", &format!("{ecc:.10}"))
                    .replace("{{INC}}", &format!("{inc:.1}"))
                    .replace("{{CASE}}", &case_id)
                    .replace("{{GENDIR}}",&gendir);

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

pub fn cycler(t_alt: &[f32], t_ecc: &[f32], t_inc: &[f32]) {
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