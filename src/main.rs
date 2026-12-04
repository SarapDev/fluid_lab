use pollster::FutureExt;

use crate::gpu::{context::run, lbm_cpu::Lattice};

pub mod gpu;

fn main() -> Result<(), Box<dyn std::error::Error>>{
    env_logger::init();

    let lattice = Lattice::new([100,100], [0.0, 0.0], 1.0);
    
    run().block_on()
}
