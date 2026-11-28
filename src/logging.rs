// Minimal logger: verbose opt-in, warnings/errors always visible. No dependency, no hot-loop cost.
use std::sync::atomic::{AtomicBool, Ordering};

static VERBOSE: AtomicBool = AtomicBool::new(false);

pub fn init(verbose: bool) { VERBOSE.store(verbose, Ordering::Relaxed); }
pub fn enabled() -> bool { VERBOSE.load(Ordering::Relaxed) }

pub fn info(msg: impl AsRef<str>) { if enabled() { eprintln!("[metou] {}", msg.as_ref()); } }
pub fn warn(msg: impl AsRef<str>) { eprintln!("[metou] warning: {}", msg.as_ref()); }
pub fn error(msg: impl AsRef<str>) { eprintln!("[metou] error: {}", msg.as_ref()); }
