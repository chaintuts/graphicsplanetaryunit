/* This file contains the main entry point for the program, and initializes a GPU instance
*
* Author: Josh McIntyre
*/
mod gpu;
mod gpu_config;
mod vertex;
mod shapes;

pub fn main()
{
    gpu::gpu_main();
}

#[cfg(test)]
mod tests;