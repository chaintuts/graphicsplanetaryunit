/* This file contains code for procedurally generate shapes
*
* Author: Josh McIntyre
*
*/
#![allow(unused)]

use cgmath;
use glam::{Vec2, Vec3};

use crate::{gpu_config, vertex::Vertex};

pub fn sphere_vertex(radius: f32, theta: f32, phi: f32) -> [f32; 3]
{
    let x = radius * theta.sin() * phi.cos();
    let y = radius * theta.cos();
    let z = radius * theta.sin() * phi.sin();

    return [x, y, z];
}

/* Generate an indexed UV sphere more efficiently
 * This approach will avoid duplicate vertices and use indexes to generate the triangles
 *
 */
pub fn generate_sphere(radius: f32, uslices: usize, vstacks:usize) -> (Vec<Vertex>, Vec<u16>, Vec<Vec3>, Vec<Vec2>)
{
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u16> = Vec::new();
    let mut normals: Vec<Vec3> = Vec::new();
    let mut uvs: Vec<Vec2> = Vec::new();

    // Generate vertices on the UV grid with a nested loop
    // Store only 1 calculated point on the grid
    // uslices for the latitude
    for u in 0..=uslices
    {
        // For each longitude band, change the color a bit so it's not all solid blue
        // Start the lightest at the pole, darken a bit to the equator,
        // then lighten gradually back to the pole
        //let modify = u as f32 * 0.007;
        let mut color = gpu_config::HALFBLUE_COLOR_VERTEX;
        //color[2] = color[2] - modify;

        // vstacks for longitude
        for v in 0..=vstacks
        {
            // Calculate theta and phi, theta1 and phi1 for the quad/rectangle
            let theta = std::f32::consts::PI * (u as f32 / uslices as f32);
            let phi = std::f32::consts::TAU * (v as f32 / vstacks as f32);

            let v0_vert = sphere_vertex(radius, theta, phi);

            // Calculate the normal for the sphere
            let normal = Vec3::from_array(v0_vert).normalize();

            normals.push(normal);

            // Texture space conventions are apparently opposite of the generation loop here
            // Intentionally using texture_u = $v stuff and texture_v = $u stuff here
            let texture_u = v as f32 / vstacks as f32;
            let texture_v = u as f32 / uslices as f32;
            let texture_uv = Vec2::from_array([1.0 - texture_u, texture_v]); // 1.0 - texture_u ensures U is in the correct orientation to avoid a mirrored texture

            uvs.push(texture_uv);

            // Using the vertex position/color data and normals, create the vertex
            let v0 = Vertex { position: v0_vert, color: color, normal: normal.to_array(), uv: texture_uv.to_array()};

            vertices.push(v0);


        }
    }

    // Create triangles using indices with points on the UV grid
    let vwidth = vstacks + 1;
    for u in 0..=uslices
    {
        // vstacks for longitude
        for v in 0..=vstacks
        {
            // Using the vertices in the UV grid, generate the 4 vertices for the rectangle
            // Use these to define the 2 triangles needed for drawing and push 6 total indices
            let v0 = (u * vwidth + v) as u16;
            let v1 = v0 + 1;
            let v2 = ((u + 1) * vwidth + v) as u16;
            let v3 = v2 + 1;

            indices.push(v0);
            indices.push(v2);
            indices.push(v1);

            indices.push(v1);
            indices.push(v2);
            indices.push(v3);
        }
    }

    return (vertices, indices, normals, uvs);

}

/* Generate a UV sphere where we generate the full 6 vertices per quad (rectangle)
* and 1 index per vertex. This is inefficient and generates a lot of duplicate vertices, but works
* We run out of indexes in the u16 space going much beyond 64x64
* Retaining this code for my mental model, but there's a better way
* 
*/
pub fn generate_sphere_raw(radius: f32, uslices: usize, vstacks:usize) -> (Vec<Vertex>, Vec<u16>)
{
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u16> = Vec::new();

    // Generate with a nested loop
    // uslices for the latitude
    for u in 0..uslices
    {
        // For each longitude band, change the color a bit so it's not all solid blue
        // Start the lightest at the pole, darken a bit to the equator,
        // then lighten gradually back to the pole
        // Now that texturing is available, leaving this for legacy purposes
        //let modify = u as f32 * 0.015;
        let mut color = gpu_config::BLUE_COLOR_VERTEX;
        //color[2] = color[2] - modify;

        // vstacks for longitude
        for v in 0..vstacks
        {
            // Calculate theta and phi, theta1 and phi1 for the quad/rectangle
            let theta = std::f32::consts::PI * (u as f32 / uslices as f32);
            let phi = std::f32::consts::TAU * (v as f32 / vstacks as f32);

            let theta1 = std::f32::consts::PI * ((u as f32 + 1.0) / uslices as f32);
            let phi1 = std::f32::consts::TAU * ((v as f32 + 1.0) / vstacks as f32);

            // Compute the 4 vertices for the rectangle (each corner)
            // Compute the raw vertex points for each, then put into a Vertex struct with color
            let v0_vert = sphere_vertex(radius, theta, phi);
            let v0 = Vertex { position: v0_vert, color: color, normal: Vec3::from_array(v0_vert).normalize().to_array(), uv: gpu_config::PLACEHOLDER_UV};

            let v1_vert = sphere_vertex(radius, theta1, phi);
            let v1 = Vertex { position: v1_vert, color: color, normal: Vec3::from_array(v1_vert).normalize().to_array(), uv: gpu_config::PLACEHOLDER_UV};

            let v2_vert = sphere_vertex(radius, theta1, phi1);
            let v2 = Vertex { position: v2_vert, color: color, normal: Vec3::from_array(v2_vert).normalize().to_array(), uv: gpu_config::PLACEHOLDER_UV};

            let v3_vert = sphere_vertex(radius, theta, phi1);
            let v3 = Vertex { position: v3_vert, color: color, normal: Vec3::from_array(v3_vert).normalize().to_array(), uv: gpu_config::PLACEHOLDER_UV};

            // To start with, build indices based on all vertices pushed to the vector
            // This doesn't save vertex space in memory, but it will allow us to use an index-based draw without pre-optimizing
            // Get the starting offset for the index this loop, then calculate the 6 new indices
            // This can be calculated here before we actually push the vertices
            let mut index_offset = vertices.len() as u16;

            for idx in 0..6
            {
                indices.push(index_offset + idx);
            }

            // Push the vertices in the order needed to draw the 2 triangles that comprise the rectangle
            vertices.push(v0);
            vertices.push(v1);
            vertices.push(v3);

            vertices.push(v1);
            vertices.push(v2);
            vertices.push(v3);

        }
    }

    return (vertices, indices);
}
