# Kolase Studio — 100% Rust WASM Photo Collage Maker

**Kolase Studio** adalah aplikasi pembuat kolase foto berbasis **100% Rust** (Core Engine + WebAssembly Frontend + Axum Static Server) yang berjalan langsung di browser tanpa upload foto ke server (cepat, privat, dan siap deploy ke VPS / aaPanel).

## Fitur Utama
- **Project-Wide Collage Title & Auto-Named Export**:
  - Tentukan judul project di bar atas; setiap ekspor otomatis memakai nama file aman (`<Judul Project>.png` atau `<Judul Project> - 1.png`, `- 2.png`, dst. untuk multi-kolase).
  - Opsi menampilkan judul langsung di gambar (**Top Header**, **Bottom Footer**, atau **Floating Pill Badge**).
- **Multi-Collage Tabs & Batch Auto-Fill**:
  - Upload banyak foto sekaligus (misal 20 foto), urutkan berdasarkan **Nama (A–Z)** atau **Date Modified (Old–New / New–Old)**, pilih jumlah foto per kolase (`2/pg`, `3/pg`, `4/pg`, `5/pg`, `6/pg`, `9/pg`), lalu klik **Auto**.
  - Aplikasi otomatis membuat seluruh tab kolase dan menempelkan foto berurutan, sementara setiap tab tetap bisa dikustomisasi terpisah.
  - **Used-Photo Marker (`✓`)** di Photo Tray menandai foto yang sedang dipakai di kolase aktif.
- **Interactive Draggable Dividers**:
  - Geser garis pembatas antar sel langsung di kanvas untuk mengubah ukuran proporsional, atau double-click untuk menyamakan ukuran.
  - Split sel horizontal/vertikal atau hapus sel secara dinamis.
- **Custom Cell Shapes & Styling**:
  - Bentuk sel: `Rectangle`, `Circle`, `Arch`, `Pill`, `Polaroid`, `Hexagon`, `Diamond`, `Heart`, `Star`.
  - Pengaturan spacing, outer margin, corner radius, border, drop shadow, background (`Solid`, `Gradient`, `Pattern`, `Blurred Photo`), filter warna, teks, stiker vektor, dan upload logo/watermark PNG.
- **Optimasi Performa**:
  - Menggunakan `Blob ObjectURL` (tanpa overhead base64 di RAM) dan `requestAnimationFrame` throttling untuk interaksi 60fps.

## Arsitektur Workspace (`crates/`)
1. `crates/collage-core`: Engine geometri split-tree rekursif, 27 template kolase, smart suggestion, dan formatter nama file (`cargo test -p collage-core`).
2. `crates/collage-wasm`: Frontend Rust WebAssembly (`wasm32-unknown-unknown` + `wasm-bindgen` + `web-sys`) dengan HTML5 Canvas 2D renderer.
3. `crates/collage-server`: Server HTTP statis `axum` + `tokio` + `tower-http` (kompresi gzip & endpoint `/healthz`).

## Cara Build Lokal (Windows PowerShell)
```powershell
.\build.ps1
```
Output WASM akan digenerate ke `static/pkg/`. Untuk preview lokal:
```powershell
python -m http.server 8080 --directory static
```

## Deploy ke aaPanel (Nginx Pure Static)
1. Upload isi folder `static/` ke `/www/wwwroot/kolase`.
2. Di aaPanel → **Website** → **Add site** → isi domain/IP:port (misal `192.168.2.230:8088`), pilih **Pure static**.
3. Di **Conf → Config**, tambahkan di dalam blok `server { ... }`:
   ```nginx
   types {
       application/wasm wasm;
   }
   gzip on;
   gzip_types text/plain text/css application/javascript application/wasm;
   ```
4. Klik **Save**.

## Deploy ke VPS via Docker Compose
```bash
docker compose up -d --build
```
