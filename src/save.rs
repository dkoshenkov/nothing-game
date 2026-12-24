#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

#[cfg(target_arch = "wasm32")]
fn saved() -> Option<String> {
    storage()?.get_item("vyhino.wait").ok()?
}

#[cfg(not(target_arch = "wasm32"))]
fn saved() -> Option<String> {
    std::fs::read_to_string("vyhino.save").ok()
}

pub fn load_time() -> f64 {
    saved()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or_default() as f64
}

pub fn save(seconds: u32) {
    let s = seconds.to_string();
    #[cfg(target_arch = "wasm32")]
    if let Some(db) = storage() {
        let _ = db.set_item("vyhino.wait", &s);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = std::fs::write("vyhino.save", s);
}
