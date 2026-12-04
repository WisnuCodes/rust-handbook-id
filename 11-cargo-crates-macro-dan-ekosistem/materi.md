[🏠 Daftar Isi](../README.md) · [⬅️ Bab 10](../10-file-io-cli-dan-testing/materi.md) · [📝 Latihan Soal Bab 11](./soal.md)

# 🟡 Bab 11: Cargo, Macro (`macro_rules!`), dan Ekosistem Crates

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 10 (File I/O, CLI & Unit Testing)](../10-file-io-cli-dan-testing/materi.md)**. Setelah belajar membuat program CLI dan test lokal, sekarang kita membedah cara **Cargo** mengelola proyek, workspace, dependensi crate eksternal, serta dasar metaprogramming **`macro_rules!`**—sebelum menguji kemampuanmu di [Bab 12 (Bank Soal Komprehensif)](../12-bank-soal-komprehensif/level-1-mudah.md).
>
> **Target Belajar Bab Ini:**
> - Menguasai pengelolaan proyek Rust dengan **Cargo**, `Cargo.toml`, dan Workspace.
> - Memahami cara kerja **Macro** (`!`) dan membedakannya dengan fungsi biasa.
> - Mampu membuat macro deklaratif sendiri memakai `macro_rules!`.
> - Mengenal library (*crates*) paling penting di ekosistem Rust.

---

## 1. Cargo (Package Manager & Build System Resmi Rust)

### A. Struktur Proyek Cargo Standar
```text
proyek_saya/
├── Cargo.toml       # File manifest proyek (metadata & daftar dependencies)
├── Cargo.lock       # Pengunci versi pasti dependency (reproducible build)
├── src/
│   ├── main.rs      # Entry point aplikasi binary
│   ├── lib.rs       # (Opsional) Entry point library
│   └── bin/         # (Opsional) Berisi banyak file binary tambahan
└── tests/           # (Opsional) Integration tests
```

### B. Contoh Isi `Cargo.toml`
`Cargo.toml` adalah pusat kendali proyek Rust: menentukan nama, versi, edisi Rust (`2021` atau `2024`), serta daftar library luar (*crates*) yang dibutuhkan.
- **`[dependencies]`**: library yang dipakai aplikasi utama.
- **`[dev-dependencies]`**: library yang **hanya** ikut dikompilasi saat `cargo test` (tidak masuk ke binary rilis).
- **`features = ["derive"]`**: mengaktifkan fitur opsional dari sebuah crate agar tidak mengompilasi kode yang tidak dipakai.
```toml
[package]
name = "aplikasi_toko"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
itertools = "0.13"

[dev-dependencies]
# Hanya dipakai saat `cargo test`, tidak ikut masuk build produksi!
pretty_assertions = "1.4"
```

### C. Perintah Cargo yang Wajib Dikuasai
| Perintah | Kegunaan |
| :--- | :--- |
| `cargo new nama_app` | Membuat folder proyek baru beserta inisialisasi Git |
| `cargo add serde` | Menambahkan library dari [crates.io](https://crates.io/) ke `Cargo.toml` |
| `cargo check` | Mengecek error sintaks & tipe super cepat tanpa menghasilkan file binary |
| `cargo build` / `--release` | Compile mode debug / mode produksi teroptimasi penuh |
| `cargo run` / `--bin nama` | Compile dan langsung menjalankan program |
| `cargo test` | Menjalankan seluruh unit test, integration test, & doc test |
| `cargo fmt` | Merapikan format penulisan kode otomatis |
| `cargo clippy` | Linter pintar yang memberi saran kode lebih idiomatik & optimal |
| `cargo doc --open` | Membangun & membuka dokumentasi HTML lokal |

### D. Cargo Workspace (Monorepo)
Untuk proyek besar multi-package, buat `Cargo.toml` di root:
```toml
[workspace]
members = ["crates/shared", "crates/api", "crates/cli"]
resolver = "2"
```

---

## 2. Macro di Rust (`!`)

Fungsi biasa di Rust memiliki jumlah parameter tetap, tipe parameter yang ketat, dan dievaluasi saat *runtime*. **Macro** bekerja jauh lebih awal, yaitu pada **waktu kompilasi** (*metaprogramming*): macro menerima potongan sintaks kode (*token*) lalu mengekspansinya menjadi kode Rust valid sebelum diperiksa oleh *Type Checker* dan *Borrow Checker*!

Inilah alasan `println!("a={} b={}", 1, "x")` bisa menerima jumlah dan tipe argumen yang berubah-ubah, sementara fungsi biasa tidak bisa.

### A. Macro Bawaan yang Paling Berguna
- **`vec![...]`**: membuat `Vec` dengan jumlah elemen bebas.
- **`dbg!(ekspresi)`**: mencetak nama file, nomor baris, teks ekspresi, dan nilainya ke `stderr` **lalu mengembalikan nilainya** — artinya bisa disisipkan di tengah ekspresi tanpa mengubah alur program!
- **`matches!(nilai, pola)`**: mengecek apakah nilai cocok dengan pola dan mengembalikan `bool`.
- **`todo!()`**: penanda sementara saat ngoding (lolos compile dengan tipe apa pun, akan *panic* jika benar-benar dieksekusi).
- **`include_str!("file.txt")`**: membaca isi file teks **saat kompilasi** dan menanamnya langsung ke dalam binary `.exe`!
```rust
fn main() {
    let v = vec![1, 2, 3];                // Membuat Vec dengan jumlah elemen bebas
    let x = dbg!(2 + 3 * 4);              // Debug print lengkap dengan file, baris, & ekspresi!
    let besar = matches!(Some(10), Some(n) if n > 5); // Cek pola -> bool

    // todo!("Belum selesai");            // Placeholder sementara (panic jika terpanggil)
    // let sql = include_str!("a.sql");   // Menyisipkan isi file teks ke binary saat compile!
    println!("{:?} {x} {besar}", v);
}
```

### B. Membuat Macro Sendiri dengan `macro_rules!`
`macro_rules!` bekerja mirip `match`, tetapi yang dicocokkan adalah **pola sintaks kode** bukan nilai data.

Perhatikan contoh `hashmap!` di bawah:
- Pola `$( $kunci:expr => $nilai:expr ),* $(,)?` artinya: tangkap pasangan `kunci => nilai` sebanyak 0 kali atau lebih yang dipisah koma `,`, dan izinkan koma penutup opsional `$(,)?` di akhir!
- Kurung kurawal ganda `{{ ... }}` diperlukan karena bagian luar adalah tubuh lengan macro, sedangkan bagian dalam `{ ... }` membuat satu blok ekspresi yang mengembalikan nilai `map`.

**Fragment Specifiers (Jenis Potongan Kode):**
- `$x:expr` -> ekspresi (`1 + 2`, `"halo"`)
- `$i:ident` -> nama variabel / fungsi / struct
- `$t:ty` -> tipe data (`i32`, `String`)
- `$l:literal` -> literal (`42`, `"abc"`)
- `$b:block` -> blok `{ ... }`
- `$tt:tt` -> *token tree*

**Repetition (pengulangan):** `$( ... )*` (0+ kali), `$( ... )+` (1+ kali), `$( ... ),*` (dipisah koma, opsional koma akhir `$(,)?`).

```rust
macro_rules! sapa {
    ($nama:expr) => {
        println!("Halo, {}! Selamat belajar macro.", $nama);
    };
}

macro_rules! hashmap {
    ( $( $kunci:expr => $nilai:expr ),* $(,)? ) => {{
        let mut map = std::collections::HashMap::new();
        $(
            map.insert($kunci, $nilai);
        )*
        map
    }};
}

fn main() {
    sapa!("Budi");
    let skor = hashmap! { "Andi" => 90, "Citra" => 95 };
    println!("{:?}", skor);
}
```

### C. Procedural Macros (`#[derive(...)]` & `#[attribute]`)
Macro prosedural memproses token kode lebih jauh lewat atribut, misalnya `#[derive(Debug, Clone, Serialize)]`, `#[tokio::main]`, dan `#[test]`.

---

## 3. Ekosistem Crates Populer di Rust

| Kebutuhan Proyek | Crate Populer | Contoh Ringkas |
| :--- | :--- | :--- |
| Parsing & serialisasi JSON | **`serde`** + **`serde_json`** | `serde_json::from_str::<User>(json)` |
| Utilitas iterator lanjutan | **`itertools`** | `.unique()`, `.group_by()`, `.sorted_by()`, `.join(", ")` |
| HTTP Client & Async Runtime | **`reqwest`** + **`tokio`** | `reqwest::get(url).await?.json::<Data>().await?` |
| Web Server / REST API | **`axum`** / **`actix-web`** | Router async berkinerja tinggi & *type-safe* |
| Parser argumen CLI | **`clap`** | Parsing flags & subcommand otomatis dari `struct` |
| Pembaca file `.env` | **`dotenvy`** | Memuat variabel konfigurasi `.env` |

---

<div align="center">

⬅️ [Bab 10: File I/O & Testing](../10-file-io-cli-dan-testing/materi.md) · [📝 Kerjakan Soal Bab 11](./soal.md) · ➡️ [Bab 12: Bank Soal Komprehensif](../12-bank-soal-komprehensif/level-1-mudah.md)

</div>
