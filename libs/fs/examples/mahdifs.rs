//! `mahdifs` — create, inspect and modify mahdios-fs disk images on the host.
//! Run `cargo run -p mahdios-fs --features std --example mahdifs -- help`.

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(mahdios_fs::host::cli(&args));
}
