//! Pipeline de renderizado
//! 
//! Shaders optimizados para renderizar millones de puntos

pub fn create_pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    // Shader WGSL inline
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("Particle Shader"),
        source: wgpu::ShaderSource::Wgsl(SHADER_SOURCE.into()),
    });
    
    // Layout del vertex buffer (Entity)
    let vertex_buffer_layout = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<crate::simulation::Entity>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &[
            // position: [f32; 2]
            wgpu::VertexAttribute {
                offset: 0,
                shader_location: 0,
                format: wgpu::VertexFormat::Float32x2,
            },
            // velocity: [f32; 2]
            wgpu::VertexAttribute {
                offset: 8,
                shader_location: 1,
                format: wgpu::VertexFormat::Float32x2,
            },
            // energy: f32
            wgpu::VertexAttribute {
                offset: 16,
                shader_location: 2,
                format: wgpu::VertexFormat::Float32,
            },
            // state: u32
            wgpu::VertexAttribute {
                offset: 20,
                shader_location: 3,
                format: wgpu::VertexFormat::Uint32,
            },
        ],
    };
    
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("Render Pipeline Layout"),
        bind_group_layouts: &[],
        push_constant_ranges: &[],
    });
    
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("Particle Pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: "vs_main",
            buffers: &[vertex_buffer_layout],
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: "fs_main",
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::SrcAlpha,
                        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent::OVER,
                }),
                write_mask: wgpu::ColorWrites::ALL,
            })],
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
        multiview: None,
    })
}

const SHADER_SOURCE: &str = r#"
// Vertex shader para partículas instanciadas
struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) velocity: vec2<f32>,
    @location(2) energy: f32,
    @location(3) state: u32,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
}

@vertex
fn vs_main(
    instance: VertexInput,
    @builtin(vertex_index) vertex_index: u32,
) -> VertexOutput {
    var out: VertexOutput;
    
    // Quad vertices (2 triangles)
    let size = 0.003; // Tamaño del punto
    var offsets = array<vec2<f32>, 6>(
        vec2<f32>(-size, -size),
        vec2<f32>( size, -size),
        vec2<f32>( size,  size),
        vec2<f32>(-size, -size),
        vec2<f32>( size,  size),
        vec2<f32>(-size,  size),
    );
    
    let offset = offsets[vertex_index];
    out.clip_position = vec4<f32>(instance.position + offset, 0.0, 1.0);
    
    // Color basado en velocidad y energía
    let speed = length(instance.velocity);
    let hue = speed * 50.0;
    
    // Gradiente de color: azul (lento) -> cyan -> verde -> amarillo -> rojo (rápido)
    let r = clamp(hue * 2.0, 0.0, 1.0);
    let g = clamp(1.0 - abs(hue - 0.5) * 2.0, 0.3, 1.0);
    let b = clamp(1.0 - hue, 0.2, 1.0);
    
    out.color = vec4<f32>(r * 0.5 + 0.3, g * 0.8, b * 0.9 + 0.1, instance.energy);
    
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return in.color;
}
"#;
