## General
____________

### Author
* Josh McIntyre

### Website
* jmcintyre.net

### Overview
* GraphicPlanetaryUnit is a 3D GPU Graphics demo that generates and renders a planet with lighting and real textures using wgpu

## Development
________________

### Git Workflow
* development for bugfixes and new features

### Building
* make build
Build the application - wraps `cargo build`
* make clean
Clean the build directory

### Features
* Sets up a GPU instance using Rust's wgpu (web GPU standard) library
* Features a 3D planet shape (or other shapes)
* Sphere is a procedurally generated UV sphere
* Includes basic lighting of one side of the planet (from the Sun)
* Includes real planet textures by Solar System Scope (INOVE) under the CC-BY license (see LICENSE.textures.txt)

### Requirements
* Requires Rust development tools
* Requires Rust crates specified in cargo.toml + dependencies
* Requires a GUI OS supported by WGPU

### Platforms
* Windows
* MacOSX
* Linux

## Usage
____________

### Command Line Usage
* Configure gpu_config.rs to your specification, and compile with `cargo build` or skip to `cargo run`
* Comes pre-configured with a procedurally generated 3D Earth with lighting and texture
* Ensure texture resources are in the appropriate configured directory in gpu_config.rs
* Run `cargo run` or `graphicsplanetaryunit.exe`
* The program will open a Window with a 3D rotating planet!
* Press X or the Escape key to exit

### Unit tests
* Run `cargo test`
