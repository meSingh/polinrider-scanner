// The real indicator set, loaded once per process. fuzz/build.rs compiles
// every file in ioc/ into the target, because ClusterFuzzLite runs a target
// away from the source tree. They are written to a fresh directory under the
// system's temporary directory and loaded from there, the way the scanner
// loads them, so every target judges input against the indicators it ships.
use polinrider::Indicators;
use std::sync::OnceLock;

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/ioc_files.rs"));
}

pub fn indicators() -> &'static Indicators {
    static IND: OnceLock<Indicators> = OnceLock::new();
    IND.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("polinrider-fuzz-ioc-{}", std::process::id()));
        if let Err(e) = std::fs::create_dir_all(&dir) {
            panic!("could not make {}: {e}", dir.display());
        }
        for (name, bytes) in embedded::IOC {
            if let Err(e) = std::fs::write(dir.join(name), bytes) {
                panic!("could not write {name} to {}: {e}", dir.display());
            }
        }
        match Indicators::load(&dir) {
            Ok(ind) => ind,
            Err(e) => panic!("the embedded indicator set did not load: {e:?}"),
        }
    })
}
