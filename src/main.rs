use pollster::FutureExt;

use crate::gpu::context::{run};

pub mod gpu;

fn main() -> Result<(), Box<dyn std::error::Error>>{
    env_logger::init();
    
    run().block_on()
}
