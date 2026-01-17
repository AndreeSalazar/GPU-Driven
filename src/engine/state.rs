//! Estado principal del motor

use winit::{
    event::{Event, WindowEvent, KeyEvent},
    event_loop::EventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowBuilder},
};
use std::sync::Arc;

use crate::render::Renderer;
use crate::simulation::Simulation;
use super::profiler::Profiler;

pub struct Engine {
    window: Arc<Window>,
    renderer: Renderer,
    simulation: Simulation,
    profiler: Profiler,
    running: bool,
    show_stats: bool,
}

impl Engine {
    pub async fn new(event_loop: &EventLoop<()>) -> Self {
        // Crear ventana
        let window = Arc::new(
            WindowBuilder::new()
                .with_title("Massive Simulation Engine - GPU-Driven [Press S for stats]")
                .with_inner_size(winit::dpi::LogicalSize::new(1920, 1080))
                .build(event_loop)
                .expect("Failed to create window")
        );
        
        // Crear renderer
        let renderer = Renderer::new(window.clone()).await;
        
        // Crear simulación
        let simulation = Simulation::new();
        
        // Crear profiler
        let mut profiler = Profiler::new();
        profiler.set_gpu_info(renderer.gpu_name(), renderer.gpu_memory_mb());
        profiler.set_entity_count(simulation.entity_count());
        
        Self {
            window,
            renderer,
            simulation,
            profiler,
            running: true,
            show_stats: true,
        }
    }
    
    pub fn run(mut self, event_loop: EventLoop<()>) {
        event_loop.run(move |event, elwt| {
            match event {
                Event::WindowEvent { event, window_id } 
                    if window_id == self.window.id() => 
                {
                    match event {
                        WindowEvent::CloseRequested => {
                            self.on_exit();
                            elwt.exit();
                        }
                        WindowEvent::KeyboardInput { 
                            event: KeyEvent { 
                                physical_key: PhysicalKey::Code(key),
                                state: winit::event::ElementState::Pressed,
                                ..
                            },
                            ..
                        } => {
                            match key {
                                KeyCode::Escape => {
                                    self.on_exit();
                                    elwt.exit();
                                }
                                KeyCode::KeyS => {
                                    self.show_stats = !self.show_stats;
                                    if self.show_stats {
                                        self.profiler.log_stats();
                                    }
                                }
                                KeyCode::KeyP => {
                                    self.profiler.log_stats();
                                }
                                _ => {}
                            }
                        }
                        WindowEvent::Resized(new_size) => {
                            self.renderer.resize(new_size);
                        }
                        WindowEvent::RedrawRequested => {
                            self.profiler.begin_frame();
                            self.update();
                            self.render();
                            self.profiler.end_frame();
                            self.update_title();
                        }
                        _ => {}
                    }
                }
                Event::AboutToWait => {
                    self.window.request_redraw();
                }
                _ => {}
            }
        }).expect("Event loop error");
    }
    
    fn update(&mut self) {
        self.profiler.begin_simulation();
        self.simulation.step();
        self.profiler.end_simulation();
    }
    
    fn render(&mut self) {
        self.profiler.begin_render();
        
        // Obtener datos de la simulación
        let positions = self.simulation.get_positions();
        
        // Renderizar
        match self.renderer.render(positions) {
            Ok(_) => {}
            Err(wgpu::SurfaceError::Lost) => self.renderer.resize(self.window.inner_size()),
            Err(wgpu::SurfaceError::OutOfMemory) => {
                log::error!("Out of GPU memory!");
                self.running = false;
            }
            Err(e) => log::warn!("Render error: {:?}", e),
        }
        
        self.profiler.end_render();
    }
    
    fn update_title(&self) {
        if self.show_stats {
            let title = format!(
                "Massive Sim Engine | {} | FPS: {:.0} | Frame: {:.2}ms | Sim: {:.2}ms | Render: {:.2}ms",
                self.profiler.gpu_name(),
                self.profiler.fps(),
                self.profiler.avg_frame_time_ms(),
                self.profiler.avg_sim_time_ms(),
                self.profiler.avg_render_time_ms(),
            );
            self.window.set_title(&title);
        }
    }
    
    fn on_exit(&self) {
        log::info!("🛑 Shutting down...");
        self.profiler.log_stats();
    }
}
