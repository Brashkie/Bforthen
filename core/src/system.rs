// SPDX-License-Identifier: GPL-3.0-or-later
//! Sharing the machine during long sessions: low process priority and a configurable number of
//! threads. Direct calls to the operating system, with no dependencies.
//!
//! - Low priority: the engine uses all the free CPU, but yields as soon as another program
//!   (browser, editor, game) asks for it; the machine feels just as responsive.
//! - `BF_THREADS=n`: limits the worker threads (by default, all the logical cores).

/// Number of worker threads: `BF_THREADS` if it is set (≥ 1), otherwise all the logical ones.
pub fn threads() -> usize {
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
    // kernel32 is already linked by Rust's standard library on Windows
    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn SetPriorityClass(process: isize, class: u32) -> i32;
    }
    pub fn lower() -> bool {
        // SAFETY: pseudo-handle of our own process, always valid
        unsafe { SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS) != 0 }
    }
}

#[cfg(unix)]
mod os {
    unsafe extern "C" {
        fn nice(inc: i32) -> i32;
    }
    pub fn lower() -> bool {
        // SAFETY: nice only changes the priority of our own process
        unsafe { nice(10) != -1 }
    }
}

#[cfg(not(any(windows, unix)))]
mod os {
    pub fn lower() -> bool {
        false
    }
}

/// Lowers the process priority (Windows: "below normal"; Unix: `nice +10`), except with
/// `BF_PRIORITY=normal`. Returns whether it ended up at low priority.
pub fn lower_priority() -> bool {
    if std::env::var("BF_PRIORITY").is_ok_and(|v| v.trim().eq_ignore_ascii_case("normal")) {
        return false;
    }
    os::lower()
}
