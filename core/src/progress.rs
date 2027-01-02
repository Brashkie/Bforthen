// SPDX-License-Identifier: GPL-3.0-or-later
//! Progress bar in the terminal for long sessions (`autonomous`): percentage of the session, time
//! elapsed and left, progress of the accumulated total and the current task.
//!
//! It takes the last line and is redrawn every second from a thread; normal messages are written
//! above it with [`Bar::println`]. If the output is not a terminal (redirected to a file), nothing
//! is drawn and the messages come out as they are.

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

/// The bar of `frac` ∈ [0, 1] with blocks of eighths.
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

/// Hours to show: `3` or `2.5`.
fn hours(s: u64) -> String {
    let h = s as f64 / 3600.0;
    if (h - h.round()).abs() < 0.01 {
        format!("{}", h.round() as u64)
    } else {
        format!("{h:.1}")
    }
}

/// The text of the bar (not drawn), about 80 columns: `elapsed` and `session` of this session,
/// `done`/`total` of the accumulated time (without counting this session in `done`) and the current
/// task with its seconds.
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
        "finishing the last task".to_string()
    } else {
        format!("{} of {} h left", hms(session - elapsed), hours(session))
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
    /// Characters of the drawn bar (0: there is no bar on screen).
    drawn: usize,
    /// The drawn text, so the same thing is not rewritten.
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
    /// Appends to `buf` what is needed to draw the bar; `None` if it has not changed.
    fn frame(&mut self, buf: &mut String, force: bool) -> bool {
        let t = self.text();
        if !force && self.drawn > 0 && t == self.last {
            return false;
        }
        let n = t.chars().count();
        // if the new one is shorter, the remains of the previous one are erased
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
    /// Redraws with a single write to the terminal (and none if nothing changed).
    fn draw(&mut self, out: &mut impl Write) {
        let mut buf = String::with_capacity(256);
        if self.frame(&mut buf, false) {
            let _ = out.write_all(buf.as_bytes());
            let _ = out.flush();
        }
    }
}

/// A live bar in the terminal.
pub struct Bar {
    inner: Option<Arc<(Mutex<Inner>, Condvar)>>,
    thread: Option<JoinHandle<()>>,
}

impl Bar {
    /// `session`: seconds of this session; `done`: seconds already accumulated before; `total`: the
    /// seconds of the whole run.
    pub fn new(session: u64, done: u64, total: u64) -> Bar {
        if !std::io::stdout().is_terminal() {
            return Bar {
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
        Bar {
            inner: Some(inner),
            thread: Some(thread),
        }
    }

    /// Writes a line above the bar.
    pub fn println(&self, s: &str) {
        let Some(inner) = &self.inner else {
            println!("{s}");
            return;
        };
        let mut g = inner.0.lock().unwrap_or_else(|e| e.into_inner());
        // erase the bar, write the line and redraw it: a single write, no flicker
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

    /// The current task (`None` between tasks).
    pub fn task(&self, name: Option<&str>) {
        if let Some(inner) = &self.inner {
            let mut g = inner.0.lock().unwrap_or_else(|e| e.into_inner());
            g.task = name.map(|n| (n.to_string(), Instant::now()));
        }
    }

    /// Removes the bar from the screen.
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

impl Drop for Bar {
    fn drop(&mut self) {
        self.stop();
    }
}
