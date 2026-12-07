#[test]
#[cfg_attr(miri, ignore = "host-side binding regeneration")]
fn generate_bindings() {
    let changed = windows_bindgen::bindgen(["--etc", "bindings.txt"]);

    assert!(
        !changed,
        "Windows bindings were outdated and have been updated; commit the changes",
    );
}
