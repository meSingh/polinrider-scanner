// The real indicator set, loaded once per process from ioc/ next to the crate.
// Every target judges input against the same indicators the scanner ships.
use polinrider::Indicators;
use std::path::Path;
use std::sync::OnceLock;

pub fn indicators() -> &'static Indicators {
    static IND: OnceLock<Indicators> = OnceLock::new();
    IND.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ioc");
        match Indicators::load(&dir) {
            Ok(ind) => ind,
            Err(e) => panic!("the indicator set in {} did not load: {e:?}", dir.display()),
        }
    })
}
