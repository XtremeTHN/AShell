use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex},
};

static FRAMES: LazyLock<Mutex<HashMap<&'static str, u64>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn log_frame(id: &'static str) {
    let mut frames = FRAMES.lock().unwrap();
    let count = frames.entry(id).or_insert(0);
    log::debug!("{}: {}", id, count);
    *count += 1;
}
