#![cfg(feature = "split")]

#[path = "../../keyboards/phenom/src/role.rs"]
mod role;

use core::future::{pending, ready};

use embassy_futures::block_on;

#[test]
fn startup_elects_only_an_enumerated_usb_half() {
    assert!(block_on(role::primary(ready(()), pending())));
    assert!(!block_on(role::primary(pending(), ready(()))));
    assert!(
        block_on(role::primary(ready(()), ready(()))),
        "enumeration wins at the deadline"
    );
}

#[test]
fn either_primary_places_the_remote_matrix_in_the_other_half() {
    // Phenom's peripheral sends local coordinates. The split driver adds the offset once.
    for primary_right in [false, true] {
        let remote = role::matrix_config(!primary_right, 10, 8);
        assert_eq!((remote.rows, remote.cols), (5, 8));
        assert_eq!(remote.col_offset, 0);
        assert_eq!(remote.row_offset, if primary_right { 0 } else { 5 });
    }
}

#[test]
fn module_identity_does_not_depend_on_usb_role() {
    assert_eq!(role::module_ids(false), (0, 2));
    assert_eq!(role::module_ids(true), (1, 3));
}
