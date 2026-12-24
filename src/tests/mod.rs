/* This file contains code for unit testing the PreheatedPerceptron functionality
*
* Author: Josh McIntyre
*/

use crate::shapes;

#[test]
fn test_uv_sphere()
{

	// Define test values for known UV sphere size
	let radius = 1.0;
	let u = 64;
	let v = 64;

	let known_vertices = 4225; // Will also be the same number for normals, uvs
	let known_indices = 25350;

	// Generate the sphere and validate
    let (sphere_vertices, sphere_indices, sphere_normals, sphere_uvs) = shapes::generate_sphere(radius, u, v);
    
	let vertices_length = sphere_vertices.len() as u32;
    let indices_length = sphere_indices.len() as u32;
    let normals_length = sphere_normals.len() as u32;
    let uvs_length = sphere_uvs.len() as u32;

	assert_eq!(vertices_length, known_vertices);
	assert_eq!(indices_length, known_indices);
	assert_eq!(normals_length, known_vertices);
	assert_eq!(uvs_length, known_vertices);

}