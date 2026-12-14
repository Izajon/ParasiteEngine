use image::{GenericImageView};
use wgpu::{AddressMode::ClampToEdge, Sampler, Texture, TextureView, naga::proc::index};
use winit::window::{Window};
use std::{sync::Arc};
use wgpu::util::DeviceExt;

use crate::renderer::{RendererField::pipeline, RenderingError::{outdated_surface, skip, surface_lost, timeout, try_again}};

#[derive(Debug)]
pub enum RendererField {
	surface,
	device,
	queue,
	config,
	size,
	pipeline,
}

#[derive(Debug)]
pub enum RenderingError {
	missing(RendererField),
	timeout,
	outdated_surface,
	surface_lost,
	skip,
	try_again,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex{
	pub position: [f32; 3],
	pub color: [f32; 4],
}
impl Vertex{
	//memory layout decription for wgpu
	pub fn desc() -> wgpu::VertexBufferLayout<'static>{
		wgpu::VertexBufferLayout{
			array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
			step_mode: wgpu::VertexStepMode::Vertex,
			attributes: &[
			wgpu::VertexAttribute{
				offset: 0,
				shader_location: 0,
				format: wgpu::VertexFormat::Float32x3
			},
			wgpu::VertexAttribute{
				offset: std::mem::size_of::<[f32; 3]>() as u64,
				shader_location: 1,
				format: wgpu::VertexFormat::Float32x4,
			}
			],
		}
	}
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
	transform: [[f32; 4]; 4],
}

const Vertices: &[Vertex] = &[
	Vertex{ position: [-0.5,  0.5, 0.0], color: [1.0, 0.0, 0.0, 1.0]},
	Vertex{ position: [-0.5, -0.5, 0.0], color: [0.0, 1.0, 0.0, 1.0]},
	Vertex{ position: [ 0.5, -0.5, 0.0], color: [0.0, 0.0, 1.0, 1.0]},
	Vertex{ position: [ 0.5,  0.5, 0.0], color: [1.0, 1.0, 0.0, 1.0]},
];

const INDICES: &[u16] = &[
	0, 1, 2,
	0, 2, 3,
];

pub struct Renderer {
	surface: wgpu::Surface<'static>,
	device: wgpu::Device,
	queue: wgpu::Queue,
	config: wgpu::SurfaceConfiguration,
	size: winit::dpi::PhysicalSize<u32>,
	pipeline: Option<wgpu::RenderPipeline>,
	vertex_buffer: wgpu::Buffer, 
	index_buffer: wgpu::Buffer,  
	num_indices: u32,
	uniform_buffer: wgpu::Buffer,
	uniform_bind_group: wgpu::BindGroup,
}
impl Renderer{
	pub async fn new(window: Arc<Window>) -> Self{
		let size = window.inner_size();

		//Createing a wgpu instance
		let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
		
		//Createing Surface of our window
		let surface = instance.create_surface(window).unwrap();

		//Finding GPU
		let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions{
			power_preference: wgpu::PowerPreference::default(),
			compatible_surface: Some(&surface),
			force_fallback_adapter: false,
			apply_limit_buckets: false, 
		}).await.unwrap();
		
		//Creating device and command queue
		let (device, queue) = adapter.request_device(&wgpu::DeviceDescriptor{
			label: None,
			required_features: wgpu::Features::empty(),
			required_limits: wgpu::Limits::default(),
			memory_hints: wgpu::MemoryHints::default(),
			experimental_features: wgpu::ExperimentalFeatures::disabled(),
			trace: wgpu::Trace::Off,
		}).await.unwrap();

		//Config surface
		let surface_caps = surface.get_capabilities(&adapter);
		let surface_format = surface_caps.formats.iter()
			.copied()
			.find(|f| f.is_srgb())
			.unwrap_or(surface_caps.formats[0]);

		let config = wgpu::SurfaceConfiguration{
			usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
			format: surface_format,
			width: size.width,
			height: size.height,
			present_mode: wgpu::PresentMode::Fifo,
			alpha_mode: surface_caps.alpha_modes[0],
			view_formats: vec![],
			desired_maximum_frame_latency: 2,
			color_space: wgpu::SurfaceColorSpace::Srgb,
		};
		surface.configure(&device, &config);

		let mx_identity = glam::Mat4::IDENTITY;
		let uniforms = Uniforms{
			transform: mx_identity.to_cols_array_2d(),
		};

		let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor{
			label: Some("Uniform Buffer"),
			contents: bytemuck::cast_slice(&[uniforms]),
			usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
		});

		let uniform_bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor{
			label: Some("uniform_bind_group_layout"),
			entries: &[wgpu::BindGroupLayoutEntry{
				binding: 0,
				visibility: wgpu::ShaderStages::VERTEX,
				ty: wgpu::BindingType::Buffer {
            		ty: wgpu::BufferBindingType::Uniform,
		            has_dynamic_offset: false,
        	    	min_binding_size: None,
        		},
		        count: None,
			}]
		});

		let uniform_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor{
			layout: &uniform_bind_group_layout,
			entries: &[wgpu::BindGroupEntry{
				binding: 0,
				resource: uniform_buffer.as_entire_binding(),
			}],
			label: Some("uniform_bind_group"),
		});

		let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor{
			label: Some("Vertex Buffer"),
			contents: bytemuck::cast_slice(Vertices),
			usage: wgpu::BufferUsages::VERTEX,
		});

		let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor{
			label: Some("Index Buffer"),
			contents: bytemuck::cast_slice(INDICES),
			usage: wgpu::BufferUsages::INDEX,
		});


		// --- Creeating simple WGSL shader ---
		let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
			label: Some("Shader z Vertex Buffera"),
			source: wgpu::ShaderSource::Wgsl(r#"
				struct Uniforms {
					transform: mat4x4<f32>,
				};
				@group(0) @binding(0) var<uniform> uniforms: Uniforms;

				struct VertexInput {
					@location(0) position: vec3<f32>,
					@location(1) color: vec4<f32>,
				};

				struct VertexOutput {
					@builtin(position) clip_position: vec4<f32>,
					@location(0) color: vec4<f32>,
				};

				@vertex
				fn vs_main(model: VertexInput) -> VertexOutput {
					var out: VertexOutput;
					out.clip_position = uniforms.transform * vec4<f32>(model.position, 1.0);
					out.color = model.color;
					return out;
				}

				@fragment
				fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
					return vec4<f32>(in.color);
				}
			"#.into()),
		});

		// --- pipeline's Layout ---
		let render_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
		label: Some("Render Pipeline Layout"),
		bind_group_layouts: &[Some(&uniform_bind_group_layout)],
		immediate_size: 0, 
		});

		// --- Pipeline definition ---
	let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
		label: Some("Render Pipeline"),
		layout: Some(&render_pipeline_layout),
		vertex: wgpu::VertexState {
			module: &shader,
			entry_point: Some("vs_main"),
			buffers: &[Some(Vertex::desc())],
			compilation_options: wgpu::PipelineCompilationOptions::default(),
		},
		fragment: Some(wgpu::FragmentState {
			module: &shader,
			entry_point: Some("fs_main"),
			targets: &[Some(wgpu::ColorTargetState {
				format: config.format,
				blend: Some(wgpu::BlendState::ALPHA_BLENDING),
				write_mask: wgpu::ColorWrites::ALL,
			})],
			compilation_options: wgpu::PipelineCompilationOptions::default(),
			}),
			primitive: wgpu::PrimitiveState {
			topology: wgpu::PrimitiveTopology::TriangleList,
			strip_index_format: None,
			front_face: wgpu::FrontFace::Ccw,
			cull_mode: None,
			polygon_mode: wgpu::PolygonMode::Fill,
			unclipped_depth: false,
			conservative: false,
		},
		depth_stencil: None,
		multisample: wgpu::MultisampleState {
			count: 1,
			mask: !0,
			alpha_to_coverage_enabled: false,
		},
		multiview_mask: None, 
		cache: None,
		});
		
		let num_indices = INDICES.len() as u32;

		Self {
			surface,
			device,
			queue,
			config,
			size,
			pipeline: Some(render_pipeline),
			vertex_buffer,
			index_buffer,
			num_indices,
			uniform_buffer,
			uniform_bind_group,
		}
	}
	pub fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
		if new_size.width > 0 && new_size.height > 0 {
			self.size = new_size;
			self.config.width = new_size.width;
			self.config.height = new_size.height;
			self.surface.configure(&self.device, &self.config);
		}
	}
	pub fn render(&self) -> Result<(), RenderingError>{
		// gettig CurrentSurfaceTexture and unpacking it
		let surface_texture = match self.surface.get_current_texture() {
			wgpu::CurrentSurfaceTexture::Success(texture) => texture,
			wgpu::CurrentSurfaceTexture::Suboptimal(texture) => texture, // Suboptimal also works
			wgpu::CurrentSurfaceTexture::Timeout => return Err(timeout),
			wgpu::CurrentSurfaceTexture::Outdated => {
				// Surface is outdated(reconfig needed)
				return Err(outdated_surface);
			}
			wgpu::CurrentSurfaceTexture::Lost => {
				return Err(surface_lost);
			}
			wgpu::CurrentSurfaceTexture::Occluded => {
				return Err(skip);
			}
			wgpu::CurrentSurfaceTexture::Validation => {
				return Err(try_again);
			}
		};

		//getting viev from texture
		let view = surface_texture.texture.create_view(&wgpu::TextureViewDescriptor::default());
		
		//creating command encoder
		let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor{
			label: Some("Render Encoder"),
		});

		{
			let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
				label: Some("Render Pass"),
				color_attachments: &[Some(wgpu::RenderPassColorAttachment{
					view: &view,
					resolve_target: None,
					ops: wgpu::Operations{
						load: wgpu::LoadOp::Clear(wgpu::Color{
							r: 0.1,
							g: 0.1,
							b: 0.2,
							a: 1.0,
						}),
						store: wgpu::StoreOp::Store,
					},
					depth_slice: None,
				})],
				depth_stencil_attachment: None,
				occlusion_query_set: None,
				timestamp_writes: None,
				multiview_mask: None,
			});

			render_pass.set_pipeline((match &self.pipeline{
				Some(val) => {&val},
				None => {return Err(RenderingError::missing(pipeline));}
			}));
			render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
			render_pass.set_bind_group(0, &self.uniform_bind_group, &[]);
			render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
			render_pass.draw_indexed(0..self.num_indices, 0,0..1);
		}

		// Sending command
		self.queue.submit(std::iter::once(encoder.finish()));
		
		// showing frame
		self.queue.present(surface_texture);

		Ok(())
	}

	pub fn image_to_texture(&self, img: image::DynamicImage, label: &str) -> Texture{
		let texture_size = wgpu::Extent3d {
			width: img.dimensions().0,
			height: img.dimensions().1,
			depth_or_array_layers: 1,
		};

		let texture = self.device.create_texture(&wgpu::TextureDescriptor{
			label: Some(label),
			size: texture_size,
			mip_level_count: 1,
			sample_count: 1,
			dimension: wgpu::TextureDimension::D2,
			format: wgpu::TextureFormat::Rgba8UnormSrgb,
			usage: wgpu::TextureUsages::TEXTURE_BINDING,
			view_formats: &[],
		});

		texture
	}

	pub fn create_texture_view(&self, texture: Texture) -> TextureView{
		texture.create_view(&wgpu::TextureViewDescriptor::default())
	}

	pub fn create_sampler(&self, label: &str) -> Sampler{
		self.device.create_sampler(&wgpu::SamplerDescriptor{
			label: Some(label),
			address_mode_u: ClampToEdge,
			address_mode_v: ClampToEdge,
			address_mode_w: ClampToEdge,
			mag_filter: wgpu::FilterMode::Linear,
			min_filter: wgpu::FilterMode::Nearest,
			mipmap_filter: wgpu::MipmapFilterMode::Nearest,
			lod_max_clamp: 1000.0,
			lod_min_clamp: 1.0,
			compare: None,
			anisotropy_clamp: 1,
			border_color:  None,
		})
	}

	pub fn config_pipeline(){

	}
}