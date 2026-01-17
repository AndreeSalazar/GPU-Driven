//! Bindings para funciones ASM (NASM)
//! 
//! Hot paths críticos implementados en ensamblador:
//! - Medición precisa de ciclos (RDTSC)
//! - Operaciones SIMD optimizadas
//! - Control de timing

#[cfg(target_arch = "x86_64")]
extern "C" {
    /// Lee el contador de ciclos del CPU (RDTSC)
    /// Útil para profiling de alta precisión
    pub fn read_cycles() -> u64;
    
    /// Mide ciclos entre dos puntos
    pub fn measure_cycles_start() -> u64;
    pub fn measure_cycles_end(start: u64) -> u64;
}

/// Wrapper seguro para leer ciclos
#[cfg(target_arch = "x86_64")]
pub fn cycles() -> u64 {
    // Fallback a Rust si ASM no está compilado
    #[cfg(feature = "asm_timing")]
    unsafe { read_cycles() }
    
    #[cfg(not(feature = "asm_timing"))]
    {
        use std::time::Instant;
        static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
        let start = START.get_or_init(Instant::now);
        start.elapsed().as_nanos() as u64
    }
}

#[cfg(not(target_arch = "x86_64"))]
pub fn cycles() -> u64 {
    use std::time::Instant;
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    let start = START.get_or_init(Instant::now);
    start.elapsed().as_nanos() as u64
}

/// Macro para medir tiempo de ejecución en ciclos
#[macro_export]
macro_rules! measure {
    ($name:expr, $block:expr) => {{
        let start = $crate::asm_bindings::cycles();
        let result = $block;
        let end = $crate::asm_bindings::cycles();
        log::trace!("{}: {} cycles", $name, end - start);
        result
    }};
}
