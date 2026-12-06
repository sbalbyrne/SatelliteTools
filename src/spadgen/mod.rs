//! Main entry for GMAT SPAD generation
mod srp;
mod drag;
mod stl_handler;
mod spadwriter;


/// Trigger for generating SPAD's
pub fn generate_spads() {
    //TODO: See if input file names can be changed
    //TODO: This entire system was not a good idea! Redesigning!
    //Probably have to rework the entire layout of files if this is the case
    srp::generate_srp_spad();
    drag::generate_drag_spad();
}
