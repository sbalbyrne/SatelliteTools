use std::fs;
use glam::DVec3;

#[derive(Debug,Clone,Copy)]
struct Triangle {
    v0: DVec3,
    v1: DVec3,
    v2: DVec3,
    normal: DVec3,
}

#[derive(Debug,Clone,Copy)]
struct Material {
    // Reflectivity
    // Specular + Diffuse + Alpha = 1
    rho_s: f64,
    rho_d: f64,
    // Drag accommodation coeff.
    sigma_n: f32,
    sigma_t: f32,
}

pub fn read_stl() -> std::io::Result<()> {
    fs::create_dir_all("stl")?;

    Ok(())
}