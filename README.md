<div align="center">

# 🦀 Belajar Rust Lengkap — Dari Nol Hingga Mahir

**Kurikulum Pemrograman Rust Terstruktur, Detail, dan Praktis dalam Bahasa Indonesia**

[![Level](https://img.shields.io/badge/Level-Pemula%20hingga%20Mahir-orange?style=flat-square)](#peta-kurikulum-lengkap)
[![Bab](https://img.shields.io/badge/Materi-16%20Bab%20Lengkap-blue?style=flat-square)](#peta-kurikulum-lengkap)
[![Soal](https://img.shields.io/badge/Latihan-70%2B%20Soal%20%26%20Pembahasan-green?style=flat-square)](#peta-kurikulum-lengkap)
[![Bahasa](https://img.shields.io/badge/Bahasa-Indonesia-red?style=flat-square)](#cara-menggunakan-repositori-ini)

*Dilengkapi diagram visual, contoh kode siap jalan, pembahasan kesalahan umum pemula, referensi lengkap seluruh fungsi Iterator & Koleksi, serta soal bertingkat dengan kunci jawaban tersembunyi.*

</div>

---

## Cara Menggunakan Repositori Ini

> [!TIP]
> **Alur Belajar Paling Efektif:**
> 1. Buka **`materi.md`** di tiap bab — pahami konsep, lihat diagram alurnya, dan coba jalankan contoh kodenya.
> 2. Kerjakan **`soal.md`** — coba tulis kode sendiri dulu. Jika buntu, buka bagian **💡 Petunjuk**, dan baru buka **✅ Kunci Jawaban & Pembahasan** setelah selesai mencoba.
> 3. Cek kesalahan umum di tiap bab agar tidak terjebak error yang sama.

---

## Peta Alur Belajar Visual

```mermaid
flowchart LR
    A["🟢 Fondasi\nBab 01 & 08\nSintaks, Operator, Format"] --> B["🟢 Inti Rust\nBab 02 & 07\nOwnership, Struct, String"]
    B --> C["🟡 Olah Data\nBab 03 & 13\nIterator & Koleksi Lengkap"]
    C --> D["🟡 Abstraksi\nBab 04, 09 & 14\nError, Generics, Trait, Parsing"]
    D --> E["🟡 Proyek Nyata\nBab 10 & 11\nFile I/O, Testing, Cargo, Macro"]
    E --> F["🔴 Tingkat Lanjut\nBab 05 & 15\nLifetime, Smart Pointer, Async, Unsafe"]
    F --> G["🏆 Tantangan\nBab 06 & 12\nProyek Mini & Bank Soal"]
```

---

## Peta Kurikulum Lengkap

| Bab | Topik & Cakupan Materi | Tingkat | Materi | Latihan |
| :---: | :--- | :---: | :---: | :---: |
| **00** | **Cheatsheet Sintaks & Peta Cepat Iterator** | 📌 Referensi | [Buka Cheatsheet](./00-cheatsheet-sintaks-dan-fungsi-rust.md) | — |
| **01** | **Dasar & Sintaks:** Hello World, `let`/`mut`, tipe data, tuple, array, fungsi `fn`, `if`, `loop`/`while`/`for`, `&str` vs `String` | 🟢 Mudah | [Materi](./01-dasar-dan-sintaks/materi.md) | [Soal](./01-dasar-dan-sintaks/soal.md) |
| **02** | **Ownership, Borrowing, Struct & Enum:** Move vs Copy, `&` vs `&mut`, Slice, `struct`, `impl`, `enum`, `match`, `if let` | 🟢 Mudah–Menengah | [Materi](./02-ownership-borrowing-dan-struct/materi.md) | [Soal](./02-ownership-borrowing-dan-struct/soal.md) |
| **03** | **Koleksi, Closure & SEMUA Fungsi Iterator:** `Vec`, `HashMap`, `HashSet`, `Fn`/`FnMut`/`FnOnce`, seluruh *Generator, Adapter, & Consumer* `std::iter` | 🟡 Menengah | [Materi](./03-koleksi-closure-dan-iterator/materi.md) | [Soal](./03-koleksi-closure-dan-iterator/soal.md) |
| **04** | **Error Handling, Generics, Trait & Modul:** `Option`, `Result`, `?`, `panic!`, `<T>`, `Trait`, `#[derive]`, `mod`/`pub`/`use` | 🟡 Menengah–Susah | [Materi](./04-error-handling-generics-dan-trait/materi.md) | [Soal](./04-error-handling-generics-dan-trait/soal.md) |
| **05** | **Lifetimes, Smart Pointers, Concurrency & Async:** `'a`, `Box`, `Rc`, `Arc`, `RefCell`, `thread`, `mpsc::channel`, `Mutex`, `async`/`await` | 🔴 Susah | [Materi](./05-lanjutan-lifetime-smart-pointer-async/materi.md) | [Soal](./05-lanjutan-lifetime-smart-pointer-async/soal.md) |
| **06** | **Proyek Mini & Tantangan Akhir:** Query Engine Pegawai, Parser Log Server, & In-Memory Cache Generik | 🏆 Proyek | — | [Tantangan](./06-proyek-mini-dan-tantangan/tantangan-akhir.md) |
| **07** | **Manipulasi String & Parsing Teks:** UTF-8, `char`, `format!`, `trim`, `replace`, `split_once`, `lines`, `with_capacity` | 🟡 Menengah | [Materi](./07-string-slice-dan-manipulasi-teks/materi.md) | [Soal](./07-string-slice-dan-manipulasi-teks/soal.md) |
| **08** | **Kompilasi, Komentar, Literal, Operator & Format Specifier:** `rustc`, `///`, hex/biner/oktal, raw string, `const`/`static`, **Bitwise**, **Format Specifier** | 🟢 Mudah–Menengah | [Materi](./08-kompilasi-komentar-literal-operator-dan-format/materi.md) | [Soal](./08-kompilasi-komentar-literal-operator-dan-format/soal.md) |
| **09** | **Pattern Matching Lanjutan & Parsing:** `\|`, `..=`, guard `if`, `@` binding, slice pattern, `while let`, `let ... else`, labeled `loop`, `FromStr` | 🟡 Menengah–Susah | [Materi](./09-pattern-matching-lanjutan-dan-parsing/materi.md) | [Soal](./09-pattern-matching-lanjutan-dan-parsing/soal.md) |
| **10** | **File I/O, CLI & Unit Testing:** `std::fs`, `OpenOptions`, `BufReader`/`BufWriter`, `PathBuf`, `env::args`, `stdin`, `#[test]` | 🟡 Menengah–Susah | [Materi](./10-file-io-cli-dan-testing/materi.md) | [Soal](./10-file-io-cli-dan-testing/soal.md) |
| **11** | **Cargo, Macro & Ekosistem Crates:** `Cargo.toml`, perintah Cargo, workspace, `macro_rules!`, `dbg!`, `serde`, `itertools`, `tokio`, `axum` | 🟡 Menengah–Susah | [Materi](./11-cargo-crates-macro-dan-ekosistem/materi.md) | [Soal](./11-cargo-crates-macro-dan-ekosistem/soal.md) |
| **12** | **Bank Soal Komprehensif:** Latihan soal campuran lintas bab beserta pembahasan lengkap | 🎯 Semua Level | — | [🟢 Mudah](./12-bank-soal-komprehensif/level-1-mudah.md) · [🟡 Menengah](./12-bank-soal-komprehensif/level-2-menengah.md) · [🔴 Susah](./12-bank-soal-komprehensif/level-3-susah.md) |
| **13** | **Semua Method Koleksi & Struktur Data:** `Vec`, `VecDeque`, `HashMap`, `BTreeMap`, `HashSet`, `BTreeSet`, `BinaryHeap` | 🟡 Menengah–Susah | [Materi](./13-semua-method-koleksi-dan-struktur-data/materi.md) | [Soal](./13-semua-method-koleksi-dan-struktur-data/soal.md) |
| **14** | **Standard Library Traits & Operator Overloading:** `Default`, `TryFrom`/`TryInto`, `AsRef`, `Deref`, `Drop`, `std::ops` (`+`, `-`, `+=`, `[]`) | 🟡 Menengah–Susah | [Materi](./14-trait-standar-dan-operator-overloading/materi.md) | [Soal](./14-trait-standar-dan-operator-overloading/soal.md) |
| **15** | **Type System Lanjutan, `Cow`, `LazyLock` & `unsafe`:** Newtype, `Cow`, `LazyLock`, `!`, `PhantomData`, raw pointer & `unsafe` | 🔴 Susah | [Materi](./15-fitur-lanjutan-type-system-dan-unsafe/materi.md) | [Soal](./15-fitur-lanjutan-type-system-dan-unsafe/soal.md) |

---

## Indeks Cepat Topik (Cari Materi Secara Langsung)

<details>
<summary>🔎 Klik untuk membuka daftar lengkap topik A–Z beserta tautan langsung</summary>

| Topik | Lokasi Materi |
| :--- | :--- |
| Hello World & `println!` | [Bab 01](./01-dasar-dan-sintaks/materi.md#1-program-pertama--macro-println) |
| Proses Kompilasi (`rustc` & `cargo`) | [Bab 08](./08-kompilasi-komentar-literal-operator-dan-format/materi.md#1-proses-kompilasi-di-rust-rustc--cargo) |
| Komentar Kode (`//`, `/* */`, `///`, `//!`) | [Bab 08](./08-kompilasi-komentar-literal-operator-dan-format/materi.md#2-komentar-kode) |
| Literal Angka (`0xff`, `0b`, `0o`, `b'A'`) & String (`r#"..."#`) | [Bab 08](./08-kompilasi-komentar-literal-operator-dan-format/materi.md#3-literal-angka-karakter--string) |
| Variabel (`let`, `let mut`, shadowing) & Semua Tipe Data | [Bab 01 — Variabel](./01-dasar-dan-sintaks/materi.md#2-variabel-let-mut-const-dan-shadowing) & [Semua Tipe Data](./01-dasar-dan-sintaks/materi.md#3-semua-tipe-data-di-rust-penjelasan-lengkap--detail) |
| Konstanta (`const` & `static`) | [Bab 08](./08-kompilasi-komentar-literal-operator-dan-format/materi.md#4-konstanta-const-vs-static) |
| Operator Aritmatika, Relasional, Logika & Bitwise | [Bab 08](./08-kompilasi-komentar-literal-operator-dan-format/materi.md#5-semua-operator-di-rust) |
| Format Specifier (`{}`, `{:?}`, `{:b}`, `{:x}`, `{:.2}`, `{:>10}`) | [Bab 08](./08-kompilasi-komentar-literal-operator-dan-format/materi.md#6-format-specifier-lengkap-println--format) |
| Kontrol Alur (`if`, `loop`, `while`, `for`) & Labeled Loop | [Bab 01](./01-dasar-dan-sintaks/materi.md#5-kontrol-alur-ifelse-loop-while-for) & [Bab 09](./09-pattern-matching-lanjutan-dan-parsing/materi.md#3-labeled-loop-outer-loop) |
| Array, Tuple, Slice, & Fungsi (`fn`) | [Bab 01 — Tipe Compound](./01-dasar-dan-sintaks/materi.md#b-tipe-compound-gabungan-beberapa-nilai) & [Fungsi](./01-dasar-dan-sintaks/materi.md#4-fungsi-fn--konsep-expression-vs-statement) |
| Ownership, Borrowing (`&` / `&mut`), & Slice | [Bab 02](./02-ownership-borrowing-dan-struct/materi.md) |
| `struct`, `impl`, `enum`, & `match` | [Bab 02](./02-ownership-borrowing-dan-struct/materi.md#3-struct-dan-method-impl) & [Bab 09](./09-pattern-matching-lanjutan-dan-parsing/materi.md) |
| Manipulasi String (`&str`, `String`, UTF-8, `split_once`) | [Bab 07](./07-string-slice-dan-manipulasi-teks/materi.md) |
| Semua Fungsi Iterator (`std::iter`, Adapters, Consumers) | [Bab 03](./03-koleksi-closure-dan-iterator/materi.md) & [Cheatsheet](./00-cheatsheet-sintaks-dan-fungsi-rust.md) |
| Semua Struktur Data (`Vec`, `VecDeque`, `HashMap`, `BTreeMap`, `HashSet`, `BinaryHeap`) | [Bab 13](./13-semua-method-koleksi-dan-struktur-data/materi.md) |
| Error Handling (`Option`, `Result`, `?`, `panic!`) | [Bab 04](./04-error-handling-generics-dan-trait/materi.md#1-error-handling-tanpa-try--catch) |
| Parsing (`.parse()` & `FromStr`) | [Bab 09](./09-pattern-matching-lanjutan-dan-parsing/materi.md#4-parsing-di-rust-parse--trait-fromstr) |
| Generics (`<T>`), Trait, & Modul (`mod`, `pub`, `use`) | [Bab 04](./04-error-handling-generics-dan-trait/materi.md#2-generics-t) |
| Standard Library Traits (`Default`, `TryFrom`, `Deref`, `Drop`) & Operator Overloading | [Bab 14](./14-trait-standar-dan-operator-overloading/materi.md) |
| File I/O (`std::fs`, `OpenOptions`, `BufReader`) & Unit Testing (`#[test]`) | [Bab 10](./10-file-io-cli-dan-testing/materi.md) |
| Cargo (`Cargo.toml`, workspace) & Macro (`macro_rules!`, `dbg!`) | [Bab 11](./11-cargo-crates-macro-dan-ekosistem/materi.md) |
| Lifetimes (`'a`), Smart Pointers, Thread, Channel & Async | [Bab 05](./05-lanjutan-lifetime-smart-pointer-async/materi.md) |
| Newtype, `Cow`, `LazyLock`, `PhantomData`, & `unsafe` Rust | [Bab 15](./15-fitur-lanjutan-type-system-dan-unsafe/materi.md) |

</details>

---

## Panduan Setup & Menjalankan Kode Latihan

### Opsi 1: Langsung di Browser (Tanpa Install Apa Pun)
Buka **[Rust Playground](https://play.rust-lang.org/)**, tempel contoh kode dari `materi.md` atau `soal.md`, lalu tekan **Run** (`Ctrl + Enter`).

### Opsi 2: Menjalankan di Komputer Lokal (Direkomendasikan)

1. **Install Rust** melalui **[rustup.rs](https://rustup.rs/)**. Setelah selesai, tutup dan buka ulang terminal/editor, lalu cek versi:
   ```bash
   rustc --version
   cargo --version
   ```
2. **Buat 1 proyek Cargo untuk latihan:**
   ```bash
   cargo new latihan
   cd latihan
   cargo run
   ```
   > [!IMPORTANT]
   > Secara default, `cargo run` menjalankan fungsi `fn main()` yang berada di dalam file `src/main.rs`.
3. **Cara paling praktis mengerjakan banyak soal (`src/bin/`):**
   Buat folder `src/bin/` di dalam proyek `latihan`, lalu simpan tiap soal sebagai file sendiri yang punya `fn main()`:
   ```text
   latihan/
   ├── Cargo.toml
   └── src/
       ├── main.rs
       └── bin/
           ├── soal_1.rs   # Berisi fn main() sendiri
           └── soal_2.rs   # Berisi fn main() sendiri
   ```
   Jalankan file yang diinginkan kapan saja:
   ```bash
   cargo run --bin soal_1
   cargo run --bin soal_2
   ```

<details>
<summary>🛠️ Troubleshooting Umum & Daftar Perintah Cargo</summary>

#### Perintah Cargo Penting
| Perintah | Kegunaan |
| :--- | :--- |
| `cargo run` | Compile dan langsung menjalankan program |
| `cargo check` | Mengecek error sintaks & tipe super cepat tanpa menghasilkan binary |
| `cargo build` / `cargo build --release` | Compile mode debug / mode produksi teroptimasi |
| `cargo test` | Menjalankan seluruh unit test (`#[test]`) |
| `cargo fmt` | Merapikan format penulisan kode otomatis |
| `cargo clippy` | Linter pintar yang memberi saran kode lebih idiomatik & bersih |

#### Menjalankan 1 File Lepas dengan `rustc`
`rustc coba.rs` **hanya meng-compile** file menjadi executable (`coba.exe` di Windows atau `./coba` di Linux/macOS). Jalankan file hasilnya dengan `.\coba.exe` (PowerShell) atau `./coba` (Linux/macOS).

#### Masalah Umum Pemula
1. **`rustc` / `cargo` tidak dikenali setelah install:** Tutup penuh aplikasi editor/IDE lalu buka ulang. Di Windows PowerShell, kamu juga bisa me-refresh `PATH` sesi aktif dengan:
   ```powershell
   $env:Path = [System.Environment]::GetEnvironmentVariable("Path","Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path","User")
   ```
2. **`rust-analyzer failed to fetch workspace`:** `rust-analyzer` memerlukan `Cargo.toml`. Jika proyek latihan berada di subfolder (misal `latihan/Cargo.toml`), buat `.vscode/settings.json`:
   ```json
   {
     "rust-analyzer.linkedProjects": ["./latihan/Cargo.toml"]
   }
   ```
3. **Menjaga repo bersih sebelum push ke GitHub:** Buat `.gitignore` berisi:
   ```gitignore
   target/
   *.exe
   *.pdb
   ```

</details>

---

## 5 Prinsip Emas Saat Mulai Belajar Rust

> [!NOTE]
> 1. **Immutable secara default:** `let x = 10;` tidak dapat diubah; gunakan `let mut x = 10;` hanya saat benar-benar perlu diubah.
> 2. **Tidak ada `null`:** Nilai opsional direpresentasikan dengan `Option<T>` (`Some(val)` atau `None`) sehingga kasus kosong ditangani aman saat kompilasi.
> 3. **Ekspresi vs Pernyataan:** Baris terakhir di dalam blok `{ ... }` **tanpa `;`** otomatis menjadi nilai kembalian (`return`).
> 4. **Compiler adalah pembimbingmu:** Pesan error `rustc` dirancang sangat jelas lengkap dengan baris kesalahan dan saran perbaikannya.
> 5. **Iterator bersifat *lazy*:** Rangkaian `.iter().filter(...).map(...)` baru dieksekusi saat bertemu consumer (`.collect()`, `.find()`, `.sum()`, `.fold()`, atau `for`).

---

<div align="center">

Selamat belajar! Jika repositori ini membantu perjalanan belajarmu, silakan berikan **Star ⭐** atau **Fork** untuk mendukung materi pemrograman Rust berbahasa Indonesia.

</div>
