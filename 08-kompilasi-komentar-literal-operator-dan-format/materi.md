[🏠 Daftar Isi](../README.md) · [⬅️ Bab 07](../07-string-slice-dan-manipulasi-teks/materi.md) · [📝 Latihan Soal Bab 08](./soal.md)

# 🟢 Bab 08: Proses Kompilasi, Komentar, Literal, Konstanta, Operator, & Format Specifier

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 07 (Manipulasi String)](../07-string-slice-dan-manipulasi-teks/materi.md)** sekaligus melengkapi fondasi dari [Bab 01](../01-dasar-dan-sintaks/materi.md). Setelah mendalami teks, kita melengkapi pengetahuan tentang cara kerja kompilasi `rustc`, doc comments (`///`), seluruh bentuk literal angka/string, operator **bitwise**, serta tabel lengkap **format specifier** sebelum masuk ke parsing lanjutan di [Bab 09](../09-pattern-matching-lanjutan-dan-parsing/materi.md).
>
> **Target Belajar Bab Ini:**
> - Memahami cara kerja kompilasi Rust dari kode `.rs` hingga binary native.
> - Menguasai 4 jenis komentar kode (termasuk doc comments `///` & `//!`).
> - Mengenal semua bentuk literal angka (`0xff`, `0b`, `0o`, `b'A'`) dan literal string (`r#"..."#`).
> - Memahami perbedaan `const` vs `static`, seluruh operator (termasuk **Bitwise**), serta **Format Specifier**.

---

## 1. Proses Kompilasi di Rust (`rustc` & `cargo`)

Rust adalah bahasa **compiled (AOT — Ahead-of-Time)**. File `.rs` diterjemahkan langsung menjadi *machine code* (`.exe` di Windows atau binary di Linux/macOS) tanpa membutuhkan runtime eksternal.

```mermaid
flowchart LR
    SRC["Kode .rs"] --> LEX["Lexing & Parsing\n(AST)"]
    LEX --> MAC["Macro Expansion\n(println!, vec!, derive)"]
    MAC --> CHK["Type Check & Borrow Checker\n(Cek Ownership/Lifetime)"]
    CHK --> LLVM["LLVM Codegen & Linking"]
    LLVM --> BIN["Binary Native\n(.exe / executable)"]
```

| Perintah | Fungsi |
| :--- | :--- |
| `rustc main.rs` | Compile 1 file manual menjadi executable (`main.exe`) |
| `cargo check` | Cek error sintaks & Borrow Checker super cepat **tanpa** menghasilkan executable |
| `cargo build` | Compile mode Debug (cepat dicompile, ada informasi debug) |
| `cargo build --release` | Compile mode Release (optimasi penuh untuk produksi) |
| `cargo run` | Compile sekaligus langsung menjalankan program |

---

## 2. Komentar Kode

Selain komentar biasa (`//` dan `/* */`), Rust memiliki **Doc Comments** (`///` dan `//!`) yang sangat istimewa karena bisa langsung diubah menjadi dokumentasi web HTML **dan contoh kode di dalamnya ikut diuji saat menjalankan `cargo test`!**

- **`//`** → komentar 1 baris.
- **`/* ... */`** → komentar banyak baris (bisa ditaruh di tengah ekspresi).
- **`///`** → dokumentasi untuk **item tepat di bawahnya** (fungsi, struct, method, enum).
- **`//!`** → dokumentasi untuk **file/modul pembungkusnya** (ditulis di paling atas `main.rs` atau `lib.rs`).

```rust
//! Komentar dokumentasi tingkat modul/crate (`//!`).
//! Diletakkan di paling atas file `lib.rs` atau `main.rs`.

// Komentar satu baris (Single-line comment)

/*
   Komentar banyak baris (Multi-line comment).
   Bisa juga disisipkan di tengah ekspresi: 5 + /* catatan */ 3
*/

/// Komentar dokumentasi untuk fungsi/struct di bawahnya (`///`).
/// Mendukung Markdown dan contoh kode yang otomatis diuji saat `cargo test`!
///
/// # Contoh
/// ```
/// assert_eq!(tambah(2, 3), 5);
/// ```
fn tambah(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    println!("5 + 3 = {}", tambah(5, 3));
}
```
> [!TIP]
> Menjalankan `cargo doc --open` akan mengubah seluruh komentar `///` dan `//!` menjadi halaman web dokumentasi HTML lengkap yang bisa langsung dibuka di browser.

---

## 3. Literal: Angka, Karakter, & String

### A. Literal Angka (*Numeric Literals*)
Rust mendukung penulisan angka dalam berbagai basis bilangan (desimal, heksadesimal, oktal, biner) dan pemisah garis bawah `_` agar angka panjang mudah dibaca mata (garis bawah diabaikan sepenuhnya oleh compiler). Kamu juga bisa menempelkan tipe langsung di akhir angka (*type suffix*, misalnya `25u8` atau `3.14_f32`).
```rust
fn main() {
    let desimal = 98_222;          // Basis 10 (pemisah `_` diabaikan compiler)
    let hex = 0xff;                // Heksadesimal (basis 16) = 255
    let oktal = 0o77;              // Oktal (basis 8) = 63
    let biner = 0b1111_0000;       // Biner (basis 2) = 240
    let byte = b'A';               // Byte literal (khusus u8 ASCII) = 65

    // Type suffix (menentukan tipe angka langsung di literal):
    let umur = 25u8;
    let populasi = 8_000_000_000i64;
    let pi = 3.14_f32;
    let eksponen = 1.5e6;          // Notasi ilmiah = 1_500_000.0 (f64)

    println!("{desimal} {hex} {oktal} {biner} {byte} {umur} {populasi} {pi} {eksponen}");
}
```

### B. Literal String (*String & Byte String Literals*)
- Gunakan **Raw String (`r"..."`)** jika teks banyak memakai backslash `\`, seperti path folder Windows atau pola Regex, agar `\` tidak dianggap karakter khusus.
- Jika di dalam raw string ada tanda kutip ganda `"`, bungkus dengan **`r#"..."#`** (tambahkan `#` di luar tanda kutip).
```rust
fn main() {
    // 1. String biasa dengan escape sequence (\n, \t, \", \\)
    let biasa = "Baris 1\nBaris 2\t\"Kutip\"";

    // 2. Raw string: tanda \ tidak dianggap escape (sangat berguna untuk path Windows / Regex)
    let path_win = r"C:\Users\Admin\Documents\belajar.txt";

    // 3. Raw string dengan pagar #...# (boleh memuat tanda kutip " di dalamnya!)
    let json_mentah = r#"{"nama": "Budi", "role": "admin"}"#;

    // 4. Byte string (bertipe &[u8; N], hanya ASCII)
    let header_http = b"GET / HTTP/1.1";

    println!("{biasa}\n{path_win}\n{json_mentah}\n{:?}", header_http);
}
```

---

## 4. Konstanta: `const` vs `static`

Keduanya menyimpan nilai tetap dengan tipe wajib ditulis eksplisit, tetapi cara kerjanya di memori berbeda:
- **`const`** seperti *macro teks/nilai*: nilainya disalin (*inlined*) langsung ke setiap baris yang memakainya dan tidak punya satu alamat memori tetap. Pakailah `const` untuk hampir semua konstanta biasa.
- **`static`** berada di **satu alamat memori tetap** sepanjang program berjalan. Berguna untuk data global besar, singleton (`LazyLock`), atau interoperabilitas FFI. Mengubah `static mut` sangat berbahaya di multi-thread sehingga wajib di dalam blok `unsafe`.

| Aspek | `const` | `static` |
| :--- | :--- | :--- |
| **Memori** | Di-inline ke setiap tempat pemakaian | Memiliki 1 alamat memori tetap sepanjang program |
| **Tipe Data** | **Wajib** ditulis | **Wajib** ditulis |
| **Mutabilitas** | Tidak pernah bisa diubah | Bisa `static mut`, tapi membacanya wajib di dalam `unsafe` |

```rust
const DETIK_PER_JAM: u32 = 3_600;
static NAMA_APLIKASI: &str = "BelajarRust v1.0";

fn main() {
    println!("{NAMA_APLIKASI} — 1 jam = {DETIK_PER_JAM} detik");
}
```

---

## 5. Semua Operator di Rust

### A. Aritmatika, Relasional, & Logika
- **Aritmatika:** `+`, `-`, `*`, `/`, `%` (modulo). Pembagian dua integer menghasilkan integer (`7 / 2 == 3`). Tidak ada `++`/`--` (pakai `x += 1`).
- **Pencegahan Overflow:** `a.checked_add(b)` (`Option`), `a.saturating_add(b)` (mentok di batas max/min), `a.wrapping_add(b)` (memutar balik).
- **Relasional:** `==`, `!=`, `<`, `>`, `<=`, `>=`.
- **Logika:** `&&` (AND), `||` (OR), `!` (NOT) — bersifat *short-circuit*.

### B. Operator Bitwise (Manipulasi Bit)
Operator bitwise bekerja langsung pada **bit biner (`0` dan `1`)** dari bilangan integer, bukan pada nilai boolean. Sangat sering dipakai untuk *permission flags* (izin baca/tulis/eksekusi), protokol jaringan, pemrograman embedded, dan manipulasi warna/grafis.

Cara membacanya pada contoh di bawah:
- `|` (**OR**): menyalakan bit (menggabungkan izin: `READ | WRITE`).
- `&` (**AND**): mengecek apakah suatu bit sedang menyala (`(izin & WRITE) != 0`).
- `!` (**NOT**): membalik semua bit (`!WRITE`), lalu digabung `&= !WRITE` untuk mematikan bit tertentu saja.

| Operator | Nama | Contoh (`a = 0b1010`, `b = 0b1100`) | Hasil |
| :---: | :--- | :--- | :--- |
| `&` | Bitwise AND | `a & b` | `0b1000` (`8`) |
| `\|` | Bitwise OR | `a \| b` | `0b1110` (`14`) |
| `^` | Bitwise XOR | `a ^ b` | `0b0110` (`6`) |
| `!` | Bitwise NOT | `!0b0000_1111u8` | `0b1111_0000` (`240`) |
| `<<` | Shift Left | `0b0001 << 3` | `0b1000` (`8`) |
| `>>` | Shift Right | `0b1000 >> 2` | `0b0010` (`2`) |

```rust
// Contoh nyata Bitmask Permission (Read=4, Write=2, Exec=1)
const READ: u8 = 0b100;
const WRITE: u8 = 0b010;
const EXEC: u8 = 0b001;

fn main() {
    let mut izin = READ | WRITE;            // Gabung izin: 0b110
    let boleh_tulis = (izin & WRITE) != 0;  // Cek bit: true
    let boleh_exec = (izin & EXEC) != 0;    // Cek bit: false
    izin &= !WRITE;                         // Cabut bit WRITE -> tinggal 0b100
    println!("Tulis: {boleh_tulis}, Exec: {boleh_exec}, Izin akhir: {izin:03b}");
}
```

---

## 6. Format Specifier Lengkap (`println!` / `format!`)

Di dalam kurung kurawal `{...}`, kamu bisa menambahkan titik dua `:` diikuti aturan format untuk mengatur tampilan angka (biner, hex, jumlah desimal) maupun perataan teks (*padding/alignment*).

| Specifier | Kegunaan | Contoh Input -> Output |
| :--- | :--- | :--- |
| `{}` | `Display` (tampilan standar) | `"Halo"` -> `Halo` |
| `{:?}` / `{:#?}` | `Debug` 1 baris / *Pretty Debug* multi-baris | `vec![1, 2]` -> `[1, 2]` |
| `{:b}` / `{:#b}` | Biner / Biner dengan `0b` | `10` -> `1010` / `0b1010` |
| `{:o}` | Oktal (basis 8) | `63` -> `77` |
| `{:x}` / `{:X}` / `{:#X}` | Heksadesimal kecil / besar / awalan `0x` | `255` -> `ff` / `FF` / `0xFF` |
| `{:.2}` | Presisi 2 angka di belakang koma | `3.14159` -> `3.14` |
| `{:05}` | Lebar minimal 5 karakter, isi kekosongan dengan `0` | `42` -> `00042` |
| `{:<10}` / `{:>10}` / `{:^10}` | Rata kiri / rata kanan / rata tengah lebar 10 | `"Hi"` -> `"Hi        "` / `"        Hi"` / `"    Hi    "` |
| `{:*^10}` | Rata tengah, isi kekosongan dengan `*` | `"Hi"` -> `"****Hi****"` |
| `{:+}` | Selalu tampilkan tanda `+` atau `-` | `42` -> `+42` |
| `{:p}` / `{:e}` | Alamat pointer / Notasi ilmiah | `1500.0` -> `1.5e3` |

---

<div align="center">

⬅️ [Bab 07: Manipulasi String](../07-string-slice-dan-manipulasi-teks/materi.md) · [📝 Kerjakan Soal Bab 08](./soal.md) · ➡️ [Bab 09: Pattern Matching & Parsing](../09-pattern-matching-lanjutan-dan-parsing/materi.md)

</div>
