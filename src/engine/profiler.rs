//! Sistema de Profiling en Tiempo Real
//! 
//! Métricas de rendimiento para análisis y optimización:
//! - FPS y frame time
//! - Tiempo de simulación GPU
//! - Tiempo de render
//! - Uso de memoria GPU
//! - Estadísticas de entidades

use std::collections::VecDeque;
use std::time::{Duration, Instant};

const HISTORY_SIZE: usize = 120; // 2 segundos a 60 FPS

#[derive(Debug, Clone)]
pub struct FrameMetrics {
    pub frame_time_ms: f64,
    pub sim_time_ms: f64,
    pub render_time_ms: f64,
    pub entity_count: usize,
    pub gpu_memory_mb: f64,
}

pub struct Profiler {
    // Timing
    frame_start: Instant,
    sim_start: Instant,
    render_start: Instant,
    
    // Métricas actuales
    current_sim_time: Duration,
    current_render_time: Duration,
    
    // Historial para promedios
    frame_times: VecDeque<f64>,
    sim_times: VecDeque<f64>,
    render_times: VecDeque<f64>,
    
    // Contadores
    frame_count: u64,
    total_frames: u64,
    last_fps_update: Instant,
    current_fps: f64,
    
    // Estadísticas de entidades
    entity_count: usize,
    
    // GPU info
    gpu_name: String,
    gpu_memory_mb: f64,
}

impl Profiler {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            frame_start: now,
            sim_start: now,
            render_start: now,
            current_sim_time: Duration::ZERO,
            current_render_time: Duration::ZERO,
            frame_times: VecDeque::with_capacity(HISTORY_SIZE),
            sim_times: VecDeque::with_capacity(HISTORY_SIZE),
            render_times: VecDeque::with_capacity(HISTORY_SIZE),
            frame_count: 0,
            total_frames: 0,
            last_fps_update: now,
            current_fps: 0.0,
            entity_count: 0,
            gpu_name: String::new(),
            gpu_memory_mb: 0.0,
        }
    }
    
    pub fn set_gpu_info(&mut self, name: &str, memory_mb: f64) {
        self.gpu_name = name.to_string();
        self.gpu_memory_mb = memory_mb;
    }
    
    pub fn set_entity_count(&mut self, count: usize) {
        self.entity_count = count;
    }
    
    // === Timing API ===
    
    pub fn begin_frame(&mut self) {
        self.frame_start = Instant::now();
    }
    
    pub fn begin_simulation(&mut self) {
        self.sim_start = Instant::now();
    }
    
    pub fn end_simulation(&mut self) {
        self.current_sim_time = self.sim_start.elapsed();
    }
    
    pub fn begin_render(&mut self) {
        self.render_start = Instant::now();
    }
    
    pub fn end_render(&mut self) {
        self.current_render_time = self.render_start.elapsed();
    }
    
    pub fn end_frame(&mut self) {
        let frame_time = self.frame_start.elapsed();
        
        // Agregar al historial
        self.push_metric(&mut self.frame_times.clone(), frame_time.as_secs_f64() * 1000.0);
        self.push_metric(&mut self.sim_times.clone(), self.current_sim_time.as_secs_f64() * 1000.0);
        self.push_metric(&mut self.render_times.clone(), self.current_render_time.as_secs_f64() * 1000.0);
        
        // Actualizar historial real
        if self.frame_times.len() >= HISTORY_SIZE {
            self.frame_times.pop_front();
        }
        self.frame_times.push_back(frame_time.as_secs_f64() * 1000.0);
        
        if self.sim_times.len() >= HISTORY_SIZE {
            self.sim_times.pop_front();
        }
        self.sim_times.push_back(self.current_sim_time.as_secs_f64() * 1000.0);
        
        if self.render_times.len() >= HISTORY_SIZE {
            self.render_times.pop_front();
        }
        self.render_times.push_back(self.current_render_time.as_secs_f64() * 1000.0);
        
        // Actualizar FPS
        self.frame_count += 1;
        self.total_frames += 1;
        
        let elapsed = self.last_fps_update.elapsed();
        if elapsed >= Duration::from_secs(1) {
            self.current_fps = self.frame_count as f64 / elapsed.as_secs_f64();
            self.frame_count = 0;
            self.last_fps_update = Instant::now();
        }
    }
    
    fn push_metric(&self, queue: &mut VecDeque<f64>, value: f64) {
        if queue.len() >= HISTORY_SIZE {
            queue.pop_front();
        }
        queue.push_back(value);
    }
    
    // === Getters ===
    
    pub fn fps(&self) -> f64 {
        self.current_fps
    }
    
    pub fn avg_frame_time_ms(&self) -> f64 {
        if self.frame_times.is_empty() {
            return 0.0;
        }
        self.frame_times.iter().sum::<f64>() / self.frame_times.len() as f64
    }
    
    pub fn avg_sim_time_ms(&self) -> f64 {
        if self.sim_times.is_empty() {
            return 0.0;
        }
        self.sim_times.iter().sum::<f64>() / self.sim_times.len() as f64
    }
    
    pub fn avg_render_time_ms(&self) -> f64 {
        if self.render_times.is_empty() {
            return 0.0;
        }
        self.render_times.iter().sum::<f64>() / self.render_times.len() as f64
    }
    
    pub fn entity_count(&self) -> usize {
        self.entity_count
    }
    
    pub fn total_frames(&self) -> u64 {
        self.total_frames
    }
    
    pub fn gpu_name(&self) -> &str {
        &self.gpu_name
    }
    
    pub fn gpu_memory_mb(&self) -> f64 {
        self.gpu_memory_mb
    }
    
    pub fn current_metrics(&self) -> FrameMetrics {
        FrameMetrics {
            frame_time_ms: self.avg_frame_time_ms(),
            sim_time_ms: self.avg_sim_time_ms(),
            render_time_ms: self.avg_render_time_ms(),
            entity_count: self.entity_count,
            gpu_memory_mb: self.gpu_memory_mb,
        }
    }
    
    // === Reporting ===
    
    pub fn log_stats(&self) {
        log::info!("═══════════════════════════════════════════════════════");
        log::info!("📊 PERFORMANCE METRICS");
        log::info!("═══════════════════════════════════════════════════════");
        log::info!("🎮 GPU: {}", self.gpu_name);
        log::info!("📦 Entities: {}", self.entity_count);
        log::info!("───────────────────────────────────────────────────────");
        log::info!("⏱️  FPS: {:.1}", self.current_fps);
        log::info!("⏱️  Frame Time: {:.2} ms", self.avg_frame_time_ms());
        log::info!("🔄 Sim Time: {:.2} ms", self.avg_sim_time_ms());
        log::info!("🎨 Render Time: {:.2} ms", self.avg_render_time_ms());
        log::info!("───────────────────────────────────────────────────────");
        log::info!("📈 Total Frames: {}", self.total_frames);
        log::info!("💾 GPU Memory: {:.1} MB", self.gpu_memory_mb);
        log::info!("═══════════════════════════════════════════════════════");
    }
    
    pub fn get_stats_string(&self) -> String {
        format!(
            "FPS: {:.0} | Entities: {} | Frame: {:.2}ms | Sim: {:.2}ms | Render: {:.2}ms | GPU: {}",
            self.current_fps,
            self.entity_count,
            self.avg_frame_time_ms(),
            self.avg_sim_time_ms(),
            self.avg_render_time_ms(),
            self.gpu_name
        )
    }
}

impl Default for Profiler {
    fn default() -> Self {
        Self::new()
    }
}
