/* This file contains code for rendering virtual planets with the GPU
*
* Author: Josh McIntyre
*/
#![allow(unused)]

use std::fmt::Error;
use glfw::
{
    Action,
    Context, 
    fail_on_errors,
    Glfw, 
    GlfwReceiver,
    Key,
    PWindow, 
    WindowEvent
};

use image;
use wgpu::{self, Trace, util::DeviceExt};

use crate::gpu_config::{self, ROTATION_ANGLE_PER_FRAME, ROTATION_ANGLE_START};
use crate::{gpu, vertex};
use crate::shapes;

/* A simple macro for conditional logging,
* to save from printing too much during high-volume function calls
*/
macro_rules! printlnif {
    ($flag: expr, $($arg:tt)*) => 
    {
        if $flag
        {
            println!($($arg)*);
        }
    };
}

// Struct to hold the depth buffer (z-buffer)
pub struct DepthBuffer
{
    pub texture: wgpu::Texture,
    pub texture_view: wgpu::TextureView
}

/* Define a GpuState struct and an implementation for that state
* In Rust, the "object oriented" approach uses composition over inheritance and such that C++ uses
* I'm not the best "object oriented" programmer, but just noting this for folks that may be new to this style of code
* We'll define the GpuState struct with our configuration iterms
* The impl below will define the behavior (functions) of this struct
* Another note to the reader because this is new to me: the 'a syntax
* means "for all lifetimes" - it essentially tells Rust's borrow checker to ensure that 
* the window reference will live as long as the struct at compile time...I think
*/
pub struct GpuState<'a>
{
    // GPU data
    instance: wgpu::Instance,
    surface: wgpu::Surface<'a>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: (i32, i32),
    window: &'a mut PWindow,
    render_pipeline: wgpu::RenderPipeline,

    // Buffers and drawing data
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    num_vertices: u32,
    num_indices: u32,
    num_normals: Option<u32>,
    num_uvs: Option<u32>,
    depth_buffer: DepthBuffer,
    uniforms: vertex::Uniforms,
    uniform_buffer: wgpu::Buffer,
    uniform_bind_group: wgpu::BindGroup,
    light_uniform: vertex::LightUniform,
    light_uniform_buffer: wgpu::Buffer,
    light_uniform_bind_group: wgpu::BindGroup,
    rotation_angle: f32,
    camera: vertex::Camera,
    texture: wgpu::Texture,
    texture_size: wgpu::Extent3d,
    img_raw: Vec<u8>,
    img_width: u32,
    img_height: u32,
    texture_sampler: wgpu::Sampler,
    texture_bind_group: wgpu::BindGroup,

    // Logging
    firstrender_log: bool
}

impl<'a> GpuState<'a>
{
    /* Constructor for the GpuState
    * This will take the GLFW window, and initialize GPU context such as the
    * adapter, device, and surface
    */
    async fn new(window: &'a mut PWindow) -> Self
    {
        println!("GPU State New: Starting up...");
        let size: (i32, i32) = window.get_size();

        let instance_descriptor = wgpu::InstanceDescriptor 
        {
            backends: wgpu::Backends::DX12, 
            backend_options: Default::default(),
            flags: Default::default(),
            memory_budget_thresholds: Default::default(),
            display: None
        };

        println!("GPU State New: Instance descriptor created, starting instance");

        let instance = wgpu::Instance::new(instance_descriptor);
        println!("GPU State New: Instance created");

        println!("GPU State New: Creating surface");
        let surface = instance.create_surface(window.render_context()).unwrap();
        println!("GPU State New: Surface created successfully");

        let adapter_descriptor = wgpu::RequestAdapterOptionsBase
        {
            power_preference: wgpu::PowerPreference::HighPerformance,//wgpu::PowerPreference::default(),
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            apply_limit_buckets: false
        };

        println!("GPU State New: Created adapter descriptor, creating adapter");
        let adapter = instance.request_adapter(&adapter_descriptor).await.unwrap();
        println!("GPU State New: Adapter created successfully");
        
        let adapter_info = adapter.get_info();
        println!("GPU State New: Adapter backend {:?}", adapter_info.backend);
        println!("GPU State New: Adapter device {:?}", adapter_info.device);
        println!("GPU State New: Adapter name {:?}", adapter_info.name);
        println!("GPU State New: Adapter device type {:?}", adapter_info.device_type);
        println!("GPU State New: Adapter driver {:?}", adapter_info.driver);
        println!("GPU State New: Adapter driver info {:?}", adapter_info.driver_info);


        let device_descriptor = wgpu::DeviceDescriptor
        {
            required_features: wgpu::Features::POLYGON_MODE_LINE,//wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            label: Some("GPU Device"),
            memory_hints: Default::default(),
            experimental_features: Default::default(),
            trace: Trace::Off
        };

        println!("GPU State New: Device descriptor created, creating device and queue");
        let (device, queue) = adapter.request_device(&device_descriptor).await.unwrap();
        println!("GPU State New: Device and queue created successfully");

        /* Following along with some existing boilerplate from amengede's WGPU tutorial
        * The massive function chain here is less than ideal, perhaps I'll find a way to make it easier to read
         */
        let surface_capabilities = surface.get_capabilities(&adapter);
        let surface_format = surface_capabilities.formats.iter().copied().filter(|f | f.is_srgb()).next().unwrap_or(surface_capabilities.formats[0]);

        let config = wgpu::SurfaceConfiguration
        {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.0 as u32,
            height: size.1 as u32,
            present_mode: wgpu::PresentMode::AutoVsync,//surface_capabilities.present_modes[0],
            alpha_mode: surface_capabilities.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto
        };

        println!("GPU State New: Created surface capabilities and format, configuring surface");
        surface.configure(&device, &config);
        println!("GPU State New: surface configured successfully");

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor
        {
            label: Some("GPU shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("gpushader.wgsl").into())
        });
        println!("GPU State New: Shader loaded - GPU shader");

        // Create the uniform buffer for transformations
        let uniforms: vertex::Uniforms = vertex::Uniforms
        {
            transform: glam::Mat4::IDENTITY.to_cols_array_2d(),
            model: glam::Mat4::IDENTITY.to_cols_array_2d()
        };

        let uniform_data = [uniforms];

        println!("GPU State New: Creating uniform buffer");
        let uniform_buffer_descriptor = wgpu::util::BufferInitDescriptor
        {
            label: Some("Uniform buffer"),
            contents: bytemuck::cast_slice(&uniform_data),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST
        };

        let uniform_buffer = device.create_buffer_init(&uniform_buffer_descriptor);
        println!("GPU State New: Created uniform buffer");

        // Set up the binding for the uniform buffer
        println!("GPU State New: Create uniform buffer bind group");
        let uniform_bind_layout = wgpu::BindGroupLayoutEntry
        {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX,
            ty: wgpu::BindingType::Buffer 
            { 
                ty: wgpu::BufferBindingType::Uniform, 
                has_dynamic_offset: false,
                min_binding_size: None
            },
            count: None
        };

        let uniform_bind_group_layout_descriptor = wgpu::BindGroupLayoutDescriptor
        {
            label: Some("Uniform buffer bind group"),
            entries: &[uniform_bind_layout]
        };

        let uniform_bind_group_layout = device.create_bind_group_layout(&uniform_bind_group_layout_descriptor);

        let uniform_bind_group_descriptor = wgpu::BindGroupDescriptor
        {
            label: Some("Uniform bind group"),
            layout: &uniform_bind_group_layout,
            entries: &[ wgpu::BindGroupEntry 
            {
                binding: 0,
                resource: uniform_buffer.as_entire_binding()
            }]
        };

        let uniform_bind_group = device.create_bind_group(&uniform_bind_group_descriptor);
        println!("GPU State New: Uniform bind group created successfully");

        // Set up the lighting uniforms and state
        println!("GPU State New: Creating lighting uniform buffer");
        let light_uniform = gpu_config::LIGHT_UNIFORM;

        let light_uniform_data = [light_uniform];

        let light_uniform_buffer_init_descriptor = wgpu::util::BufferInitDescriptor
        {
            label: Some("Lighting uniform buffer"),
            contents: bytemuck::cast_slice(&light_uniform_data),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST
        };

        let light_uniform_buffer = device.create_buffer_init(&light_uniform_buffer_init_descriptor);
        println!("GPU State New: Created lighting uniform buffer");

        println!("GPU State New: Create lighting uniform buffer bind group");
        let light_uniform_bind_layout = wgpu::BindGroupLayoutEntry
        {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer 
            { 
                ty: wgpu::BufferBindingType::Uniform, 
                has_dynamic_offset: false,
                min_binding_size: None
            },
            count: None
        };

        let light_bind_group_layout_descriptor = wgpu::BindGroupLayoutDescriptor
        {
            entries: &[light_uniform_bind_layout],
            label: None
        };

        let light_uniform_bind_group_layout = device.create_bind_group_layout(&light_bind_group_layout_descriptor);

        let light_uniform_bind_group_descriptor = wgpu::BindGroupDescriptor
        {
            label: Some("Lighting uniform bind group"),
            layout: &light_uniform_bind_group_layout,
            entries: &[ wgpu::BindGroupEntry 
            {
                binding: 0,
                resource: light_uniform_buffer.as_entire_binding()
            }]
        };

        let light_uniform_bind_group = device.create_bind_group(&light_uniform_bind_group_descriptor);
        println!("GPU State New: Light uniform bind group created successfully");

        // Texture setup
        let img = image::open(gpu_config::DRAW_TEXTURE).expect("Unable to load texture file").to_rgba8();
        let img_raw = img.as_raw().to_vec();
        let (img_width, img_height) = img.dimensions();

        let texture_size = wgpu::Extent3d
        {
            width: img_width,
            height: img_height,
            depth_or_array_layers:1 
        };

        let texture_descriptor = wgpu::TextureDescriptor
        {
            label: Some("Planet texture from image"),
            size: texture_size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[]
        };

        let texture = device.create_texture(&texture_descriptor);

        let texture_view = texture.create_view(&Default::default());

        let texture_sampler_descriptor = wgpu::SamplerDescriptor
        {
                address_mode_u: wgpu::AddressMode::Repeat,
                address_mode_v: wgpu::AddressMode::ClampToEdge,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
        };

        let texture_sampler = device.create_sampler(&texture_sampler_descriptor);

        println!("GPU State New: Create texture bind group");
        let texture_bind_layout = wgpu::BindGroupLayoutEntry
        {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture 
            { 
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false
            },
            count: None
        };

        let texture_sampler_bind_layout = wgpu::BindGroupLayoutEntry
        {
            binding: 1,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None
        };

        let texture_bind_group_layout_descriptor = wgpu::BindGroupLayoutDescriptor
        {
            label: Some("Texure buffer bind group"),
            entries: &[texture_bind_layout,
                       texture_sampler_bind_layout 
            ]
        };

        let texture_bind_group_layout = device.create_bind_group_layout(&texture_bind_group_layout_descriptor);

        let texture_bind_group_descriptor = wgpu::BindGroupDescriptor
        {
            label: Some("Texture bind group"),
            layout: &texture_bind_group_layout,
            entries: &[ wgpu::BindGroupEntry 
                        {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(&texture_view)
                        },
                        wgpu::BindGroupEntry
                        {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(&texture_sampler)
                        }
            ]
        };

        let texture_bind_group = device.create_bind_group(&texture_bind_group_descriptor);
        println!("GPU State New: Texture bind group created successfully");

        println!("GPU State New: Create render pipeline");
        let render_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor
        {
            label: Some("Render pipeline layout"),
            bind_group_layouts: &[Some(&uniform_bind_group_layout),
                                  Some(&light_uniform_bind_group_layout),
                                  Some(&texture_bind_group_layout)
            ],
            immediate_size: 0
        });

        let vertex = wgpu::VertexState
        {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[Some(vertex::Vertex::desc())],
            compilation_options: wgpu::PipelineCompilationOptions::default()
        };

        let color_state = wgpu::ColorTargetState
        {
            format: config.format,
            blend: Some(wgpu::BlendState::REPLACE),
            write_mask: wgpu::ColorWrites::ALL
        };

        let fragment = wgpu::FragmentState
        {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(color_state)],
            compilation_options: wgpu::PipelineCompilationOptions::default()
        };

        let primitive = wgpu::PrimitiveState 
        {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None, //Some(wgpu::Face::Back),
            polygon_mode: wgpu::PolygonMode::Fill,
            unclipped_depth: false,
            conservative: false
        };

        let multisample = wgpu::MultisampleState
        {
            count: 1,
            mask: !0,
            alpha_to_coverage_enabled: false
        };

        println!("GPU State New: Create depth buffer/z-buffer");
        let depth_texture_descriptor = wgpu::TextureDescriptor
        {
            label: Some("Depth texture/z-buffer"),
            size: wgpu::Extent3d
            {
                width: gpu_config::WINDOW_WIDTH,
                height: gpu_config::WINDOW_HEIGHT,
                depth_or_array_layers: 1
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth24Plus,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[]
        };

        let depth_texture = device.create_texture(&depth_texture_descriptor);
        let depth_view = depth_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let depth_stencil_state = wgpu::DepthStencilState
        {
            format: wgpu::TextureFormat::Depth24Plus,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: Default::default(),
            bias: Default::default()
        };

        // Create the depth buffer/z-buffer for handling depth
        let depth_buffer = DepthBuffer
        {
            texture: depth_texture,
            texture_view: depth_view
        };
        println!("GPU State New: Created depth buffer/z-buffer successfully");

        let render_pipeline_descriptor = wgpu::RenderPipelineDescriptor 
        {
            label: Some("Render pipeline for planet"),
            layout: Some(&render_pipeline_layout),
            vertex: vertex,
            fragment: Some(fragment),
            primitive: primitive,
            depth_stencil: Some(depth_stencil_state),
            multisample: multisample,
            multiview_mask: None,
            cache: None
        };

        let render_pipeline = device.create_render_pipeline(&render_pipeline_descriptor);
        println!("GPU State New: Created render pipeline successfully");

        // Get the shape data from the GPU Config
        let shape_config = gpu_config::get_configured_shape();

        // Create the vertex and index buffers for rendering shapes
        println!("GPU State New: Creating vertex buffer");
        let buffer_init_descriptor = wgpu::util::BufferInitDescriptor 
        {
            label: Some("Vertex buffer"),
            contents: bytemuck::cast_slice(&shape_config.vertices),
            usage: wgpu::BufferUsages::VERTEX
        };
        
        let vertex_buffer = device.create_buffer_init(&buffer_init_descriptor);
        println!("GPU State New: Created vertex buffer successfully");

        println!("GPU State New: Creating index buffer");
        let buffer_init_descriptor_idx = wgpu::util::BufferInitDescriptor 
        {
            label: Some("Index buffer"),
            contents: bytemuck::cast_slice(&shape_config.indices),
            usage: wgpu::BufferUsages::INDEX
        };
        
        let index_buffer = device.create_buffer_init(&buffer_init_descriptor_idx);
        println!("GPU State New: Created index buffer successfully");

        // Get the vertex and index numbers from the configured draw vec
        let num_vertices = shape_config.vertices_length;
        let num_indices  = shape_config.indices_length;
        let num_normals = shape_config.normals_length;
        let num_uvs = shape_config.uvs_length;

        // Set up the rotation for the drawn shape
        let rotation_angle = ROTATION_ANGLE_START;

        // Create a new camera
        let camera = vertex::Camera::new();
        println!("GPU State New: Created camera instance");

        // New GPU state has succeeded
        println!("GPU State New: GPU State creation succeeded");
        let firstrender_log = true;

        Self
        {
            instance,
            window,
            surface,
            device,
            queue,
            config,
            size,
            render_pipeline,

            vertex_buffer,
            index_buffer,
            num_vertices,
            num_indices,
            num_normals,
            num_uvs,
            depth_buffer,
            uniforms,
            uniform_buffer,
            uniform_bind_group,
            light_uniform,
            light_uniform_buffer,
            light_uniform_bind_group,
            rotation_angle,
            camera,
            texture,
            texture_size,
            img_raw,
            img_width,
            img_height,
            texture_sampler,
            texture_bind_group,

            firstrender_log
        }


    }

    /* This function is responsible for rendering
    * It will get the current texture from the surface,
    * determine surface state, and queue up the render pass for this go around
    */
    fn render(&mut self) -> Result<(), Error>
    {

        let drawable = self.surface.get_current_texture();

        let output = match drawable
        {
            wgpu::CurrentSurfaceTexture::Success(surface_texture) => 
            {
                printlnif!(self.firstrender_log, "Render: Surface success");
                surface_texture
            }
            wgpu::CurrentSurfaceTexture::Suboptimal(surface_texture) => 
            {
                printlnif!(self.firstrender_log, "Render: Surface suboptimal");
                surface_texture
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded | wgpu::CurrentSurfaceTexture::Validation =>
            {
                printlnif!(self.firstrender_log, "Render: timed out, occluded, or validation state surface");
                return Ok(());
            },
            wgpu::CurrentSurfaceTexture::Outdated =>
            {
                self.surface.configure(&self.device, &self.config);
                printlnif!(self.firstrender_log, "Render: outdated surface");
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Lost =>
            {
                panic!("Surface lost, whoops");
            }
        };

        let image_view_descriptor = wgpu::TextureViewDescriptor::default();
        let image_view = output.texture.create_view(&image_view_descriptor);

        let command_encoder_descriptor = wgpu::CommandEncoderDescriptor
        {
            label: Some("Renderer")
        };

        let mut command_encoder = self.device.create_command_encoder(&command_encoder_descriptor);

        // Scope block for the command encoder
        {

            let color_attachment = wgpu::RenderPassColorAttachment
            {
                view: &image_view,
                resolve_target: None,
                ops: wgpu::Operations
                {
                    load: wgpu::LoadOp::Clear(gpu_config::BACKGROUND_COLOR),
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None
            };

            let depth_stencil_attachment = wgpu::RenderPassDepthStencilAttachment
            {
                view: &self.depth_buffer.texture_view,
                depth_ops: Some(
                    wgpu::Operations
                    {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store
                    }
                ),
                stencil_ops: None
            };
            
            let render_pass_descriptor = wgpu::RenderPassDescriptor
            {
                label: Some("Render pass"),
                color_attachments: &[Some(color_attachment)],
                depth_stencil_attachment: Some(depth_stencil_attachment),
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None
            };

            // Transforms for shape rotation
            printlnif!(self.firstrender_log, "Render: transforms for shape rotation with uniform buffer");

            if self.rotation_angle >= gpu_config::ROTATION_FULLCIRCLE
            {
                self.rotation_angle = 0.0;
            }
            else 
            {
                self.rotation_angle += ROTATION_ANGLE_PER_FRAME;
            }

            let transform_rotation = glam::Mat4::from_rotation_y(self.rotation_angle);//glam::Mat4::from_rotation_x(self.rotation_angle) * glam::Mat4::from_rotation_y(self.rotation_angle);
            let transform = self.camera.projection * self.camera.view * transform_rotation;

            self.uniforms.transform = transform.to_cols_array_2d();
            self.uniforms.model = transform_rotation.to_cols_array_2d();
            
            self.queue.write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&self.uniforms));
            printlnif!(self.firstrender_log, "Render: calculated transform for rotation with uniform buffer");

            // Set up lighting
            self.queue.write_buffer(&self.light_uniform_buffer, 0, bytemuck::cast_slice(&[self.light_uniform]));

            // Set up texturing
            let texel_copy_texture_info = wgpu::TexelCopyTextureInfo
            {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All
            };

            let texel_copy_buffer_layout = wgpu::TexelCopyBufferLayout
            {
                offset: 0,
                bytes_per_row: Some(4 * self.img_width),
                rows_per_image: Some(self.img_height)
            };

            self.queue.write_texture(texel_copy_texture_info, &self.img_raw, texel_copy_buffer_layout, self.texture_size);

            // Setting up the rendering
            printlnif!(self.firstrender_log, "Render: Built render, passing to queue");
        
            let mut render_pass = command_encoder.begin_render_pass(&render_pass_descriptor);

            render_pass.set_pipeline(&self.render_pipeline);
            render_pass.set_bind_group(0, &self.uniform_bind_group, &[]);
            render_pass.set_bind_group(1, &self.light_uniform_bind_group, &[]);
            render_pass.set_bind_group(2, &self.texture_bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);

            // Render items we wish to draw based on indexes
            // Render indices 0..num_indices, start the base vertex at 0
            // Instance 0
            render_pass.draw_indexed(0..self.num_indices, 0, 0..1);
            printlnif!(self.firstrender_log, "Render: Rendering {} indices", self.num_indices);
            printlnif!(self.firstrender_log, "Render: Rendering {} vertices", self.num_vertices);
            printlnif!(self.firstrender_log && !self.num_normals.is_none(), "Render: Shape has {} normals", self.num_normals.unwrap());
            printlnif!(self.firstrender_log && !self.num_uvs.is_none(), "Render: Shape has {} uvs", self.num_uvs.unwrap());

            printlnif!(self.firstrender_log, "Render: draw successful");

        }

        // Render
        self.queue.submit(std::iter::once(command_encoder.finish()));
        self.queue.present(output);
        printlnif!(self.firstrender_log, "Render: Submitted to queue successfully");

        // Clear the render log flag once we've gone through the process
        // This will allow us to log the first-pass render setup without getting logspam
        // Any other code can set the flag back to true to debug log again with another pass
        self.firstrender_log = false;

        Ok(())

    }

}

/* Function to initialize the GLFW window
* This function only covers the GLFW window, before GPU State is initialized
*/
pub fn init_window() -> (PWindow, GlfwReceiver<(f64, WindowEvent)>, Glfw)
{
    println!("Init Window: Starting up...");

    let mut glfw: Glfw = glfw::init(fail_on_errors!()).unwrap();
    glfw.window_hint(glfw::WindowHint::ClientApi(glfw::ClientApiHint::NoApi));
    glfw.window_hint(glfw::WindowHint::Resizable(false));

    let (window, events) = glfw.create_window(gpu_config::WINDOW_WIDTH, gpu_config::WINDOW_HEIGHT, &gpu_config::WINDOW_TEXT, glfw::WindowMode::Windowed).unwrap();

    println!("Init Window: window, events initialized successfully");

    return (window, events, glfw);

}

/* Initialize the GPU state
* This requires the GLFW window to be set up already,
* and initializes all the necessary state such as adapter, surface for WGPU
* It will return the instance of the GpuState struct that we'll use for all rendering
*/
pub async fn init_gpu_state(window: &mut PWindow) -> GpuState<'_>
{
    println!("Init GPU State: starting up...");
    
    let gpu_state = GpuState::new(window).await;
    println!("Init GPU State: GPU state initialized");

    return gpu_state;

}

/* The main window loop
* This function is responsible for handling events and rendering calls on each "go around"
*/
pub fn window_loop(mut gpu_state: GpuState, events: GlfwReceiver<(f64, WindowEvent)>, mut glfw: Glfw)
{
    gpu_state.window.set_key_polling(true);

    // Loop until the window state is should close
    while !gpu_state.window.should_close()
    {
        // Event handling
        glfw.poll_events();
        for (_, event) in glfw::flush_messages(&events)
        {
            match event 
            {
                glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) =>
                {
                    gpu_state.window.set_should_close(true);
                }

                _ => {}
            }
        }

        // Render handling
        match gpu_state.render()
        {
            Ok(_) => {},
            Err(e) => println!("Error rendering {:?}", e)
        }

    }
}

// The main entry point for the program, called by main
pub fn gpu_main()
{
    println!("Main: Starting up...");

    // Initialize the window
    let (mut window, events, glfw) = init_window();
    println!("Main: Window initialized");

    let gpu_state = pollster::block_on(init_gpu_state(&mut window));
    println!("Main: GPU state initialized");

    println!("Main: entering main loop");
    window_loop(gpu_state, events, glfw);
}
