use glam::{Vec2, Vec3};
use inquire::{Select, Text};
use tracing::{debug, info};
use crate::commands::{Command, CommandResult};

mod spadwriter;
mod stl_handler;

struct Grid {
    width: usize,
    height: usize,
}

struct GridIter {
    index: usize,
    len: usize
}

impl Grid {
    fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }

    fn size(&self) -> usize {
        self.width * self.height
    }
}

impl Iterator for GridIter {
    type Item = usize;
    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.len {
            return None;
        }

        let index = self.index;
        self.index += 1;
        Some(index)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.len - self.index;
        (remaining, Some(remaining))
    }
}

pub fn init() -> CommandResult {
    let subcommands: Vec<Command> = vec![
      Command::new("Read STL", trigger_read_stl),
      Command::new("Write SPAD", spadwriter::test_spad),
      Command::new("Azi Elev Test Function",azi_elev_iter),
      Command::new("Raycast test function",do_raycast)
    ];

    let sub_query = Select::new("Select a type", subcommands).prompt()?;
    sub_query.execute()?;
    Ok(())
}

fn trigger_read_stl() -> CommandResult {
    stl_handler::read_stl(&Text::new("What STL file are you trying to read?").with_help_message("Named stl file in stl folder").with_placeholder("file.stl").prompt()?);
    Ok(())
}

pub fn azi_elev_iter() -> CommandResult {
    let azi_parameters = spadwriter::azi_min_max_step();
    let elev_parameters = spadwriter::elev_min_max_step();

    for i in azi_parameters {
        info!("{}", i);
    }
    for i in elev_parameters {
        info!("{}", i);
    }

    Ok(())
}

fn do_raycast() -> CommandResult {
    let screen = Grid::new(600,400);

    for cell in 0..screen.size() {
        
        debug!("{}", cell);
    }

    Ok(())
}

fn raycast(r_s: Vec3, grid: Grid) -> f64 {
    // T=

    let ng = Vec2::new(600f32,400f32);
    for i in 0..(grid.width*grid.height-1) {
        debug!("{}",i)
    }
    let mut a_srp: f64 = 0f64;

    a_srp

}

