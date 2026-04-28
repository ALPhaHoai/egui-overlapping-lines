# Overlapping Lines Visualization

A Rust application built with [egui](https://github.com/emilk/egui) and [walkers](https://github.com/podusowski/walkers) that demonstrates **20 different methods** for visualizing overlapping lines on an interactive map.

![Rust](https://img.shields.io/badge/Rust-1.75+-orange?logo=rust)
![egui](https://img.shields.io/badge/egui-0.33-blue)

## Screenshots

| Offset Parallel | Transparency Overlap | Dash Pattern |
|:---:|:---:|:---:|
| ![Offset Parallel](screenshots/01_offset_parallel.png) | ![Transparency Overlap](screenshots/02_transparency_overlap.png) | ![Dash Pattern](screenshots/03_dash_pattern.png) |

| Gradient Width | Alternating Segments |
|:---:|:---:|
| ![Gradient Width](screenshots/04_gradient_width.png) | ![Alternating Segments](screenshots/05_alternating_segments.png) |

## Features

- **20 Visualization Methods**: Explore various techniques for displaying overlapping routes:
  1. Offset Parallel
  2. Transparency Overlap
  3. Dash Pattern
  4. Gradient Width
  5. Alternating Segments
  6. Rainbow Stack
  7. Pulse Animation
  8. Border Outline
  9. Glow Effect
  10. Zigzag Pattern
  11. Dotted Lines
  12. Arrow Markers
  13. Twisted Braid
  14. Shadow Depth
  15. Color Blend
  16. Wave Animation
  17. Casing Style
  18. Halo Effect
  19. Gradient Color
  20. Interactive Hover

- **Multiple Tile Providers**: Switch between different map tile sources:
  - OpenStreetMap
  - Google Roadmap
  - Google Satellite
  - Google Terrain
  - Google Hybrid

- **Interactive Legend**: Click on routes in the legend to bring them to the front.

## Prerequisites

- Rust 2024 Edition (1.75+)
- Internet connection (for fetching map tiles)

## Installation

```bash
git clone <repository-url>
cd overlapping-lines
cargo build --release
```

## Usage

```bash
cargo run --release
```

Use the left panel to switch between visualization methods. The map is interactive—you can pan and zoom.

## Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `eframe` | 0.33.3 | egui framework |
| `walkers` | 0.50.0 | Map widget |
| `tokio` | 1.x | Async runtime |
| `reqwest` | 0.12 | HTTP client |

## License

MIT
