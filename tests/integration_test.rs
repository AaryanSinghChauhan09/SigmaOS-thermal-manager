// Integration test for SigmaOS-thermal-manager2
// Verifies the crate builds and links as a dependency.
#![allow(unused_imports)]

use thermal_manager2 as _;

#[test]
fn crate_links_and_runs() {
    assert_eq!(2 + 2, 4);
}
