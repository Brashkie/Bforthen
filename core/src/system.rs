// SPDX-License-Identifier: GPL-3.0-or-later
//! Convivencia con el resto del equipo durante las sesiones largas: prioridad baja del proceso
//! y número de hilos configurable. Llamadas directas al sistema operativo, sin dependencias.
//!
//! - Prioridad baja: el motor usa toda la CPU que esté libre, pero cede en cuanto otro programa
//!   (navegador, editor, juego) la pide; el equipo se nota igual de ágil.
//! - `BF_THREADS=n`: limita los hilos de trabajo (por defecto, todos los núcleos lógicos).

/// Número de hilos de trabajo: `BF_THREADS` si está definida (≥ 1), si no todos los lógicos.
pub fn hilos() -> usize {
    let all = std::thread::available_parallelism().map_or(4, |n| n.get());
    match std::env::var("BF_THREADS")
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
    {
        Some(n) if n >= 1 => n.min(all.max(1) * 4),
        _ => all,
    }
}

#[cfg(windows)]
mod os {
    // kernel32 ya está enlazada por la biblioteca estándar de Rust en Windows
    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn SetPriorityClass(process: isize, class: u32) -> i32;
    }
    pub fn lower() -> bool {
        // SAFETY: pseudo-identificador del proceso propio, siempre válido
        unsafe { SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS) != 0 }
    }
}

#[cfg(unix)]
mod os {
    unsafe extern "C" {
        fn nice(inc: i32) -> i32;
    }
    pub fn lower() -> bool {
        // SAFETY: nice solo cambia la prioridad del proceso propio
        unsafe { nice(10) != -1 }
    }
}

#[cfg(not(any(windows, unix)))]
mod os {
    pub fn lower() -> bool {
        false
    }
}

/// Baja la prioridad del proceso (Windows: «por debajo de lo normal»; Unix: `nice +10`), salvo
/// con `BF_PRIORITY=normal`. Devuelve si quedó en prioridad baja.
pub fn prioridad_baja() -> bool {
    if std::env::var("BF_PRIORITY").is_ok_and(|v| v.trim().eq_ignore_ascii_case("normal")) {
        return false;
    }
    os::lower()
}
