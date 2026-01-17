/**
 * simulation.cu - Kernel CUDA para Simulación Masiva Determinista
 * 
 * Este kernel ejecuta la lógica de simulación en GPU, permitiendo
 * procesar millones de entidades en paralelo.
 * 
 * Arquitectura:
 * - Cada thread procesa una entidad
 * - Memoria compartida para datos locales
 * - Determinismo garantizado (mismo input = mismo output)
 */

#include <cuda_runtime.h>
#include <stdint.h>

// Estructura de entidad (debe coincidir con Rust)
struct Entity {
    float position[2];
    float velocity[2];
    float energy;
    uint32_t state;
};

// Constantes de simulación
__constant__ float DT = 0.016f;           // Delta time (~60 FPS)
__constant__ float MAX_SPEED = 0.02f;     // Velocidad máxima
__constant__ float ATTRACTION = 0.001f;   // Fuerza de atracción
__constant__ float ORBITAL = 0.002f;      // Velocidad orbital
__constant__ float DAMPING = 0.99f;       // Amortiguación

// Buffer de entidades en GPU
Entity* d_entities = nullptr;
size_t d_entity_count = 0;

/**
 * Kernel principal de simulación
 * Cada thread procesa una entidad
 */
__global__ void simulation_step_kernel(Entity* entities, size_t count, uint64_t tick) {
    int idx = blockIdx.x * blockDim.x + threadIdx.x;
    if (idx >= count) return;
    
    Entity& e = entities[idx];
    
    // Posición actual
    float px = e.position[0];
    float py = e.position[1];
    
    // Vector hacia el centro
    float dx = -px;
    float dy = -py;
    float dist = sqrtf(dx * dx + dy * dy);
    
    // Fuerza de atracción
    float ax = 0.0f, ay = 0.0f;
    if (dist > 0.01f) {
        float inv_dist = 1.0f / dist;
        ax = dx * inv_dist * ATTRACTION;
        ay = dy * inv_dist * ATTRACTION;
    }
    
    // Fuerza orbital (perpendicular)
    float tx = -dy;
    float ty = dx;
    float t_len = sqrtf(tx * tx + ty * ty);
    if (t_len > 0.001f) {
        float inv_t = 1.0f / t_len;
        ax += tx * inv_t * ORBITAL;
        ay += ty * inv_t * ORBITAL;
    }
    
    // Oscilación determinista basada en tick
    float phase = (float)tick * 0.01f + px * 10.0f;
    ax += sinf(phase) * 0.0005f;
    ay += cosf(phase) * 0.0005f;
    
    // Actualizar velocidad
    float vx = e.velocity[0] * DAMPING + ax;
    float vy = e.velocity[1] * DAMPING + ay;
    
    // Limitar velocidad
    float speed = sqrtf(vx * vx + vy * vy);
    if (speed > MAX_SPEED) {
        float scale = MAX_SPEED / speed;
        vx *= scale;
        vy *= scale;
    }
    
    // Actualizar posición
    px += vx * DT * 60.0f;
    py += vy * DT * 60.0f;
    
    // Wrap around (toroidal)
    if (px < -1.0f) px += 2.0f;
    if (px > 1.0f) px -= 2.0f;
    if (py < -1.0f) py += 2.0f;
    if (py > 1.0f) py -= 2.0f;
    
    // Guardar resultados
    e.position[0] = px;
    e.position[1] = py;
    e.velocity[0] = vx;
    e.velocity[1] = vy;
}

// =============================================================================
// API C para llamar desde Rust
// =============================================================================

extern "C" {

/**
 * Inicializa CUDA y retorna el número de dispositivos
 */
int cuda_init() {
    int device_count = 0;
    cudaError_t err = cudaGetDeviceCount(&device_count);
    
    if (err != cudaSuccess) {
        return -1;
    }
    
    if (device_count > 0) {
        cudaSetDevice(0);
        
        // Obtener propiedades del dispositivo
        cudaDeviceProp prop;
        cudaGetDeviceProperties(&prop, 0);
        
        // Log info (se verá en stderr)
        fprintf(stderr, "[CUDA] Device: %s\n", prop.name);
        fprintf(stderr, "[CUDA] Compute: %d.%d\n", prop.major, prop.minor);
        fprintf(stderr, "[CUDA] Memory: %zu MB\n", prop.totalGlobalMem / (1024 * 1024));
    }
    
    return device_count;
}

/**
 * Libera recursos CUDA
 */
void cuda_cleanup() {
    if (d_entities) {
        cudaFree(d_entities);
        d_entities = nullptr;
    }
    cudaDeviceReset();
}

/**
 * Copia entidades de CPU a GPU
 */
int cuda_upload_entities(const Entity* entities, size_t count) {
    size_t size = count * sizeof(Entity);
    
    // Realocar si es necesario
    if (count != d_entity_count) {
        if (d_entities) cudaFree(d_entities);
        
        cudaError_t err = cudaMalloc(&d_entities, size);
        if (err != cudaSuccess) return -1;
        
        d_entity_count = count;
    }
    
    cudaError_t err = cudaMemcpy(d_entities, entities, size, cudaMemcpyHostToDevice);
    return (err == cudaSuccess) ? 0 : -1;
}

/**
 * Ejecuta un paso de simulación en GPU
 */
int cuda_simulation_step(uint64_t tick) {
    if (!d_entities || d_entity_count == 0) return -1;
    
    // Configurar grid
    int threads_per_block = 256;
    int blocks = (d_entity_count + threads_per_block - 1) / threads_per_block;
    
    // Lanzar kernel
    simulation_step_kernel<<<blocks, threads_per_block>>>(d_entities, d_entity_count, tick);
    
    // Sincronizar y verificar errores
    cudaError_t err = cudaDeviceSynchronize();
    return (err == cudaSuccess) ? 0 : -1;
}

/**
 * Copia entidades de GPU a CPU
 */
int cuda_download_entities(Entity* entities, size_t count) {
    if (!d_entities || count > d_entity_count) return -1;
    
    size_t size = count * sizeof(Entity);
    cudaError_t err = cudaMemcpy(entities, d_entities, size, cudaMemcpyDeviceToHost);
    return (err == cudaSuccess) ? 0 : -1;
}

} // extern "C"
