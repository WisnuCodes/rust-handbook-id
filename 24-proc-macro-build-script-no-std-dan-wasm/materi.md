[🏠 Daftar Isi](../README.md) · [⬅️ Bab 23](../23-testing-lanjutan-dan-async-ekosistem/materi.md) · [📝 Latihan Soal Bab 24](./soal.md)

# 🔴 Bab 24: `build.rs`, Procedural Macro, `#![no_std]`, WebAssembly & Ekosistem GUI/Game

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 23](../23-testing-lanjutan-dan-async-ekosistem/materi.md)** sekaligus mengembangkan pengenalan `macro_rules!` & cargo crates dari [Bab 11](../11-cargo-crates-macro-dan-ekosistem/materi.md) serta [Bab 19](../19-type-state-const-generics-serde-dan-cli/materi.md). Kita mempelajari `build.rs`, Procedural Macro (`syn`/`quote`), `#![no_std]`, WebAssembly, dan ekosistem GUI/Game—lalu mendalami concurrency & type-system tingkat lanjut di [Bab 25](../25-send-sync-rayon-dan-type-system-ekstrem/materi.md).
>
> **Target Belajar Bab Ini:**
> - Memahami peran **Build Script (`build.rs`)** dan *compile-time code generation* (`OUT_DIR`, `env!`, `include!`).
> - Mengerti anatomi **Procedural Macro (`#[derive(...)]`)** menggunakan `syn` dan `quote`.
> - Memahami perbedaan `#![no_std]` (`core` + `alloc`) untuk **Embedded / OS Kernel** dan target **WebAssembly (`wasm32`)**.
> - Mengenal peta ekosistem **Desktop GUI (`tauri`, `egui`)** dan **Game Engine (`bevy`)** di Rust.

---

## 1. Build Script (`build.rs`) & `include!`

Jika kamu meletakkan file bernama **`build.rs`** tepat di sebelah `Cargo.toml` (root proyek), Cargo otomatis mengompilasi dan menjalankan `build.rs` **sebelum** mengompilasi kode utama di `src/`!

Kegunaan utama `build.rs`:
1. Menyisipkan metadata saat build (misal hash commit Git atau tanggal build) lewat `println!("cargo:rustc-env=NAMA=nilai");`, yang lalu dibaca di `src/main.rs` memakai macro **`env!("NAMA")`**.
2. Meng-compile kode C/C++ atau meng-generate file Rust dari file `.proto` / skema SQL ke folder **`OUT_DIR`**, lalu menyertakannya ke `src/` lewat `include!(concat!(env!("OUT_DIR"), "/hasil.rs"))`.

Contoh pola `build.rs` (tidak dijalankan standalone karena merupakan file khusus proyek Cargo):
```rust,ignore
// File: build.rs (di root proyek sejajar Cargo.toml)
fn main() {
    // Beri tahu Cargo agar menjalankan ulang build.rs jika file skema berubah
    println!("cargo:rerun-if-changed=skema.json");
    // Ekspor env var waktu kompilasi agar bisa dibaca dengan env!("VERSI_BUILD")
    println!("cargo:rustc-env=VERSI_BUILD=2026.12-prod");
}
```
Sedangkan macro bawaan `env!()` / `option_env!()` bisa langsung dipakai di kode Rust biasa:
```rust
fn main() {
    // env!("CARGO_PKG_NAME") otomatis diisi Cargo, atau saat compile via rustc pakai option_env!
    let versi_rust = option_env!("CARGO_PKG_VERSION").unwrap_or("standalone-rustc");
    println!("Target OS: {} | Arch: {} | Versi paket: {}", std::env::consts::OS, std::env::consts::ARCH, versi_rust);
}
```

---

## 2. Anatomi Procedural Macro (`#[derive(...)]`)

Berbeda dengan `macro_rules!` (Bab 11) yang bekerja di proyek yang sama, **Procedural Macro** harus berada di **crate terpisah** dengan setting di `Cargo.toml`:
```toml
[lib]
proc-macro = true

[dependencies]
syn = "2"
quote = "1"
```
Cara kerjanya terdiri dari 3 langkah sederhana:
1. Compiler mengirim potongan kode struct/fungsi sebagai **`TokenStream`** ke fungsi proc-macro.
2. **`syn::parse_macro_input!`** mengubah token mentah menjadi struktur data AST (`DeriveInput`) sehingga kita bisa membaca nama struct dan field-nya.
3. **`quote::quote! { ... }`** menyusun kode Rust hasil generasi (misalnya `impl NamaTrait for #nama_struct { ... }`) lalu mengembalikannya sebagai `TokenStream`.

```rust,ignore
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(NamaTipe)]
pub fn derive_nama_tipe(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);
    let nama = &ast.ident;

    let hasil = quote! {
        impl #nama {
            pub fn nama_tipe() -> &'static str {
                stringify!(#nama)
            }
        }
    };
    hasil.into()
}
```

---

## 3. `#![no_std]` (Embedded / OS) & WebAssembly (`wasm32`)

```mermaid
flowchart TD
    CORE["core (Tanpa OS, Tanpa Heap)\nOption, Result, Iterator, Slice, Primitive"] --> ALLOC["alloc (Butuh allocator Heap)\nString, Vec, Box, Rc, Arc"]
    ALLOC --> STD["std (Butuh OS lengkap)\nFile I/O, Thread, TcpListener, env, Instant"]
```

### A. `#![no_std]` (Mikrokontroler, Firmware, Kernel OS)
Secara default, program Rust menautkan crate **`std`** yang bergantung pada Sistem Operasi (Windows/Linux/macOS) untuk file, thread, dan jaringan. Pada perangkat *bare-metal* tanpa OS (seperti ESP32, STM32, Arduino, atau kernel OS), tambahkan `#![no_std]` di baris paling atas `lib.rs` / `main.rs`.
- Di mode `no_std`, kamu memakai **`core::...`** (pengganti `std::...`) dan wajib mendefinisikan `#[panic_handler]`.
- Tipe dasar seperti `Option`, `Result`, slice, dan `Iterator` tetap berfungsi penuh di `core` dengan biaya nol!

```rust
// Contoh penulisan gaya core-friendly (bekerja baik di std maupun no_std!):
fn hitung_rata_slice(angka: &[i32]) -> Option<i32> {
    if angka.is_empty() {
        return None;
    }
    let total: i32 = core::iter::Iterator::sum(angka.iter());
    Some(total / angka.len() as i32)
}

fn main() {
    println!("Rata-rata: {:?}", hitung_rata_slice(&[10, 20, 30]));
}
```

### B. WebAssembly (`wasm32-unknown-unknown` & `wasm-bindgen`)
Rust adalah salah satu bahasa terbaik untuk **WebAssembly (WASM)** karena tidak membawa *runtime Garbage Collector* sehingga ukuran file `.wasm` sangat kecil dan kecepatannya mendekati native di browser!
Dengan crate **`wasm-bindgen`** dan tool **`wasm-pack`**, kamu menandai fungsi Rust dengan `#[wasm_bindgen]` agar langsung bisa di-`import` dari JavaScript/TypeScript.

```rust,ignore
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn tambah_cepat(a: i32, b: i32) -> i32 {
    a + b
}
```

---

## 4. Peta Jalur Spesialisasi Ekosistem Rust

Jika kamu sudah menguasai bahasa Rust dan ingin membangun produk nyata di bidang tertentu, berikut crate/framework andalan di tiap domain:

| Domain | Framework / Crate Utama | Karakteristik |
| :--- | :--- | :--- |
| **Web Backend & REST/gRPC** | **`axum`**, **`actix-web`**, **`tonic`** | Sangat cepat, hemat RAM, aman dari *data race* |
| **Aplikasi Desktop (Web UI)** | **`tauri`** | Backend Rust + UI HTML/React/Vue; ukuran installer jauh lebih kecil dari Electron |
| **Native GUI (Murni Rust)** | **`egui`**, **`iced`**, **`slint`** | Langsung render GPU tanpa browser/Chromium |
| **Game Development** | **`bevy`** | Arsitektur modern berbasis **ECS** (*Entity Component System*) |
| **CLI & Developer Tools** | **`clap`**, **`ratatui`** (TUI terminal) | Binary tunggal tanpa ketergantungan runtime |
| **Embedded & IoT** | **`embassy`**, **`esp-hal`** | Async concurrency ringan langsung di mikrokontroler tanpa OS |

---

<div align="center">

⬅️ [Bab 23: Testing Lanjutan & Async Ekosistem](../23-testing-lanjutan-dan-async-ekosistem/materi.md) · [📝 Kerjakan Soal Bab 24](./soal.md) · ➡️ [Bab 25: `Send`/`Sync`, `rayon` & Type System Ekstrem](../25-send-sync-rayon-dan-type-system-ekstrem/materi.md)

</div>
