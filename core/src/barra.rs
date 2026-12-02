// SPDX-License-Identifier: GPL-3.0-or-later
//! Barra de progreso en la terminal para las sesiones largas (`autonomo`): porcentaje de la
//! sesión, tiempo transcurrido y restante, avance del total acumulado y la tarea en curso.
//!
//! Ocupa la última línea y se redibuja cada segundo desde un hilo; los mensajes normales se
//! escriben por encima con [`Barra::println`]. Si la salida no es una terminal (redirigida a un
//! archivo), no se dibuja nada y los mensajes salen tal cual.

use std::io::{IsTerminal, Write};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const WIDTH: usize = 12;
const PARTIAL: [char; 8] = ['░', '▏', '▎', '▍', '▌', '▋', '▊', '▉'];

/// `H:MM:SS`.
pub fn hms(s: u64) -> String {
    format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

/// La barra de `frac` ∈ [0, 1] con bloques de octavos.
fn bar(frac: f64) -> String {
    let eighths = (frac.clamp(0.0, 1.0) * (WIDTH * 8) as f64).round() as usize;
    let (full, part) = (eighths / 8, eighths % 8);
    let mut s = "█".repeat(full);
    if full < WIDTH {
        s.push(PARTIAL[part]);
        s.push_str(&"░".repeat(WIDTH - full - 1));
    }
    s
}

/// Horas para mostrar: `3` o `2.5`.
fn hours(s: u64) -> String {
    let h = s as f64 / 3600.0;
    if (h - h.round()).abs() < 0.01 {
        format!("{}", h.round() as u64)
    } else {
        format!("{h:.1}")
    }
}

/// El texto de la barra (sin dibujar), de unas 80 columnas: `elapsed` y `session` de esta
/// sesión, `done`/`total` del acumulado (sin contar esta sesión en `done`) y la tarea en curso
/// con sus segundos.
pub fn render(
    elapsed: u64,
    session: u64,
    done: u64,
    total: u64,
    task: Option<(&str, u64)>,
) -> String {
    let frac = if session == 0 {
        1.0
    } else {
        elapsed as f64 / session as f64
    };
    let pct = (frac * 100.0).min(100.0).floor() as u64;
    let left = if elapsed >= session {
        "terminando la última tarea".to_string()
    } else {
        format!("faltan {} de {} h", hms(session - elapsed), hours(session))
    };
    let mut s = format!(
        "▕{}▏ {pct:>3}% · {left} · total {:.1}/{} h",
        bar(frac),
        (done + elapsed) as f64 / 3600.0,
        hours(total),
    );
    if let Some((name, secs)) = task {
        s.push_str(&format!(" · {name} {}:{:02}", secs / 60, secs % 60));
    }
    s
}

struct Inner {
    start: Instant,
    session: u64,
    done: u64,
    total: u64,
    task: Option<(String, Instant)>,
    /// Caracteres de la barra dibujada (0: no hay barra en pantalla).
    drawn: usize,
    /// Texto dibujado, para no reescribir lo mismo.
    last: String,
    stop: bool,
}

impl Inner {
    fn text(&self) -> String {
        let task = self
            .task
            .as_ref()
            .map(|(n, t)| (n.as_str(), t.elapsed().as_secs()));
        render(
            self.start.elapsed().as_secs(),
            self.session,
            self.done,
            self.total,
            task,
        )
    }
    fn clear(&mut self, out: &mut impl Write) {
        if self.drawn > 0 {
            let _ = write!(out, "\r{}\r", " ".repeat(self.drawn));
            self.drawn = 0;
        }
    }
    /// Añade a `buf` lo necesario para dibujar la barra; `None` si no ha cambiado.
    fn frame(&mut self, buf: &mut String, force: bool) -> bool {
        let t = self.text();
        if !force && self.drawn > 0 && t == self.last {
            return false;
        }
        let n = t.chars().count();
        // si la nueva es más corta, se borran los restos de la anterior
        let pad = self.drawn.saturating_sub(n);
        buf.push('\r');
        buf.push_str(&t);
        if pad > 0 {
            buf.extend(std::iter::repeat_n(' ', pad));
            buf.push('\r');
            buf.push_str(&t);
        }
        self.drawn = n;
        self.last = t;
        true
    }
    /// Redibuja con una sola escritura en la terminal (y ninguna si no hay cambios).
    fn draw(&mut self, out: &mut impl Write) {
        let mut buf = String::with_capacity(256);
        if self.frame(&mut buf, false) {
            let _ = out.write_all(buf.as_bytes());
            let _ = out.flush();
        }
    }
}

/// Barra viva en la terminal.
pub struct Barra {
    inner: Option<Arc<(Mutex<Inner>, Condvar)>>,
    thread: Option<JoinHandle<()>>,
}

impl Barra {
    /// `session`: segundos de esta sesión; `done`: segundos ya acumulados antes; `total`: los
    /// segundos de toda la ejecución.
    pub fn new(session: u64, done: u64, total: u64) -> Barra {
        if !std::io::stdout().is_terminal() {
            return Barra {
                inner: None,
                thread: None,
            };
        }
        let inner = Arc::new((
            Mutex::new(Inner {
                start: Instant::now(),
                session,
                done,
                total,
                task: None,
                drawn: 0,
                last: String::new(),
                stop: false,
            }),
            Condvar::new(),
        ));
        let shared = Arc::clone(&inner);
        let thread = std::thread::spawn(move || {
            let (m, cv) = &*shared;
            let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
            while !g.stop {
                g.draw(&mut std::io::stdout().lock());
                g = cv
                    .wait_timeout(g, Duration::from_secs(1))
                    .unwrap_or_else(|e| e.into_inner())
                    .0;
            }
            g.clear(&mut std::io::stdout().lock());
            let _ = std::io::stdout().flush();
        });
        Barra {
            inner: Some(inner),
            thread: Some(thread),
        }
    }

    /// Escribe una línea por encima de la barra.
    pub fn println(&self, s: &str) {
        let Some(inner) = &self.inner else {
            println!("{s}");
            return;
        };
        let mut g = inner.0.lock().unwrap_or_else(|e| e.into_inner());
        // borrar la barra, escribir la línea y redibujarla: una sola escritura, sin parpadeo
        let mut buf = String::with_capacity(s.len() + 256);
        buf.push('\r');
        buf.extend(std::iter::repeat_n(' ', g.drawn));
        buf.push('\r');
        buf.push_str(s);
        buf.push('\n');
        g.drawn = 0;
        g.frame(&mut buf, true);
        let mut out = std::io::stdout().lock();
        let _ = out.write_all(buf.as_bytes());
        let _ = out.flush();
    }

    /// La tarea en curso (`None` entre tareas).
    pub fn task(&self, name: Option<&str>) {
        if let Some(inner) = &self.inner {
            let mut g = inner.0.lock().unwrap_or_else(|e| e.into_inner());
            g.task = name.map(|n| (n.to_string(), Instant::now()));
        }
    }

    /// Quita la barra de la pantalla.
    pub fn finish(mut self) {
        self.stop();
    }

    fn stop(&mut self) {
        if let Some(inner) = self.inner.take() {
            inner.0.lock().unwrap_or_else(|e| e.into_inner()).stop = true;
            inner.1.notify_all();
            if let Some(t) = self.thread.take() {
                let _ = t.join();
            }
        }
    }
}

impl Drop for Barra {
    fn drop(&mut self) {
        self.stop();
    }
}
