//! Handles the stl input
//! 
//! This might require a refactor in future to reflect potential need for .obj files

use std::fs;
use std::fs::File;
use std::io::BufReader;
use bvh::aabb::{Aabb, Bounded};
use glam::DVec3;
use nalgebra::{Point, Point3, Vector3};
use tracing::{debug};
use crate::shortutil;

/// Triangle struct
#[derive(Debug,Clone,Copy)]
pub struct Triangle {
    v0: DVec3,
    v1: DVec3,
    v2: DVec3,
    normal: DVec3,
}

/// Holds material properties, as well as SRP and AeroDrag info
/// 
/// This could be implemented in a different way (using a .mtl file to describe material properties).
/// This however would need a switch from .stl to .obj
/// 
/// WIP
#[derive(Debug,Clone,Copy)]
struct Material {
    // Reflectivity
    // Specular + Diffuse + Alpha = 1
    rho_s: f64,
    rho_d: f64,
    //TODO: Figure out how the drag portion works
    sigma_n: f32,
    sigma_t: f32,
    //TODO: Do I need density?
    density: f32,
}

/// This reads a .stl file and outputs a vector of triangles.
pub fn read_stl(target_stl: &str) -> Vec<Triangle> {
    fs::create_dir_all("stl").err();

    let stl_directory = shortutil::current_dir() + "/stl";

    let mut stl_file = BufReader::new(File::open(stl_directory+"/"+target_stl).expect(&format!("Failed to load {}",target_stl)));
    let stl = stl_io::read_stl(&mut stl_file).unwrap();

    let mut mesh = Vec::with_capacity(stl.faces.len());
    let mut max_radius_sq: f64 = 0.0;

    let other_stl = stl.vertices.clone();

    debug!("Verts {:?}",other_stl);

    let test_stl: Vec<[f32; 3]> = other_stl.into_iter().map(|v| v.0).collect();

    let mut test_points = Vec::with_capacity(test_stl.len());

    for x in test_stl {
        test_points.push(Point3::from_slice(&x));
    };

    debug!("Test stl {:?}",test_points);

    debug!("Faces {:?}",stl.faces.clone());
    
    // Monstrosity of triangles. There are probably better ways to handle this...
    for face in &stl.faces {
        let test = face.vertices;
        debug!("{:?}", face);

        let a = Point3::new(test[0], test[1], test[2]);
        debug!("{}",a);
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
    
    //TODO: Remove test functions
    //Test function here
    let x= mesh.iter();
    x.for_each(|triangle| {
        debug!("Mesh Tri: {:?}", triangle);
    });

    //Nor here
    debug!("Total Tri's: {}", mesh.clone().len());

    mesh
}