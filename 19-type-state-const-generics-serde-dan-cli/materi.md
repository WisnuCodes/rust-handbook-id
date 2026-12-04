[🏠 Daftar Isi](../README.md) · [⬅️ Bab 18](../18-concurrency-lanjutan-dan-async-praktis/materi.md) · [📝 Latihan Soal Bab 19](./soal.md)

# 🔴 Bab 19: Type-State (`PhantomData`), Const Generics, Ekosistem Nyata & FFI

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 18](../18-concurrency-lanjutan-dan-async-praktis/materi.md)** dan memperdalam **`PhantomData` Type-State** dari [Bab 15](../15-fitur-lanjutan-type-system-dan-unsafe/materi.md) serta ekosistem crate dari [Bab 11](../11-cargo-crates-macro-dan-ekosistem/materi.md). Kamu akan mempraktikkan Const Generics, `serde`, `clap`, pengenalan proc-macro/FFI, serta `clippy` sebelum masuk ke *custom iterator* & `std::mem` di [Bab 20](../20-custom-iterator-closure-dan-std-mem/materi.md).
>
> **Target Belajar Bab Ini:**
> - Mengubah bug logika *state* menjadi **error kompilasi** menggunakan **Type-State Pattern** (`PhantomData`).
> - Menulis struktur data berukuran tetap generik dengan **Const Generics (`<const N: usize>`)**.
> - Mengenal praktik nyata ekosistem industri: **`serde` / `serde_json`**, **`clap`**, **`axum`**, **Procedural Macros**, **FFI (`extern "C"`)**, dan **Optimasi / `cargo clippy`**.

---

## 1. Type-State Pattern dengan `std::marker::PhantomData`

Pernahkah kamu menulis kode seperti:
`req.kirim()` padahal lupa mengisi `req.url(...)`? Di bahasa lain, bug seperti itu baru ketahuan saat aplikasi berjalan (crash/exception).

Dengan **Type-State Pattern** di Rust, kita menyandikan status objek ke dalam **parameter tipe generik** (`Request<BelumSiap>` vs `Request<Siap>`).
- Karena `BelumSiap` dan `Siap` tidak perlu disimpan sebagai data di memori, kita memakai **`PhantomData<State>`** yang berukuran **0 byte**!
- Hasilnya: memanggil `.kirim()` sebelum `.url(...)` **langsung ditolak compiler** sebelum program dijalankan, dengan overhead RAM & CPU tepat **nol**!

```rust
use std::marker::PhantomData;

// Marker types (struct kosong tanpa field, 0 byte)
struct BelumAdaUrl;
struct SiapKirim;

struct HttpRequest<State> {
    url: String,
    _state: PhantomData<State>,
}

// Method yang HANYA tersedia saat masih BelumAdaUrl
impl HttpRequest<BelumAdaUrl> {
    fn baru() -> Self {
        Self {
            url: String::new(),
            _state: PhantomData,
        }
    }

    // Mengonsumsi `self` (BelumAdaUrl) dan mengembalikan tipe baru (SiapKirim)!
    fn dengan_url(self, url: &str) -> HttpRequest<SiapKirim> {
        HttpRequest {
            url: url.to_string(),
            _state: PhantomData,
        }
    }
}

// Method `.kirim()` HANYA ada di HttpRequest<SiapKirim>!
impl HttpRequest<SiapKirim> {
    fn kirim(self) {
        println!("Mengirim request ke {} ...", self.url);
    }
}

fn main() {
    let req = HttpRequest::baru();
    // req.kirim(); // ❌ ERROR compile: no method named `kirim` found for `HttpRequest<BelumAdaUrl>`

    let req_siap = req.dengan_url("https://api.contoh.id/data");
    req_siap.kirim(); // ✅ Aman! Dijamin URL sudah diisi
}
```

---

## 2. Const Generics (`<const N: usize>`)

Dulu di Rust, array `[i32; 3]` dan `[i32; 4]` sulit dibuat generik karena panjang array adalah bagian dari tipe. Dengan **Const Generics**, kita bisa menjadikan **nilai konstanta** (biasanya `usize`) sebagai parameter generik!

Contoh: membuat `struct Matriks<T, const BARIS: usize, const KOLOM: usize>` atau fungsi yang hanya mau menjumlahkan dua vektor dengan ukuran **sama persis** (dicek saat compile!).

```rust
#[derive(Debug)]
struct VektorTetap<const N: usize> {
    data: [f64; N],
}

impl<const N: usize> VektorTetap<N> {
    fn tambah(&self, lain: &VektorTetap<N>) -> VektorTetap<N> {
        let mut hasil = [0.0; N];
        for i in 0..N {
            hasil[i] = self.data[i] + lain.data[i];
        }
        VektorTetap { data: hasil }
    }
}

fn main() {
    let v1 = VektorTetap { data: [1.0, 2.0, 3.0] };
    let v2 = VektorTetap { data: [4.0, 5.0, 6.0] };
    let v3 = v1.tambah(&v2);
    println!("Hasil penjumlahan 3D: {:?}", v3);

    // Jika mencoba menambah VektorTetap<3> dengan VektorTetap<2>, compiler langsung menolak!
}
```

---

## 3. Praktik Nyata Ekosistem Crates (`serde`, `clap`, `axum`)

> [!NOTE]
> Contoh di bawah menggunakan crate eksternal (`serde`, `serde_json`, `clap`, `axum`) sehingga diberi penanda `ignore` — untuk menjalankannya, tambahkan dependensi tersebut via `cargo add serde serde_json clap axum`.

### A. Serialisasi & Deserialisasi JSON (`serde` + `serde_json`)
`serde` adalah standar emas parsing JSON/TOML/YAML di Rust. Atribut seperti `#[serde(rename = "...")]` atau `#[serde(default)]` mengontrol pemetaan field tanpa menulis parser manual:

```rust,ignore
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Pengguna {
    id: u64,
    #[serde(rename = "nama_lengkap")]
    nama: String,
    #[serde(default)] // Jika field `aktif` tidak ada di JSON, otomatis false
    aktif: bool,
}

fn main() -> Result<(), serde_json::Error> {
    let json = r#"{"id": 1, "nama_lengkap": "Citra"}"#;
    let user: Pengguna = serde_json::from_str(json)?;
    println!("Struct: {:?}", user);

    let balik_json = serde_json::to_string_pretty(&user)?;
    println!("JSON:\n{balik_json}");
    Ok(())
}
```

### B. Parser Argumen CLI Profesional (`clap`)
Daripada mem-parsing `env::args()` secara manual, `clap` otomatis menghasilkan `--help`, validasi tipe, dan subcommand langsung dari `struct`:

```rust,ignore
use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "cari", about = "Alat pencari kata sederhana")]
struct Cli {
    /// Kata yang dicari
    kata: String,
    /// Nama file target
    #[arg(short, long, default_value = "data.txt")]
    file: String,
}

fn main() {
    let args = Cli::parse();
    println!("Mencari '{}' di file '{}'", args.kata, args.file);
}
```

---

## 4. Sekilas Procedural Macros, FFI (`extern "C"`), & Tooling Optimasi

### A. Procedural Macros (`#[derive(...)]` Buatan Sendiri)
Berbeda dengan `macro_rules!` (Bab 11) yang mencocokkan pola token sederhana, **Procedural Macro** adalah fungsi Rust terpisah (`proc-macro = true` di `Cargo.toml`) yang membaca *Abstract Syntax Tree* (`syn`) dan menghasilkan kode Rust baru (`quote`), seperti cara kerja `#[derive(Serialize)]` atau `#[tokio::main]`.

### B. FFI (*Foreign Function Interface* — `extern "C"`)
Rust bisa memanggil fungsi pustaka bahasa C secara langsung, maupun mengekspor fungsi Rust (dengan `#[unsafe(no_mangle)] pub extern "C"`) agar bisa dipanggil dari **C, C++, Python (`ctypes`), Go, atau Node.js**. Karena bahasa luar tidak diperiksa Borrow Checker, pemanggilan fungsi `extern "C"` wajib dibungkus di dalam blok `unsafe`.

### C. Checklist Tooling & Optimasi Rust Produksi
1. **`cargo clippy --all-targets`**: jalankan rutin untuk menangkap kode yang tidak idiomatik, alokasi berlebih (`.clone()` tidak perlu), atau bug halus.
2. **`cargo fmt`**: menjaga format seluruh kode tim konsisten.
3. **`cargo build --release`**: selalu ukur performa dengan mode `--release` (mode debug sengaja tidak mengoptimasi dan lebih lambat 10–100x!).
4. **Hemat alokasi Heap:** terima `&str`/`&[T]` di parameter fungsi, gunakan `Vec::with_capacity` / `String::with_capacity` di dalam loop besar, dan pakai `Cow<'_, str>` saat modifikasi hanya terjadi sesekali.

---

<div align="center">

⬅️ [Bab 18: Concurrency Lanjutan & Async Praktis](../18-concurrency-lanjutan-dan-async-praktis/materi.md) · [📝 Kerjakan Soal Bab 19](./soal.md) · ➡️ [Bab 20: Custom Iterator, Closure & `std::mem`](../20-custom-iterator-closure-dan-std-mem/materi.md)

</div>
