# Msi Ec App

lightweight Linux desktop GUI written in Rust (`iced`) for monitoring and controlling MSI laptop EC settings 
via `/sys/devices/platform/msi-ec`.
Allows switching performance and fan modes, toggling Cooler Boost, adjusting keyboard backlight, and viewing 
real-time CPU/GPU temperatures.
  
## Requirements
- Linux with the `msi-ec` kernel module loaded 
- Rust toolchain (`cargo`)
- Write permissions for `/sys/devices/platform/msi-ec` (e.g. via `udev` rules)
  
## Build & Run
  
```bash 
cargo run --release