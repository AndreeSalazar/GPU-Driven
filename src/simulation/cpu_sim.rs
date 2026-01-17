//! Simulador CPU (fallback cuando CUDA no está disponible)
//! 
//! Implementa la misma lógica que el kernel CUDA pero en CPU.
//! Útil para:
//! - Desarrollo sin GPU NVIDIA
//! - Validación de determinismo
//! - Benchmarks comparativos

use super::Entity;
use glam::Vec2;

pub struct CpuSimulator {
    // Semilla para determinismo
    seed: u64,
}

impl CpuSimulator {
    pub fn new() -> Self {
        Self { seed: 12345 }
    }
    
    pub fn step(&mut self, entities: &mut [Entity], tick: u64) {
        let dt = 0.016; // ~60 FPS
        let center = Vec2::ZERO;
        
        for entity in entities.iter_mut() {
            let pos = entity.pos();
            
            // Fuerza hacia el centro (atracción suave)
            let to_center = center - pos;
            let dist = to_center.length();
            
            // Comportamiento emergente: órbita + oscilación
            let attraction = if dist > 0.01 {
                to_center.normalize() * 0.001
            } else {
                Vec2::ZERO
            };
            
            // Rotación orbital (perpendicular al centro)
            let tangent = Vec2::new(-to_center.y, to_center.x).normalize_or_zero();
            let orbital = tangent * 0.002;
            
            // Oscilación basada en tick (determinista)
            let phase = (tick as f32 * 0.01) + (pos.x * 10.0);
            let oscillation = Vec2::new(
                phase.sin() * 0.0005,
                phase.cos() * 0.0005,
            );
            
            // Actualizar velocidad
            let mut vel = entity.vel();
            vel = vel * 0.99 + attraction + orbital + oscillation;
            
            // Limitar velocidad máxima
            let max_speed = 0.02;
            if vel.length() > max_speed {
                vel = vel.normalize() * max_speed;
            }
            
            // Actualizar posición
            let new_pos = pos + vel * dt * 60.0;
            
            // Wrap around (toroidal)
            let wrapped = Vec2::new(
                wrap(new_pos.x, -1.0, 1.0),
                wrap(new_pos.y, -1.0, 1.0),
            );
            
            entity.set_pos(wrapped);
            entity.set_vel(vel);
        }
    }
}

#[inline]
fn wrap(value: f32, min: f32, max: f32) -> f32 {
    let range = max - min;
    if value < min {
        value + range
    } else if value > max {
        value - range
    } else {
        value
    }
}
