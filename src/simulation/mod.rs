//! Módulo de Simulación Masiva
//! 
//! Aquí vive la lógica de simulación:
//! - CPU fallback (Rust puro)
//! - GPU compute (CUDA cuando disponible)
//! 
//! El objetivo es simular millones de entidades con determinismo

mod entity;
mod cpu_sim;
mod gpu_sim;

pub use entity::Entity;
use cpu_sim::CpuSimulator;
pub use gpu_sim::GpuSimulator;

use glam::Vec2;

pub enum SimulatorBackend {
    Cpu(CpuSimulator),
    Gpu(GpuSimulator),
}

pub struct Simulation {
    entities: Vec<Entity>,
    backend: SimulatorBackend,
    tick: u64,
    use_gpu: bool,
}

impl Simulation {
    pub fn new() -> Self {
        // Fase 5: Escalamos a 1M de entidades
        let entity_count = 1_000_000;
        let mut entities = Vec::with_capacity(entity_count);
        
        // Distribución inicial: grid con algo de ruido
        let grid_size = (entity_count as f32).sqrt() as usize;
        for i in 0..entity_count {
            let x = (i % grid_size) as f32 / grid_size as f32;
            let y = (i / grid_size) as f32 / grid_size as f32;
            
            // Normalizar a [-1, 1] para NDC
            let pos = Vec2::new(
                (x * 2.0 - 1.0) * 0.8,
                (y * 2.0 - 1.0) * 0.8,
            );
            
            entities.push(Entity::new(pos));
        }
        
        log::info!("🔢 Simulation initialized with {} entities", entity_count);
        
        // Intentar inicializar GPU, fallback a CPU
        let (backend, use_gpu) = match pollster::block_on(GpuSimulator::new(entity_count)) {
            Some(gpu) => {
                log::info!("🚀 Using GPU compute for simulation");
                (SimulatorBackend::Gpu(gpu), true)
            }
            None => {
                log::info!("💻 Using CPU for simulation (GPU not available)");
                (SimulatorBackend::Cpu(CpuSimulator::new()), false)
            }
        };
        
        Self {
            entities,
            backend,
            tick: 0,
            use_gpu,
        }
    }
    
    pub fn step(&mut self) {
        match &mut self.backend {
            SimulatorBackend::Gpu(gpu) => {
                // Primera vez: upload
                if self.tick == 0 {
                    gpu.upload(&self.entities);
                }
                gpu.step(self.tick);
            }
            SimulatorBackend::Cpu(cpu) => {
                cpu.step(&mut self.entities, self.tick);
            }
        }
        self.tick += 1;
    }
    
    pub fn sync_from_gpu(&mut self) {
        if let SimulatorBackend::Gpu(gpu) = &self.backend {
            pollster::block_on(gpu.download(&mut self.entities));
        }
    }
    
    pub fn is_gpu(&self) -> bool {
        self.use_gpu
    }
    
    pub fn get_positions(&self) -> &[Entity] {
        &self.entities
    }
    
    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }
    
    pub fn current_tick(&self) -> u64 {
        self.tick
    }
}
