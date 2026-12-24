/* This file contains defines for vertex handling in our rendering code 
*
* Author: Josh McIntyre
*/

use crate::gpu_config;

/* Some defines for vertex handling */
#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex
{
    pub position: [f32; 3],
    pub color: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2]
}

impl Vertex
{
    pub fn desc() -> wgpu::VertexBufferLayout<'static>
    {
        wgpu::VertexBufferLayout
        {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute
                {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x3
                },
                wgpu::VertexAttribute
                {
                    offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x3
                },
                wgpu::VertexAttribute
                {
                    offset: (std::mem::size_of::<[f32; 3]>() * 2) as wgpu::BufferAddress,
                    shader_location: 2,
                    format: wgpu::VertexFormat::Float32x3
                },
                wgpu::VertexAttribute
                {
                    offset: (std::mem::size_of::<[f32; 3]>() * 3) as wgpu::BufferAddress,
                    shader_location: 3,
                    format: wgpu::VertexFormat::Float32x2
                },
            ]
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Uniforms
{
    pub transform: [[f32; 4]; 4],
    pub model: [[f32; 4]; 4]
}

pub struct Camera
{
    pub view: glam::Mat4,
    pub projection: glam::Mat4
}

impl Camera
{
    pub fn new() -> Self
    {
        // User configurable - move this around to change what part of the planet/globe/other shape you'd like to see
        let view = glam::camera::rh::view::look_at_mat4(
            glam::Vec3::new(0.0, 1.0, 3.0),
            glam::Vec3::ZERO,
            glam::Vec3::Y
        );

        let projection = glam::camera::rh::proj::directx::perspective(
            45.0_f32.to_radians(),
            gpu_config::WINDOW_WIDTH as f32 / gpu_config::WINDOW_HEIGHT as f32,
            0.1,
            100.0
        );

        Self
        {
            view,
            projection
        }
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct LightUniform
{
    pub position: [f32; 3],
    pub _padding_p: u32,

    pub color: [f32; 3],
    pub _padding_c: u32
}