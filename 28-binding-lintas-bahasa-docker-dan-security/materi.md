[🏠 Daftar Isi](../README.md) · [⬅️ Bab 27](../27-regex-parsing-kriptografi-dan-realtime/materi.md) · [📝 Latihan Soal Bab 28](./soal.md)

# 🔴 Bab 28: Binding Lintas Bahasa (`PyO3`/`napi-rs`), Cross-Compile, Docker Mini & Security Audit

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 27](../27-regex-parsing-kriptografi-dan-realtime/materi.md)** serta memperdalam pengenalan FFI & rilis di [Bab 19](../19-type-state-const-generics-serde-dan-cli/materi.md). Kamu akan menghubungkan Rust ke Python (`PyO3`) & Node.js (`napi-rs`), mem-build binary statis `musl` Docker ~15 MB, & mengaudit keamanan dependensi (`cargo audit`/`deny`) sebelum memasuki topik-topik internal Rust lanjutan di [Bab 29](../29-dst-async-trait-macro-dan-std-tersembunyi/materi.md).
>
> **Target Belajar Bab Ini:**
> - Memahami cara mengekspor fungsi Rust ke **Python (`PyO3`)** dan **Node.js (`napi-rs`)** serta fondasi ABI `#[repr(C)]` + `extern "C"`.
> - Melakukan **Cross-Compilation** ke Linux statis (`musl`) dan membuat **Docker Image** super kecil (~10–20 MB).
> - Menjaga keamanan rantai pasok dependensi (*supply-chain*) dengan **`cargo audit`** dan **`cargo deny`**.

---

## 1. Fondasi FFI (`extern "C"`) & Binding Modern (`PyO3` / `napi-rs`)

Rust bisa dikompilasi menjadi *dynamic library* (`.dll`, `.so`, `.dylib`) agar fungsi komputasi beratnya dipanggil dari Python, Node.js, Go, atau C/C++:

1. **Cara Manual (ABI C Murni):** tandai struct dengan `#[repr(C)]` dan fungsi dengan `#[unsafe(no_mangle)] pub extern "C"` (wajib `#[unsafe(no_mangle)]` di Rust Edition 2024 agar nama fungsi tidak diacak *name mangling* oleh compiler).
2. **Cara Modern untuk Python (`PyO3` + `maturin`):** otomatis membungkus konversi tipe Python <-> Rust dengan aman tanpa `unsafe` manual!
3. **Cara Modern untuk Node.js/TypeScript (`napi-rs`):** otomatis menghasilkan `.node` native addon **plus** file definisi TypeScript `.d.ts`!

Contoh fungsi Rust dengan ABI C yang valid & siap dipanggil bahasa luar (bisa diuji langsung di Rust biasa!):

```rust
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct TitikC {
    pub x: f64,
    pub y: f64,
}

#[unsafe(no_mangle)]
pub extern "C" fn jarak_kuadrat(a: TitikC, b: TitikC) -> f64 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    dx * dx + dy * dy
}

fn main() {
    let p1 = TitikC { x: 0.0, y: 0.0 };
    let p2 = TitikC { x: 3.0, y: 4.0 };
    println!("Jarak kuadrat: {}", jarak_kuadrat(p1, p2)); // 25.0
}
```

Contoh modul Python menggunakan **`PyO3`** (memerlukan `pyo3` di `Cargo.toml`, ditandai `rust,ignore`):
```rust,ignore
use pyo3::prelude::*;

#[pyfunction]
fn hitung_prima_sampai(batas: usize) -> usize {
    (2..=batas)
        .filter(|&n| (2..=((n as f64).sqrt() as usize)).all(|d| n % d != 0))
        .count()
}

#[pymodule]
fn modul_cepat(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(hitung_prima_sampai, m)?)?;
    Ok(())
}
```

---

## 2. Cross-Compilation & Docker Image Super Mini (~15 MB)

Karena Rust menghasilkan **1 file binary native** tanpa runtime VM (tidak butuh Python/Node/JVM di server produksi!), Docker image aplikasi Rust bisa dibuat sangat mungil menggunakan teknik **Multi-Stage Build** + target statis **`x86_64-unknown-linux-musl`**:

```dockerfile
# Tahap 1: Build binary statis di container Rust
FROM rust:1.85-alpine AS builder
RUN apk add --no-cache musl-dev
WORKDIR /app
COPY . .
RUN cargo build --release --target x86_64-unknown-linux-musl

# Tahap 2: Salin HANYA 1 file binary ke image `scratch` (kosong, 0 MB OS!)
FROM scratch
COPY --from=builder /app/target/x86_64-unknown-linux-musl/release/aplikasi_saya /aplikasi_saya
ENTRYPOINT ["/aplikasi_saya"]
```

**Tips memperkecil ukuran binary rilis di `Cargo.toml`:**
```toml
[profile.release]
opt-level = "z"     # Optimasi ukuran binary sekecil mungkin (atau 3 untuk kecepatan maksimal)
lto = true          # Link-Time Optimization lintas crate
codegen-units = 1   # Optimasi lebih padat
strip = true        # Buang simbol debug dari binary final
```

---

## 3. Keamanan Dependensi (`cargo audit` & `cargo deny`)

Sebelum men-deploy proyek dengan banyak crate pihak ketiga ke produksi, selalu periksa celah keamanan (CVE), lisensi, dan duplikasi crate:

| Perintah / Tool | Kegunaan |
| :--- | :--- |
| **`cargo audit`** | Memindai `Cargo.lock` terhadap database kerentanan resmi [RustSec Advisory DB](https://rustsec.org/) |
| **`cargo deny check`** | Memeriksa kerentanan **sekaligus** memvalidasi izin lisensi (`MIT`/`Apache-2.0` vs `GPL`), melarang crate tertentu, dan mengecek duplikasi versi crate |
| **`cargo outdated`** | Melihat crate mana di `Cargo.toml` yang sudah punya versi lebih baru |

---

<div align="center">

⬅️ [Bab 27: Regex, Parsing, Kriptografi & Real-Time](../27-regex-parsing-kriptografi-dan-realtime/materi.md) · [📝 Kerjakan Soal Bab 28](./soal.md) · [Bab 29: DST, Async Trait, Macro & Std Tersembunyi ➡️](../29-dst-async-trait-macro-dan-std-tersembunyi/materi.md)

</div>
