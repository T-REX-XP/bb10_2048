#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

#[cfg(target_os = "none")]
mod device;

#[cfg(target_os = "none")]
bb10_sdl::sdl_link_prims!();

#[cfg(not(target_os = "none"))]
fn main() {
    eprintln!("Tile Foundry runs on BlackBerry 10. See README.md for the ARM build.");
}
