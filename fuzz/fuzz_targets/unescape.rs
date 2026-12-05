// unescape: \uXXXX, \u{...} and \xNN decoding (ADR-0040). Malformed and
// truncated escapes must decode to something or to nothing, never panic.
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = polinrider::unescape::has_escape(data);
    let text = String::from_utf8_lossy(data);
    let _ = polinrider::unescape::decode(&text);
});
