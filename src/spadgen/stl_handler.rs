use std::fs;
use std::fs::File;
use std::io::BufReader;
use glam::DVec3;
use tracing::{debug, info};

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

    let stl_directory = super::super::utils::currentDir() + "/stl";

    let mut stl_file = BufReader::new(File::open(stl_directory+"/input.stl")?);
    let stl = stl_io::read_stl(&mut stl_file)?;

    let mut mesh = Vec::with_capacity(stl.faces.len());
    let mut max_radius_sq: f64 = 0.0;

    for face in &stl.faces {
        let v0 = DVec3::from_array(stl.vertices[face.vertices[0]].0.map(|x| x as f64));
        let v1 = DVec3::from_array(stl.vertices[face.vertices[1]].0.map(|x| x as f64));
        let v2 = DVec3::from_array(stl.vertices[face.vertices[2]].0.map(|x| x as f64));

        let normal = (v1 - v0).cross(v2 - v0).normalize_or_zero();
        if normal.length_squared() > 0.0 {
            for v in [v0, v1, v2] {
                max_radius_sq = max_radius_sq.max(v.length_squared());
            }
            mesh.push(Triangle { v0, v1, v2, normal });
        }
    }

    for mesh_tri in mesh {
        debug!("Mesh {:?}", mesh_tri);
    }


    Ok(())
}