; =============================================================================
; timing.asm - Hot paths de timing para el Motor de Simulación Masiva
; =============================================================================
; Funciones de alta precisión para medición de ciclos y timing
; Compilar con: nasm -f win64 timing.asm -o timing.obj
; =============================================================================

section .text

; -----------------------------------------------------------------------------
; read_cycles - Lee el contador de ciclos del CPU (RDTSC)
; Retorna: RAX = contador de ciclos (64 bits)
; -----------------------------------------------------------------------------
global read_cycles
read_cycles:
    rdtsc                   ; EDX:EAX = timestamp counter
    shl     rdx, 32         ; Mover EDX a bits altos
    or      rax, rdx        ; Combinar en RAX
    ret

; -----------------------------------------------------------------------------
; measure_cycles_start - Inicia medición de ciclos con serialización
; Retorna: RAX = contador inicial
; -----------------------------------------------------------------------------
global measure_cycles_start
measure_cycles_start:
    ; Serializar para asegurar que instrucciones previas terminen
    xor     eax, eax
    cpuid                   ; Barrera de serialización
    rdtsc
    shl     rdx, 32
    or      rax, rdx
    ret

; -----------------------------------------------------------------------------
; measure_cycles_end - Finaliza medición y calcula diferencia
; Parámetro: RCX = valor inicial (Windows x64 calling convention)
; Retorna: RAX = ciclos transcurridos
; -----------------------------------------------------------------------------
global measure_cycles_end
measure_cycles_end:
    ; Leer contador final
    rdtscp                  ; Serializado, más preciso que RDTSC
    shl     rdx, 32
    or      rax, rdx
    
    ; Calcular diferencia
    sub     rax, rcx        ; RAX = final - inicial
    ret

; -----------------------------------------------------------------------------
; prefetch_data - Prefetch de datos a cache L1
; Parámetro: RCX = puntero a datos
; -----------------------------------------------------------------------------
global prefetch_data
prefetch_data:
    prefetcht0 [rcx]        ; Prefetch a todos los niveles de cache
    prefetcht0 [rcx + 64]   ; Siguiente línea de cache
    prefetcht0 [rcx + 128]
    prefetcht0 [rcx + 192]
    ret

; -----------------------------------------------------------------------------
; memory_fence - Barrera de memoria completa
; -----------------------------------------------------------------------------
global memory_fence
memory_fence:
    mfence
    ret
