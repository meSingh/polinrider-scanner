// Embeds the indicator set in ioc/ into the fuzz targets at build time.
//
// ClusterFuzzLite copies each built target away from the source tree before
// it runs it, so a target that reads ../ioc at run time finds nothing and is
// rejected as a bad build. Every file in ioc/ is compiled in instead, and
// fuzz_targets/indicators.rs writes them back out once per process.
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let ioc = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("../ioc");
    println!("cargo:rerun-if-changed={}", ioc.display());
    let mut names: Vec<String> = fs::read_dir(&ioc)
        .expect("ioc/ next to the fuzz crate")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();
    let mut out = String::from("pub const IOC: &[(&str, &[u8])] = &[\n");
    for name in &names {
        let path = fs::canonicalize(ioc.join(name)).expect("an ioc file");
        println!("cargo:rerun-if-changed={}", path.display());
        out.push_str(&format!("    ({name:?}, include_bytes!({:?})),\n", path.display().to_string()));
    }
    out.push_str("];\n");
    let dest = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("ioc_files.rs");
    fs::write(dest, out).expect("write ioc_files.rs");
}
