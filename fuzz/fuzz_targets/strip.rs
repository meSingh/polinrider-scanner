// strip::plan: what would `clean` cut out of this file? A file it cannot
// clean safely must be refused, never a panic and never a partial cut.
#![no_main]
use libfuzzer_sys::fuzz_target;

#[path = "indicators.rs"]
mod indicators;

fuzz_target!(|data: &[u8]| {
    let _ = polinrider::strip::plan(data, indicators::indicators());
});
