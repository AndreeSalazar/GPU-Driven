//! Motor de Simulación Masiva Determinista GPU-Driven
//! 
//! Arquitectura:
//! - GPU (CUDA): Motor de decisiones y simulación masiva
//! - CPU (Rust): Orquestación y control del sistema
//! - ASM: Hot paths críticos para timing preciso
//! - wgpu: Visualización GPU moderna

mod engine;
mod simulation;
mod render;
mod asm_bindings;
mod cuda_bindings;

use engine::Engine;
use winit::event_loop::EventLoop;

fn main() {
    // Inicializar logging
    env_logger::init();
    log::info!("🚀 Massive Simulation Engine v0.1.0");
    log::info!("   GPU-Driven Deterministic Simulation");
    
    // Crear event loop
    let event_loop = EventLoop::new().expect("Failed to create event loop");
    
    // Crear y ejecutar el motor
    let engine = pollster::block_on(Engine::new(&event_loop));
    
    log::info!("✅ Engine initialized");
    log::info!("   Press ESC to exit");
    
    // Main loop
    engine.run(event_loop);
}
