//! Build script para compilar ASM (NASM) y CUDA kernels
//! 
//! Este script maneja la integración de los 3 stacks:
//! - ASM: hot paths críticos compilados con NASM
//! - CUDA: kernels de simulación masiva
//! - Rust: orquestación (manejado por Cargo)

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    
    // ========================================
    // COMPILAR ASM (NASM)
    // ========================================
    compile_asm(&manifest_dir, &out_dir);
    
    // ========================================
    // COMPILAR CUDA
    // ========================================
    compile_cuda(&manifest_dir, &out_dir);
    
    // Recompilar si cambian los archivos fuente
    println!("cargo:rerun-if-changed=src/asm/");
    println!("cargo:rerun-if-changed=src/cuda/");
    println!("cargo:rerun-if-changed=build.rs");
}

fn compile_asm(manifest_dir: &PathBuf, out_dir: &PathBuf) {
    let asm_dir = manifest_dir.join("src").join("asm");
    
    if !asm_dir.exists() {
        println!("cargo:warning=ASM directory not found, skipping ASM compilation");
        return;
    }
    
    // Buscar NASM en PATH
    let nasm_path = find_nasm();
    
    if let Some(nasm) = nasm_path {
        println!("cargo:warning=Found NASM at: {}", nasm);
        
        // Compilar timing.asm
        let asm_file = asm_dir.join("timing.asm");
        if asm_file.exists() {
            let obj_file = out_dir.join("timing.obj");
            
            let status = Command::new(&nasm)
                .args(&[
                    "-f", "win64",
                    "-o", obj_file.to_str().unwrap(),
                    asm_file.to_str().unwrap(),
                ])
                .status();
            
            match status {
                Ok(s) if s.success() => {
                    println!("cargo:warning=ASM compiled successfully");
                    // TODO: Crear timing.lib con lib.exe para habilitar linking
                    // Por ahora ASM está compilado pero no linkeado
                    // println!("cargo:rustc-link-search=native={}", out_dir.display());
                    // println!("cargo:rustc-link-lib=static=timing");
                }
                Ok(s) => {
                    println!("cargo:warning=NASM failed with status: {}", s);
                }
                Err(e) => {
                    println!("cargo:warning=Failed to run NASM: {}", e);
                }
            }
        }
    } else {
        println!("cargo:warning=NASM not found in PATH, ASM features disabled");
    }
}

fn compile_cuda(manifest_dir: &PathBuf, out_dir: &PathBuf) {
    let cuda_dir = manifest_dir.join("src").join("cuda");
    
    if !cuda_dir.exists() {
        println!("cargo:warning=CUDA directory not found, skipping CUDA compilation");
        return;
    }
    
    // Buscar NVCC
    let nvcc_path = find_nvcc();
    
    if let Some(nvcc) = nvcc_path {
        println!("cargo:warning=Found NVCC at: {}", nvcc);
        
        let cuda_file = cuda_dir.join("simulation.cu");
        if cuda_file.exists() {
            let obj_file = out_dir.join("simulation.obj");
            
            let status = Command::new(&nvcc)
                .args(&[
                    "-c",
                    "-o", obj_file.to_str().unwrap(),
                    cuda_file.to_str().unwrap(),
                    "-arch=sm_75",  // Turing+ (CUDA 13.1 mínimo)
                    "-O3",
                ])
                .status();
            
            match status {
                Ok(s) if s.success() => {
                    println!("cargo:warning=CUDA compiled successfully");
                    println!("cargo:rustc-link-search=native={}", out_dir.display());
                    
                    // Link CUDA runtime
                    if let Some(cuda_path) = env::var_os("CUDA_PATH") {
                        let cuda_lib = PathBuf::from(cuda_path).join("lib").join("x64");
                        println!("cargo:rustc-link-search=native={}", cuda_lib.display());
                        println!("cargo:rustc-link-lib=cudart");
                    }
                }
                Ok(s) => {
                    println!("cargo:warning=NVCC failed with status: {}", s);
                }
                Err(e) => {
                    println!("cargo:warning=Failed to run NVCC: {}", e);
                }
            }
        }
    } else {
        println!("cargo:warning=NVCC not found, CUDA features disabled");
        println!("cargo:warning=Install CUDA Toolkit and ensure nvcc is in PATH");
    }
}

fn find_nasm() -> Option<String> {
    // Buscar en PATH
    if let Ok(output) = Command::new("where").arg("nasm").output() {
        if output.status.success() {
            let path = String::from_utf8_lossy(&output.stdout);
            if let Some(first_line) = path.lines().next() {
                return Some(first_line.to_string());
            }
        }
    }
    
    // Ubicaciones comunes en Windows
    let common_paths = [
        r"C:\Program Files\NASM\nasm.exe",
        r"C:\NASM\nasm.exe",
        r"C:\tools\nasm\nasm.exe",
    ];
    
    for path in &common_paths {
        if std::path::Path::new(path).exists() {
            return Some(path.to_string());
        }
    }
    
    None
}

fn find_nvcc() -> Option<String> {
    // Buscar en PATH
    if let Ok(output) = Command::new("where").arg("nvcc").output() {
        if output.status.success() {
            let path = String::from_utf8_lossy(&output.stdout);
            if let Some(first_line) = path.lines().next() {
                return Some(first_line.to_string());
            }
        }
    }
    
    // Buscar via CUDA_PATH
    if let Some(cuda_path) = env::var_os("CUDA_PATH") {
        let nvcc = PathBuf::from(cuda_path).join("bin").join("nvcc.exe");
        if nvcc.exists() {
            return Some(nvcc.to_string_lossy().to_string());
        }
    }
    
    None
}
