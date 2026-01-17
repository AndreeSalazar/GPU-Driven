//! Definición de Entidad para simulación
//! 
//! Layout optimizado para GPU:
//! - Datos alineados
//! - Sin punteros (solo valores)
//! - Compatible con CUDA

use bytemuck::{Pod, Zeroable};
use glam::Vec2;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Entity {
    // Posición (8 bytes)
    pub position: [f32; 2],
    
    // Velocidad (8 bytes)
    pub velocity: [f32; 2],
    
    // Estado: energía + flags (8 bytes)
    pub energy: f32,
    pub state: u32,
}

impl Entity {
    pub fn new(pos: Vec2) -> Self {
        Self {
            position: [pos.x, pos.y],
            velocity: [0.0, 0.0],
            energy: 1.0,
            state: 0,
        }
    }
    
    pub fn pos(&self) -> Vec2 {
        Vec2::new(self.position[0], self.position[1])
    }
    
    pub fn vel(&self) -> Vec2 {
        Vec2::new(self.velocity[0], self.velocity[1])
    }
    
    pub fn set_pos(&mut self, pos: Vec2) {
        self.position = [pos.x, pos.y];
    }
    
    pub fn set_vel(&mut self, vel: Vec2) {
        self.velocity = [vel.x, vel.y];
    }
}

// Estados posibles
pub mod states {
    pub const IDLE: u32 = 0;
    pub const MOVING: u32 = 1;
    pub const SEEKING: u32 = 2;
    pub const FLEEING: u32 = 3;
}
