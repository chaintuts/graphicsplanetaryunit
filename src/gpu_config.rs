/* Define a module with our graphics related constants for configurability and portability  
*
* Author: Josh McIntyre
*/
#![allow(unused)]

use glam::{Vec2, Vec3};

use crate::vertex::{self, Vertex};
use crate::shapes;

// General configuration-related structs and definitions 
pub struct ShapeConfig
{
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u16>,
    pub vertices_length: u32,
    pub indices_length: u32,
    pub normals: Option<Vec<Vec3>>,
    pub uvs: Option<Vec<Vec2>>,
    pub normals_length: Option<u32>,
    pub uvs_length: Option<u32>
}

/* This section contains some general constant definitions that may be useful for a user of this module
* We'll outline some primitive shapes with vertices and indices
* You can then set a shape to draw using the DRAW_VERTICES and DRAW_INDICES in the main user configurable section
*/

// Colors
pub const BLACK_COLOR: wgpu::Color = wgpu::Color 
{
    r: 0.00,
    g: 0.00,
    b: 0.00,
    a: 0.0
};

pub const BLUE_COLOR_VERTEX: [f32; 3] = [ 0.0, 0.0, 1.0];
pub const HALFBLUE_COLOR_VERTEX: [f32; 3] = [ 0.0, 0.0, 0.5];
pub const BLUEISH_COLOR_VERTEX: [f32; 3] = [ 0.0, 0.2, 0.8];
pub const BLUEGREEN_COLOR_VERTEX: [f32; 3] = [0.0, 0.5, 0.5];

// Textures
pub const EARTH_DAY_TEXTURE: &str = "target/debug/2k_earth_daymap.jpg";
pub const JUPITER_TEXTURE: &str = "target/debug/2k_jupiter.jpg";
pub const MARS_TEXTURE: &str = "target/debug/2k_mars.jpg";

// Lighting constants
pub const LIGHT_UNIFORM: vertex::LightUniform = vertex::LightUniform
{
    position: [1.0, 0.1, 0.1],
    _padding_p: 0,

    color: [1.0, 1.0, 1.0],
    _padding_c: 0
};

// Placeholder normal
pub const PLACEHOLDER_NORMAL: [f32; 3] = [0.0, 0.0, 1.0];
pub const PLACEHOLDER_UV: [f32; 2] = [0.0, 0.0];

// Shapes
pub const TRIANGLE_VERTICES: &[Vertex] = &[
    Vertex { position: [ 0.0, 0.5, 0.0 ], color: [ 1.0, 0.0, 0.0 ], normal: PLACEHOLDER_NORMAL, uv: PLACEHOLDER_UV },
    Vertex { position: [ -0.5, -0.5, 0.0 ], color: [ 0.0, 1.0, 0.0 ], normal: PLACEHOLDER_NORMAL, uv: PLACEHOLDER_UV },
    Vertex { position: [ 0.5, -0.5, 0.0 ], color: [ 0.0, 0.0, 1.0 ], normal: PLACEHOLDER_NORMAL, uv: PLACEHOLDER_UV },
];

pub const SQUARE_VERTICES: &[Vertex] = &[
    Vertex { position: [ -0.5, -0.5, 0.0 ], color: [ 0.0, 1.0, 0.0 ], normal: PLACEHOLDER_NORMAL, uv: PLACEHOLDER_UV },
    Vertex { position: [ 0.5, -0.5, 0.0 ], color: [ 0.0, 0.0, 1.0 ], normal: PLACEHOLDER_NORMAL, uv: PLACEHOLDER_UV },
    Vertex { position: [ -0.5, 0.5, 0.0 ], color: [ 1.0, 0.0, 0.0 ], normal: PLACEHOLDER_NORMAL, uv: PLACEHOLDER_UV },

    //Vertex { position: [ -0.5, 0.5, 0.0 ], color: [ 0.0, 0.0, 1.0 ], normal: PLACEHOLDER_NORMAL}, Not needed for indexed scheme, can reuse 2 and 1
    //Vertex { position: [ 0.5, -0.5, 0.0 ], color: [ 0.0, 1.0, 0.0 ], normal: PLACEHOLDER_NORMAL},
    Vertex { position: [ 0.5, 0.5, 0.0 ], color: [ 1.0, 0.0, 0.0 ], normal: PLACEHOLDER_NORMAL, uv: PLACEHOLDER_UV },

];

pub const PYRAMID_VERTICES: &[Vertex] = &[
    Vertex { position: [ 0.0, 0.5, 0.0 ], color: [ 1.0, 0.0, 0.0 ], normal: PLACEHOLDER_NORMAL, uv: PLACEHOLDER_UV },
    Vertex { position: [ -0.5, -0.5, 0.0 ], color: [ 0.0, 1.0, 0.0 ], normal: PLACEHOLDER_NORMAL, uv: PLACEHOLDER_UV },
    Vertex { position: [ 0.5, -0.5, 0.0 ], color: [ 0.0, 0.0, 1.0 ], normal: PLACEHOLDER_NORMAL, uv: PLACEHOLDER_UV },
    Vertex { position: [ 0.0, 0.0, 0.5 ], color: [ 0.0, 0.0, 1.0 ], normal: PLACEHOLDER_NORMAL, uv: PLACEHOLDER_UV }
];

pub const TRIANGLE_INDICES: &[u16] = &[
    0, 1, 2
];

pub const SQUARE_INDICES: &[u16] = &[
    0, 1, 2,
    2, 1, 3
];

pub const PYRAMID_INDICES: &[u16] = &[
    0, 2, 1,
    0, 3, 1,
    0, 2, 3,
    3, 1, 2
];

/* The main user configurable section - Set up desired shapes, colors, etc. here 
* The program requires these to be defined in order to intialize and render
*/
// Window related
pub const WINDOW_WIDTH: u32= 600;
pub const WINDOW_HEIGHT: u32 = 600;
pub const WINDOW_TEXT: &str = "Graphics Planetary Unit";

// Drawing related
pub const BACKGROUND_COLOR: wgpu::Color = BLACK_COLOR;

pub const ROTATION_ANGLE_START: f32 = 0.0;
pub const ROTATION_ANGLE_PER_FRAME: f32 = 0.01;
pub const ROTATION_FULLCIRCLE: f32 = 6.283185;

pub const DRAW_TEXTURE: &str = EARTH_DAY_TEXTURE;

/* User-configurable wrapper to return the desired shape
* ShapeConfig includes vertices, indices, and lengths for both
* Can use constant shapes or shape-generation functions
*/
pub fn get_configured_shape<'a>() -> ShapeConfig
{

    let (sphere_vertices, sphere_indices, sphere_normals, sphere_uvs) = shapes::generate_sphere(1.0, 64, 64);
    let vertices_length = sphere_vertices.len() as u32;
    let indices_length = sphere_indices.len() as u32;
    let normals_length = sphere_normals.len() as u32;
    let uvs_length = sphere_uvs.len() as u32;

    let shape_config = ShapeConfig
    {
        vertices: sphere_vertices,
        indices: sphere_indices,
        vertices_length: vertices_length,
        indices_length: indices_length,
        normals: Some(sphere_normals),
        uvs: Some(sphere_uvs),
        normals_length: Some(normals_length),
        uvs_length: Some(uvs_length)
    };

    return shape_config;
}
