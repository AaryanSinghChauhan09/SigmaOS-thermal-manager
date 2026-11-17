//! SigmaOS-thermal-manager2 — thin CLI entry point.
//!
//! The library lives in `src/lib.rs`; this binary only wires argv/stdout.

use sigmaos_thermal_manager2_lib::Component;

fn main() {
    let mut component = Component::new();
    if let Err(e) = component.init().and_then(|_| component.run()) {
        eprintln!("SigmaOS-thermal-manager2: {e}");
        std::process::exit(1);
    }
    println!("SigmaOS-thermal-manager2: ok");
}
