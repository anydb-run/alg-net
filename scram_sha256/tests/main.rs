use aok::{OK, Void};
use log::info;

#[ctor::ctor(unsafe)]
fn _log_init() {
  log_init::init();
}

#[test]
fn test_init() -> Void {
  info!("> scram_sha256 test init");
  OK
}
