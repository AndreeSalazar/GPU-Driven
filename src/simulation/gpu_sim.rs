//! Simulador GPU usando wgpu Compute Shaders
//! 
//! Alternativa portable a CUDA que funciona en cualquier GPU moderna.
//! Usa compute shaders para ejecutar la simulación en paralelo.

use crate::simulation::Entity;

pub struct GpuSimulator {
    device: wgpu::Device,
    queue: wgpu::Queue,
    compute_pipeline: wgpu::ComputePipeline,
    entity_buffer: wgpu::Buffer,
    staging_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    entity_count: usize,
    tick_buffer: wgpu::Buffer,
}

impl GpuSimulator {
    pub async fn new(entity_count: usize) -> Option<Self> {
        // Crear instancia wgpu
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });
        
        // Obtener adapter con soporte de compute
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: None,
                force_fallback_adapter: false,
            })
            .await?;
        
        log::info!("🖥️ Compute GPU: {}", adapter.get_info().name);
        
        // Crear device y queue
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                    label: Some("Compute Device"),
                },
                None,
            )
            .await
            .ok()?;
        
        // Crear compute shader
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Simulation Compute Shader"),
            source: wgpu::ShaderSource::Wgsl(COMPUTE_SHADER.into()),
        });
        
        // Buffer para entidades (GPU storage)
        let buffer_size = (entity_count * std::mem::size_of::<Entity>()) as u64;
        
        let entity_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Entity Buffer"),
            size: buffer_size,
            usage: wgpu::BufferUsages::STORAGE 
                | wgpu::BufferUsages::COPY_DST 
                | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        
        // Buffer de staging para leer resultados
        let staging_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Staging Buffer"),
            size: buffer_size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        
        // Buffer para tick (uniform)
        let tick_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Tick Buffer"),
            size: 16, // u32 tick + padding
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        
        // Bind group layout
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Compute Bind Group Layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        
        // Bind group
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Compute Bind Group"),
            layout: &bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: entity_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: tick_buffer.as_entire_binding(),
                },
            ],
        });
        
        // Pipeline layout
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Compute Pipeline Layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });
        
        // Compute pipeline
        let compute_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("Simulation Pipeline"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: "main",
        });
        
        log::info!("✅ GPU Compute Simulator initialized ({} entities)", entity_count);
        
        Some(Self {
            device,
            queue,
            compute_pipeline,
            entity_buffer,
            staging_buffer,
            bind_group,
            entity_count,
            tick_buffer,
        })
    }
    
    pub fn upload(&self, entities: &[Entity]) {
        self.queue.write_buffer(
            &self.entity_buffer,
            0,
            bytemuck::cast_slice(entities),
        );
    }
    
    pub fn step(&self, tick: u64) {
        // Actualizar tick
        let tick_data = [tick as u32, 0u32, 0u32, 0u32]; // padding para alineación
        self.queue.write_buffer(&self.tick_buffer, 0, bytemuck::cast_slice(&tick_data));
        
        // Crear command encoder
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Compute Encoder"),
        });
        
        // Compute pass
        {
            let mut compute_pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("Simulation Pass"),
                timestamp_writes: None,
            });
            
            compute_pass.set_pipeline(&self.compute_pipeline);
            compute_pass.set_bind_group(0, &self.bind_group, &[]);
            
            // Dispatch: 256 threads per workgroup
            let workgroups = (self.entity_count as u32 + 255) / 256;
            compute_pass.dispatch_workgroups(workgroups, 1, 1);
        }
        
        // Submit
        self.queue.submit(std::iter::once(encoder.finish()));
    }
    
    pub async fn download(&self, entities: &mut [Entity]) {
        // Copiar de entity_buffer a staging_buffer
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Copy Encoder"),
        });
        
        let size = (entities.len() * std::mem::size_of::<Entity>()) as u64;
        encoder.copy_buffer_to_buffer(&self.entity_buffer, 0, &self.staging_buffer, 0, size);
        
        self.queue.submit(std::iter::once(encoder.finish()));
        
        // Map y leer
        let buffer_slice = self.staging_buffer.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        buffer_slice.map_async(wgpu::MapMode::Read, move |result| {
            tx.send(result).unwrap();
        });
        
        self.device.poll(wgpu::Maintain::Wait);
        rx.recv().unwrap().unwrap();
        
        {
            let data = buffer_slice.get_mapped_range();
            let entity_data: &[Entity] = bytemuck::cast_slice(&data);
            entities[..entity_data.len()].copy_from_slice(entity_data);
        }
        
        self.staging_buffer.unmap();
    }
    
    pub fn entity_count(&self) -> usize {
        self.entity_count
    }
}

const COMPUTE_SHADER: &str = r#"
// Estructura de entidad (debe coincidir con Rust)
struct Entity {
    position: vec2<f32>,
    velocity: vec2<f32>,
    energy: f32,
    state: u32,
}

struct SimParams {
    tick: u32,
    _pad1: u32,
    _pad2: u32,
    _pad3: u32,
}

@group(0) @binding(0) var<storage, read_write> entities: array<Entity>;
@group(0) @binding(1) var<uniform> params: SimParams;

// Constantes de simulación
const DT: f32 = 0.016;
const MAX_SPEED: f32 = 0.02;
const ATTRACTION: f32 = 0.001;
const ORBITAL: f32 = 0.002;
const DAMPING: f32 = 0.99;

@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let idx = global_id.x;
    let count = arrayLength(&entities);
    
    if (idx >= count) {
        return;
    }
    
    var e = entities[idx];
    let pos = e.position;
    
    // Vector hacia el centro
    let to_center = -pos;
    let dist = length(to_center);
    
    // Fuerza de atracción
    var accel = vec2<f32>(0.0, 0.0);
    if (dist > 0.01) {
        accel += normalize(to_center) * ATTRACTION;
    }
    
    // Fuerza orbital (perpendicular)
    let tangent = vec2<f32>(-to_center.y, to_center.x);
    let t_len = length(tangent);
    if (t_len > 0.001) {
        accel += normalize(tangent) * ORBITAL;
    }
    
    // Oscilación determinista basada en tick
    let phase = f32(params.tick) * 0.01 + pos.x * 10.0;
    accel.x += sin(phase) * 0.0005;
    accel.y += cos(phase) * 0.0005;
    
    // Actualizar velocidad
    var vel = e.velocity * DAMPING + accel;
    
    // Limitar velocidad
    let speed = length(vel);
    if (speed > MAX_SPEED) {
        vel = normalize(vel) * MAX_SPEED;
    }
    
    // Actualizar posición
    var new_pos = pos + vel * DT * 60.0;
    
    // Wrap around (toroidal)
    if (new_pos.x < -1.0) { new_pos.x += 2.0; }
    if (new_pos.x > 1.0) { new_pos.x -= 2.0; }
    if (new_pos.y < -1.0) { new_pos.y += 2.0; }
    if (new_pos.y > 1.0) { new_pos.y -= 2.0; }
    
    // Guardar resultados
    e.position = new_pos;
    e.velocity = vel;
    entities[idx] = e;
}
"#;
