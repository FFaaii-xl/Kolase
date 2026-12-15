# Kolase Studio — Full Rust Architecture & Reference (`gemini.md`)

## 1. Project Folder & Overview
- **Project Location**: `C:\Users\Advan\.gemini\antigravity\scratch\photo-collage-studio`
- **Stack**: **100% Full Rust** (Rust Core Library + Rust WebAssembly Frontend via `wasm-bindgen`/`web-sys` + Rust `axum` Production HTTP Server). Zero handwritten application JavaScript.
- **Purpose**: A fast, privacy-first, client-side Photo Collage Maker inspired by Pixlr Photo Collage, customized with:
  1. **Pre-defined Collage Title & Auto-Named Image Export**: Define the collage title up front (in the top studio bar or start card); saving exports `<defined-title>.png` / `.jpg` / `.webp` automatically, with an optional rendered Title Header, Footer, or Floating Badge on the image itself.
  2. **Interactive Draggable Grid Dividers & Dynamic Split-Tree**: Recursive proportional `LayoutNode` split-tree (`Row` / `Col` with mutable `weights: Vec<f64>`). Every row/column divider can be dragged interactively on the HTML5 canvas, double-clicked to equalize, optionally synced across aligned grid lines, or dynamically split/merged.
  3. **Custom Cell Shapes**: Vector clipping paths in Rust (`Rect`, `Circle`, `Arch`, `Pill`, `Polaroid`, `Hexagon`, `Diamond`, `Heart`, `Star`) assignable globally or per cell.
  4. **Complete Pixlr Collage Feature Set**:
     - 27 built-in layout templates (1–12 photos) with smart recommendations based on uploaded photo count.
     - Aspect ratio presets (`1:1`, `4:5`, `9:16`, `16:9`, `4:3`, `3:2`, `A4`, and custom `W × H` px), inner gap, outer margin, corner radius, cell borders, and drop shadows.
     - Drag-and-drop upload, clipboard paste (`Ctrl+V`), photo tray drag-to-cell, cell-to-cell swap (`⇄` grip or `Shift` + drag), per-cell pan, scroll-wheel zoom, 90° & fine rotation, and flip X/Y.
     - Solid, linear gradient, procedural pattern, and blurred-photo backgrounds.
     - Per-photo filter presets & manual adjustments (brightness, contrast, saturation, sepia, grayscale) + "Apply to All".
     - Draggable/resizable text layers and stickers (built-in vector stickers + custom PNG logo/watermark upload).

## 2. Important Architectural Decisions
- **3-Crate Cargo Workspace**:
  1. `crates/collage-core`: Pure Rust domain & geometry engine (`serde` + `serde_json` only). Holds the recursive split-tree solver (`compute_layout`), divider weight redistribution (`resize_divider`), dynamic cell split/delete, template catalog, smart photo-count matcher, and cross-platform filename sanitizer (`format_export_filename`). Fully tested via `cargo test -p collage-core`.
  2. `crates/collage-wasm`: 100% Rust browser application compiled to `wasm32-unknown-unknown` with `wasm-bindgen` and `web-sys`. Renders both the interactive 60fps workspace canvas and `1x`/`2x`/`3x` high-resolution offscreen export canvas through the exact same Rust `CanvasRenderingContext2d` pipeline, and manages DOM state, Undo/Redo history, pointer hit-testing, and `localStorage` presets.
  3. `crates/collage-server`: Pure Rust `axum` + `tokio` + `tower-http` web server serving `static/` (including compiled `static/pkg/*.wasm`), gzip compression, proper `application/wasm` MIME headers, and `/healthz` for VPS Docker/reverse-proxy healthchecks.
- **Zero C/FFI Dependencies**: Every crate in the dependency graph is 100% pure Rust (using `flate2`'s default `miniz_oxide` backend), enabling native compilation on Windows (`x86_64-pc-windows-gnu` without Visual Studio C++ bloat) and fast multi-stage Linux Docker builds for VPS deployment.

## 3. Database & Persistence Configuration
- **Backend Database**: None required (100% client-side image processing; zero photo uploads leave the browser, keeping VPS RAM <20 MB and eliminating storage costs).
- **Client Storage**: Browser `localStorage` (`kolase_rust_presets_v1` for saved custom layout/brand presets, `kolase_rust_draft_v1` for session state & pre-defined title).

## 4. Build & VPS Deployment Commands
- **Local Build & Run (Windows PowerShell)**:
  ```powershell
  .\build.ps1
  cargo run -p collage-server --release
  # Opens at http://127.0.0.1:8080
  ```
- **VPS Deployment (Docker Compose)**:
  ```bash
  docker compose up -d --build
  # Listens on 0.0.0.0:8080 (ready behind Nginx / Caddy / Cloudflare SSL)
  ```

## 5. Project Milestones
- [x] **M1**: Create Full Rust Cargo workspace folder structure & `gemini.md` reference.
- [ ] **M2**: Configure Rust toolchain (`wasm32-unknown-unknown` + `wasm-bindgen-cli`).
- [ ] **M3**: Build & unit-test `collage-core` (split-tree engine, 27 templates, filename sanitizer).
- [ ] **M4**: Build `collage-wasm` (Rust Canvas 2D renderer, custom shapes, draggable dividers, filters, overlays, pre-defined title export) + darkroom slate UI (`static/index.html`, `static/style.css`).
- [ ] **M5**: Build `collage-server` (`axum`) + multi-stage Rust `Dockerfile` & `docker-compose.yml` for VPS deployment.
- [ ] **M6**: Run `cargo test`, build WASM + server binaries, and verify end-to-end in the live browser.
