//! Motor principal - Orquestación del sistema
//! 
//! Responsabilidades:
//! - Gestión del ciclo de vida
//! - Sincronización CPU-GPU
//! - Control de timing determinista

mod state;
mod profiler;

pub use state::Engine;
pub use profiler::Profiler;
