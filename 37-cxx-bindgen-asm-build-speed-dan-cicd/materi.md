[🏠 Daftar Isi](../README.md) · [⬅️ Bab 36](../36-edition-2024-cancellation-safety-dan-rustls-quic/materi.md) · [📝 Latihan Soal Bab 37](./soal.md)

# 🛠️ Bab 37: `bindgen`/`cbindgen`/`cxx`, Inline `asm!`, Akselerasi Build, & CI/CD Rust

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 36](../36-edition-2024-cancellation-safety-dan-rustls-quic/materi.md)** sekaligus **mengembangkan FFI `extern "C"` & build rilis dari [Bab 28](../28-binding-lintas-bahasa-docker-dan-security/materi.md)** serta `build.rs` dari [Bab 24](../24-proc-macro-build-script-no-std-dan-wasm/materi.md). Berikutnya di [Bab 38](../38-fitur-rust-terbaru-provenance-plugin-dan-workspace/materi.md), kita membahas fitur Rust 1.86–1.88+, *strict provenance*, plugin runtime, & ekosistem AI.
>
> **Fokus Pembahasan:**  
> Bab penutup lengkap kurikulum ini membahas teknik integrasi C/C++ skala besar tanpa menulis ratusan deklarasi manual, menyisipkan instruksi mesin **inline assembly**, mempercepat waktu kompilasi & test Rust secara drastis, hingga otomasi **CI/CD & rilis multi-platform**.

---

## 1. Interop C/C++ Otomatis: `bindgen`, `cbindgen`, & `cxx`

Di [Bab 28](../28-binding-lintas-bahasa-docker-dan-security/materi.md), kita menulis `extern "C"` secara manual untuk 1–2 fungsi. Jika proyekmu harus terhubung dengan library C/C++ berisi ratusan struct dan fungsi, gunakan generator otomatis:

| Tool / Crate | Arah Konversi | Kegunaan Praktis |
| :--- | :--- | :--- |
| **`bindgen`** | **C (`.h`) ➔ Rust (`.rs`)** | Otomatis menghasilkan binding Rust dari header C di dalam `build.rs` |
| **`cbindgen`** | **Rust (`.rs`) ➔ C/C++ (`.h`)** | Menghasilkan file header `.h` agar library Rust-mu langsung bisa di-`#include` oleh C/C++ |
| **`cxx`** | **Rust ↔ C++ (Safe Bridge)** | Menghasilkan jembatan aman dua arah untuk tipe C++ (`std::string`, `std::vector`, `UniquePtr`) dengan pengecekan tipe saat kompilasi! |

### Contoh `build.rs` dengan `bindgen` & Jembatan `cxx`

```rust,ignore
// build.rs — otomatis men-generate bindings.rs dari wrapper.h milik library C
fn main() {
    println!("cargo:rerun-if-changed=wrapper.h");
    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .generate()
        .expect("Gagal membuat binding C");
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    bindings.write_to_file(out.join("bindings.rs")).unwrap();
}
```

```rust,ignore
// src/lib.rs — Contoh deklarasi jembatan aman Rust <-> C++ dengan `cxx`
#[cxx::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("proyek/include/mesin.h");
        type MesinCpp;
        fn buat_mesin() -> UniquePtr<MesinCpp>;
        fn proses(self: Pin<&mut MesinCpp>, input: &str) -> i32;
    }
}
```

---

## 2. Inline Assembly (`core::arch::asm!`)

Untuk menulis OS kernel, bootloader, *context switching*, atau mengakses register CPU khusus (*MSR*, *CPU timestamp counter*) langsung dari Rust tanpa file `.s` terpisah, Rust menyediakan makro `core::arch::asm!` (stabil untuk arsitektur utama seperti `x86_64`, `aarch64`, dan `riscv64`):

```rust,ignore
use std::arch::asm;

fn baca_register_contoh() -> u64 {
    let mut hasil: u64 = 5;
    // SAFETY: instruksi `add` sederhana pada register umum tidak merusak memori
    unsafe {
        asm!(
            "add {0}, 10",
            inout(reg) hasil,
            options(pure, nomem, nostack),
        );
    }
    hasil // Menjadi 15
}
```

> [!WARNING]
> Gunakan `asm!` hanya jika intrinsik portabel `std::arch` atau kode Rust aman tidak mampu melakukannya, karena `asm!` bersifat **spesifik arsitektur CPU** (harus dibungkus `#[cfg(target_arch = "...")]`) dan wajib di dalam blok `unsafe`.

---

## 3. Akselerasi Waktu Compile, Test, & Cross-Compile

Keluhan paling umum di proyek Rust besar adalah waktu kompilasi dan linking yang terasa lama. Kombinasi alat berikut mampu memangkas waktu tunggu secara signifikan:

| Alat / Pengaturan | Masalah yang Diselesaikan | Cara Pakai |
| :--- | :--- | :--- |
| **Linker cepat (`lld` / `mold`)** | Fase *linking* binary besar memakan waktu paling lama di Linux/Windows | Atur di `.cargo/config.toml`: `rustflags = ["-C", "link-arg=-fuse-ld=lld"]` (atau `mold`) |
| **`sccache`** | Re-compile dependensi berulang kali antar branch / proyek | `cargo install sccache` + env `RUSTC_WRAPPER=sccache` |
| **`cargo-nextest`** | `cargo test` menjalankan binary test secara lambat | `cargo install cargo-nextest` lalu `cargo nextest run` (tiap test di proses terpisah, super cepat & output rapi) |
| **`cargo-zigbuild` / `cross`** | Cross-compile Linux ARM64/x86_64 dari Windows/macOS tanpa masalah versi `glibc` | `cargo zigbuild --target aarch64-unknown-linux-gnu.2.17 --release` |

---

## 4. Pipeline CI/CD GitHub Actions & Rilis Otomatis (`cargo-dist`)

Standar industri untuk `.github/workflows/ci.yml` proyek Rust modern menggabungkan caching pintar, linter, test cepat, dan audit keamanan:

```yaml
name: Rust CI
on: [push, pull_request]

jobs:
  check-dan-test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --all -- --check
      - run: cargo clippy --all-targets --all-features -- -D warnings
      - run: cargo test --all-features
```

### Otomasi Rilis Binary Multi-Platform (`cargo-dist` & `release-plz`)
- **`cargo-dist`:** menghasilkan workflow GitHub Actions secara otomatis untuk membangun binary Windows (`.msi`/`.zip`), macOS (`.tar.xz` + Homebrew formula), dan Linux (`.tar.xz` + shell installer `curl | sh`) setiap kali kamu membuat git tag!
- **`release-plz`:** otomatis membuat Pull Request update versi `CHANGELOG.md`, `Cargo.toml`, dan mempublikasikan crate ke `crates.io` saat PR di-merge.

---

### Simulasi Checklist CI Lokal Sebelum Push (Pure Rust Script/Test Pattern)

```rust
struct CekCi {
    nama: &'static str,
    perintah: &'static str,
    lulus: bool,
}

fn verifikasi_kesiapan_rilis(daftar: &[CekCi]) -> Result<(), Vec<&'static str>> {
    let gagal: Vec<_> = daftar
        .iter()
        .filter(|c| !c.lulus)
        .map(|c| c.nama)
        .collect();
    if gagal.is_empty() {
        Ok(())
    } else {
        Err(gagal)
    }
}

fn main() {
    let langkah = [
        CekCi { nama: "Format kode", perintah: "cargo fmt --check", lulus: true },
        CekCi { nama: "Linter ketat", perintah: "cargo clippy -- -D warnings", lulus: true },
        CekCi { nama: "Unit & Doc test", perintah: "cargo test", lulus: true },
        CekCi { nama: "Security audit", perintah: "cargo audit", lulus: true },
    ];

    for item in &langkah {
        println!("[OK] {} ({})", item.nama, item.perintah);
    }
    assert!(verifikasi_kesiapan_rilis(&langkah).is_ok());
    println!("Semua gerbang CI siap untuk rilis!");
}
```

---

<div align="center">

⬅️ [Bab 36: Edition 2024, Cancellation Safety & `rustls`/QUIC](../36-edition-2024-cancellation-safety-dan-rustls-quic/materi.md) · [📝 Kerjakan Soal Bab 37](./soal.md) · [Bab 38: Fitur Rust Terbaru, Provenance, Plugin & AI/ML ➡️](../38-fitur-rust-terbaru-provenance-plugin-dan-workspace/materi.md)

</div>
