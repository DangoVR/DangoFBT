#![windows_subsystem = "windows"]

#[link(name = "dangofbt_native", kind = "raw-dylib")]
unsafe extern "C" {
    safe fn dangofbt_main() -> i32;
}

fn main() {
    std::process::exit(dangofbt_main());
}
