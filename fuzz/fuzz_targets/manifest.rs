// manifest: the package names and releases a package.json or lockfile
// installs. A file that is not what its name says must come back as an
// error, never a panic, in every format the scanner reads.
#![no_main]
use libfuzzer_sys::fuzz_target;

const NAMES: [&str; 4] = ["package.json", "package-lock.json", "yarn.lock", "pnpm-lock.yaml"];

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    for name in NAMES {
        let _ = polinrider::manifest::package_names(name, &text);
        let _ = polinrider::manifest::package_releases(name, &text);
    }
});
