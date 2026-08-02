//! Generate typed localization constants (`res::str::…`, `res::locales`) from `resource/`.
fn main() {
    day_build::generate_resources().expect("day-build: resource codegen");
}
