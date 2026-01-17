//! Bindings para CUDA kernels
//! 
//! Interfaz Rust -> CUDA para simulación masiva en GPU
//! 
//! Cuando CUDA está disponible:
//! - Simulación de millones de entidades en paralelo
//! - Determinismo garantizado (mismo seed = mismo resultado)

use crate::simulation::Entity;

#[cfg(feature = "cuda")]
extern "C" {
    /// Inicializa el contexto CUDA
    pub fn cuda_init() -> i32;
    
    /// Libera recursos CUDA
    pub fn cuda_cleanup();
    
    /// Copia entidades a GPU
    pub fn cuda_upload_entities(entities: *const Entity, count: usize) -> i32;
    
    /// Ejecuta un paso de simulación en GPU
    pub fn cuda_simulation_step(tick: u64) -> i32;
    
    /// Copia resultados de vuelta a CPU
    pub fn cuda_download_entities(entities: *mut Entity, count: usize) -> i32;
}

/// Estado del contexto CUDA
pub struct CudaContext {
    initialized: bool,
    device_count: i32,
}

impl CudaContext {
    pub fn new() -> Option<Self> {
        #[cfg(feature = "cuda")]
        {
            let result = unsafe { cuda_init() };
            if result >= 0 {
                log::info!("🟢 CUDA initialized with {} device(s)", result);
                return Some(Self {
                    initialized: true,
                    device_count: result,
                });
            }
            log::warn!("⚠️ CUDA initialization failed: {}", result);
        }
        
        #[cfg(not(feature = "cuda"))]
        log::info!("ℹ️ CUDA feature not enabled, using CPU simulation");
        
        None
    }
    
    pub fn is_available(&self) -> bool {
        self.initialized && self.device_count > 0
    }
}

impl Drop for CudaContext {
    fn drop(&mut self) {
        #[cfg(feature = "cuda")]
        if self.initialized {
            unsafe { cuda_cleanup() };
            log::info!("CUDA context released");
        }
    }
}

/// Simulador GPU usando CUDA
pub struct GpuSimulator {
    context: CudaContext,
}

impl GpuSimulator {
    pub fn new() -> Option<Self> {
        CudaContext::new().map(|ctx| Self { context: ctx })
    }
    
    #[cfg(feature = "cuda")]
    pub fn step(&self, entities: &mut [Entity], tick: u64) -> Result<(), &'static str> {
        unsafe {
            // Upload
            if cuda_upload_entities(entities.as_ptr(), entities.len()) != 0 {
                return Err("Failed to upload entities to GPU");
            }
            
            // Simulate
            if cuda_simulation_step(tick) != 0 {
                return Err("CUDA simulation step failed");
            }
            
            // Download
            if cuda_download_entities(entities.as_mut_ptr(), entities.len()) != 0 {
                return Err("Failed to download entities from GPU");
            }
        }
        Ok(())
    }
    
    #[cfg(not(feature = "cuda"))]
    pub fn step(&self, _entities: &mut [Entity], _tick: u64) -> Result<(), &'static str> {
        Err("CUDA not available")
    }
}
