#[test]
#[cfg_attr(miri, ignore = "host-side binding regeneration")]
fn generate_bindings() {
    windows_bindgen::bindgen(["--etc", "bindings.txt"]);
}
