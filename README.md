# rbx-engine

> A Rust-based Roblox engine focused on maximum FPS using DirectX 12

[![Build Status](https://img.shields.io/badge/build-passing-brightgreen)]()
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)]()
[![Rust Version](https://img.shields.io/badge/rust-1.75%2B-orange)]()

## Overview

`rbx-engine` is an experimental Rust project aiming to build a high-performance Roblox-compatible engine from scratch. The primary focus is achieving maximum FPS through:

- **DirectX 12** - Low-level GPU control for optimal rendering performance
- **Multi-threaded architecture** - Utilize all CPU cores for physics, scripting, and rendering
- **Modern Rust** - Memory safety without garbage collection pauses
- **Efficient asset pipeline** - Fast loading and streaming of Roblox assets

## Current Status

🚧 **Early Development** - This project is in its infancy. Currently implementing:
- [x] DirectX 12 renderer initialization
- [x] Window management with winit
- [x] Basic render loop with frame pacing
- [x] .rbxl file parsing (via `rbxl` crate)
- [x] Asset loading (textures, glTF meshes)
- [ ] Luau VM integration (via `mluau`)
- [ ] Physics engine (Rapier)
- [ ] Networking layer
- [ ] Full Roblox API compatibility

## Architecture

```
rbx-engine/
├── src/
│   ├── main.rs           # Application entry point
│   ├── lib.rs            # Library exports
│   ├── platform/         # Window & event loop (winit)
│   ├── renderer/         # DirectX 12 renderer
│   ├── scene/            # Scene graph & .rbxl loading
│   └── assets/           # Texture/mesh management
├── Cargo.toml
└── README.md
```

## Getting Started

### Prerequisites

- **Windows 10/11** (DirectX 12 requirement)
- **Rust 1.75+** (`rustup install stable`)
- **Visual Studio 2022** with C++ workload (for Windows SDK)
- **DirectX 12 compatible GPU**

### Building

```bash
git clone https://github.com/yourusername/rbx-engine
cd rbx-engine
cargo build --release
```

### Running

```bash
cargo run --release
```

The engine will open a window with a dark blue background (clear color test). Press `Escape` to exit.

### Loading a Place File

```bash
cargo run --release -- path/to/place.rbxl
```

## Performance Goals

| Metric | Target |
|--------|--------|
| Frame time (empty scene) | < 2ms (500+ FPS) |
| Frame time (complex scene) | < 16.67ms (60+ FPS) |
| Memory usage | < 2GB for typical places |
| Startup time | < 3 seconds |

## Related Projects

- **[Rook](https://github.com/AsyncFinn/rook)** - Rust Roblox engine using wgpu/Luau/Rapier
- **[Rove](https://github.com/alexkkork/rove)** - Rust Roblox client with browser preview
- **[roblox-rs](https://github.com/DunnoConz/roblox-rs)** - Rust to Luau compiler

## Contributing

This is a learning project, but contributions are welcome! Please:

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run `cargo fmt && cargo clippy`
5. Submit a PR

## License

Licensed under either of:
- MIT license ([LICENSE-MIT](LICENSE-MIT))
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))

at your option.

## Disclaimer

This project is **not affiliated with Roblox Corporation**. "Roblox" is a trademark of Roblox Corporation. This is an independent educational project for learning graphics programming and engine architecture.