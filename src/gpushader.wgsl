/* This file contains shaders for rendering geometric primitives using the gpu
*
* Author: Josh McIntyre
*/

//const ITEM_COLOR = vec4<f32>(0.5, 0.2, 0.5, 1.0);

// Contribution of ambient light
const LIGHT_AMBIENT = 0.10;

// Structs for vertex and uniform data
struct VertexInput
{
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) normal: vec3<f32>,
    @location(3) uv: vec2<f32>
}

struct VertexOutput
{
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>
};

struct Uniforms
{
    transform: mat4x4<f32>,
    model: mat4x4<f32>
};

struct LightUniforms
{
    position: vec3<f32>,
    color: vec3<f32>
};

// Bindings
@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

@group(1) @binding(0)
var<uniform> light_uniforms: LightUniforms;

@group(2) @binding(0)
var texture: texture_2d<f32>;

@group(2) @binding(1)
var texture_sampler: sampler;

// Shaders
@vertex
fn vs_main(model: VertexInput) -> VertexOutput
{
    var vout: VertexOutput;

    // Transform the vertices based on the uniform buffer - for rotation effects and other effects
    vout.color = model.color;
    vout.clip_position = uniforms.transform * vec4<f32>(model.position, 1.0);

    // Transform normals, uv as well for lighting and texture
    vout.normal = (uniforms.model * vec4<f32>(model.normal, 0.0)).xyz;
    vout.uv = model.uv;

    return vout;
}

@fragment
fn fs_main(vin: VertexOutput) -> @location(0) vec4<f32>
{

    // Normalize and calculate the light direction
    let normal = normalize(vin.normal);
    let light_direction = normalize(light_uniforms.position);

    // Get the texture color
    let texture_color = textureSample(texture, texture_sampler, vin.uv);

    // Calculate lighting values
    // Use diffuse lighting as well as ambient
    let diffuse = max(dot(normal, light_direction), 0.0);
    let ambient = LIGHT_AMBIENT;

    let brightness = ambient + ((1.0 - LIGHT_AMBIENT) * diffuse);

    // Calculate the final color using the input colors, the light uniform, and calculated brightness
    let final_color = texture_color.rgb * light_uniforms.color * brightness;

    let vout: vec4<f32> = vec4<f32>(final_color, 1.0);

    return vout;
}