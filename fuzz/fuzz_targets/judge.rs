// git_local::judge: does this file, at this path, carry an indicator? The
// input is a path, a NUL byte, then the file's bytes. It must answer, never
// panic, whatever the path or the bytes.
#![no_main]
use libfuzzer_sys::fuzz_target;

#[path = "indicators.rs"]
mod indicators;

fuzz_target!(|data: &[u8]| {
    let (path, bytes) = match data.iter().position(|&b| b == 0) {
        Some(at) => (&data[..at], &data[at + 1..]),
        None => (&b"postcss.config.mjs"[..], data),
    };
    let path = String::from_utf8_lossy(path);
    let _ = polinrider::git_local::judge(&path, bytes, indicators::indicators());
});
