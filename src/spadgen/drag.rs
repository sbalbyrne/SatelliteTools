//! Calculating Aerodynamic forces and torque
//! Raycast and Raytrace methods
//! 
//! WIP

/// Used to calculate the forces on seen tri's
/// 
/// Using AAS 20-481
/// 
/// Adapted with:
/// NASA CR-193394,
/// LMSC-448514,
/// NASA SP-8058
pub fn generate_drag_spad() {
    let body = super::stl_handler::read_stl("wholeobj.stl");
}