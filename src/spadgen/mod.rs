mod srp;
mod drag;
mod stl_handler;
mod spadwriter;

pub fn generate_spads() {
    srp::generate_srp_spad();
    drag::generate_drag_spad();
}
