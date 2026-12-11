//! Bundle identity from the build config (bundle-pack-plan W3/R2): the
//! compiled descriptor strings and the packed manifest derive from ONE value.
fn main() {
    modukit_bundle_identity::emit();
}
