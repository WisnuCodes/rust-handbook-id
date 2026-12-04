[🏠 Daftar Isi](../README.md) · [⬅️ Bab 15](../15-fitur-lanjutan-type-system-dan-unsafe/materi.md) · [📝 Latihan Soal Bab 16](./soal.md)

# 🟡 Bab 16: Trait Lanjutan (`Display`, `Deref`, `dyn Trait`) & Arsitektur Proyek Multi-File

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **membuka fase skala produksi dengan melanjutkan konsep Trait dari [Bab 04](../04-error-handling-generics-dan-trait/materi.md), [Bab 14](../14-trait-standar-dan-operator-overloading/materi.md), dan [Bab 15](../15-fitur-lanjutan-type-system-dan-unsafe/materi.md)**. Kamu akan menguasai `Display`, `Deref`, `dyn Trait` (*Object Safety*), Associated Types, Blanket Impl, serta struktur proyek `lib.rs` + integration/doc tests sebelum mengelola error industri di [Bab 17](../17-error-handling-industri-waktu-dan-os/materi.md).
>
> **Target Belajar Bab Ini:**
> - Mengimplementasikan `std::fmt::Display` agar tipe buatan sendiri bisa dicetak rapi dengan `{}` dan otomatis punya `.to_string()`.
> - Memahami cara kerja `Deref` / `DerefMut` serta *Deref Coercion* di balik `&String` -> `&str`.
> - Membedakan *Static Dispatch* (`impl Trait`) vs *Dynamic Dispatch* (`dyn Trait`), **Associated Types**, **Supertraits**, dan **Blanket Implementation**.
> - Mengorganisir proyek Rust multi-file (`lib.rs`, `main.rs`, `pub(crate)`, `pub use`) beserta *Integration Tests* & *Doc Tests*.

---

## 1. Trait `Display` (`std::fmt::Display`)

`#[derive(Debug)]` sangat berguna untuk debugging (`{:?}`), tetapi output-nya kaku seperti `Produk { nama: "Buku", harga: 50000 }`. Untuk tampilan yang ramah bagi pengguna akhir (`{}` dan `format!`), implementasikan trait **`std::fmt::Display`**.

**Bonus besar:** begitu sebuah tipe mengimplementasikan `Display`, Rust otomatis memberinya method **`.to_string()`** lewat *Blanket Implementation* di *standard library*!

```rust
use std::fmt;

struct Produk {
    nama: String,
    harga: u64,
}

impl fmt::Display for Produk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `write!` menulis format ke Formatter tanpa mengalokasikan String baru
        write!(f, "{} (Rp{})", self.nama, self.harga)
    }
}

fn main() {
    let p = Produk {
        nama: String::from("Buku Rust"),
        harga: 120_000,
    };
    println!("Item: {p}");              // Memakai Display
    let teks: String = p.to_string();   // Otomatis tersedia karena impl Display!
    println!("Sebagai String: {teks}");
}
```

---

## 2. Trait `Deref` & *Deref Coercion*

Pernah bertanya-tanya kenapa fungsi `fn cetak(s: &str)` bisa langsung menerima `&String`? Jawabannya adalah trait **`Deref`**!

- `Deref` mendefinisikan perilaku operator **`*x`** (dereference) dan mengubah `&Pembungkus<T>` menjadi `&T` secara otomatis ketika dikirim ke fungsi (*Deref Coercion*).
- Berkat *Deref Coercion*:
  - `&String` otomatis berubah menjadi `&str`.
  - `&Vec<T>` otomatis berubah menjadi `&[T]`.
  - `&Box<T>` otomatis berubah menjadi `&T`.

Kamu bisa melihat cara kerjanya dengan membuat *Smart Pointer* sederhana sendiri:

```rust
use std::ops::Deref;

struct KotakSaya<T>(T);

impl<T> KotakSaya<T> {
    fn baru(nilai: T) -> Self {
        Self(nilai)
    }
}

impl<T> Deref for KotakSaya<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn sapa(nama: &str) {
    println!("Halo, {nama}!");
}

fn main() {
    let x = KotakSaya::baru(42);
    println!("Nilai di dalam kotak: {}", *x); // Memanggil *(x.deref())

    let nama = KotakSaya::baru(String::from("Budi"));
    // Deref Coercion berantai: &KotakSaya<String> -> &String -> &str!
    sapa(&nama);
}
```

> [!TIP]
> **Aturan `DerefMut`:** Jika butuh `*x = nilai_baru` atau meneruskan `&mut Pembungkus<T>` menjadi `&mut T`, implementasikan juga `std::ops::DerefMut` (syaratnya `Deref` harus sudah diimplementasikan lebih dulu).

---

## 3. Static Dispatch vs Dynamic Dispatch (`impl Trait` vs `dyn Trait`)

```mermaid
flowchart LR
    CALL["Fungsi / Koleksi Menerima Trait"] -->|"Static Dispatch: impl Trait / &lt;T: Trait&gt;"| ST["Compiler buat versi spesifik per tipe\n✅ Tercepat (bisa di-inline)\n❌ Koleksi harus 1 tipe seragam"]
    CALL -->|"Dynamic Dispatch: &dyn Trait / Box&lt;dyn Trait&gt;"| DY["Pakai vtable (pointer method saat runtime)\n✅ 1 Vec bisa campur banyak tipe berbeda\n❌ Sedikit overhead pointer lookup"]
```

- **Static Dispatch (`&impl Trait` / `<T: Trait>`):** pilih ini secara *default* karena paling cepat (tidak ada *vtable lookup*).
- **Dynamic Dispatch (`&dyn Trait` / `Box<dyn Trait>`):** pilih saat kamu memang butuh menyimpan tipe berbeda dalam 1 koleksi (`Vec<Box<dyn Notifikasi>>`) atau ingin mengurangi ukuran binary.

```rust
trait Notifikasi {
    fn kirim(&self, pesan: &str);
}

struct Email { alamat: String }
struct Sms { nomor: String }

impl Notifikasi for Email {
    fn kirim(&self, pesan: &str) {
        println!("[EMAIL -> {}] {pesan}", self.alamat);
    }
}

impl Notifikasi for Sms {
    fn kirim(&self, pesan: &str) {
        println!("[SMS -> {}] {pesan}", self.nomor);
    }
}

// Static dispatch: tipe T ditentukan saat compile
fn kirim_cepat(saluran: &impl Notifikasi, pesan: &str) {
    saluran.kirim(pesan);
}

// Dynamic dispatch: bisa menerima slice berisi campuran Email dan Sms!
fn broadcast(daftar: &[Box<dyn Notifikasi>], pesan: &str) {
    for saluran in daftar {
        saluran.kirim(pesan);
    }
}

fn main() {
    let e = Email { alamat: String::from("a@contoh.id") };
    kirim_cepat(&e, "Selamat datang!");

    let saluran: Vec<Box<dyn Notifikasi>> = vec![
        Box::new(Email { alamat: String::from("budi@mail.id") }),
        Box::new(Sms { nomor: String::from("08123456789") }),
    ];
    broadcast(&saluran, "Server maintenance pukul 23:00");
}
```

> [!WARNING]
> **Syarat *Object Safety* (`dyn Trait`):**
> Tidak semua trait bisa dijadikan `dyn Trait`. Sebuah trait **tidak** *dyn-compatible* jika method-nya mengembalikan `Self` (misal `Clone`) atau memiliki parameter generik `fn foo<T>(&self, x: T)`. Jika butuh meng-clone `dyn Trait`, gunakan pola helper method khusus.

---

## 4. Associated Types, Supertraits, & Blanket Implementation

### A. Associated Types (`type Output;`) vs Generic Trait (`Trait<T>`)
- Pakai **Generic Trait** (`trait Konversi<T>`) jika **1 tipe boleh mengimplementasikan trait ini berkali-kali** untuk target `T` yang berbeda (misal `From<i32>` dan `From<String>` pada tipe yang sama).
- Pakai **Associated Type** (`type Item;`) jika **1 tipe hanya punya tepat 1 jenis output alami** (seperti `Iterator::Item` — iterator atas `Vec<i32>` pasti menghasilkan `i32`, tidak perlu menulis `Iterator<i32>` di mana-mana!).

### B. Supertraits (`trait A: B`)
Menyatakan bahwa siapa pun yang mengimplementasikan `A` **wajib sudah mengimplementasikan `B`** (mirip pewarisan kontrak).

### C. Blanket Implementation (`impl<T: ...> TraitSaya for T`)
Mengimplementasikan sebuah trait sekaligus untuk **semua tipe `T` yang memenuhi syarat tertentu**.

```rust
use std::fmt;

// Supertrait: setiap `Laporan` wajib sudah mengimplementasikan `fmt::Display`
trait Laporan: fmt::Display {
    fn cetak_berbingkai(&self) {
        let isi = self.to_string(); // Boleh panggil .to_string() karena Display!
        let garis = "=".repeat(isi.len() + 4);
        println!("{garis}\n| {isi} |\n{garis}");
    }
}

// Associated Type: setiap Penyimpanan hanya punya 1 tipe `Item`
trait Penyimpanan {
    type Item;
    fn ambil(&self) -> Option<&Self::Item>;
}

struct Gudang {
    utama: Option<String>,
}

impl Penyimpanan for Gudang {
    type Item = String;
    fn ambil(&self) -> Option<&Self::Item> {
        self.utama.as_ref()
    }
}

// Blanket Implementation: semua tipe yang impl Display otomatis mendapat trait Ringkas!
trait Ringkas {
    fn info_ringkas(&self) -> String;
}

impl<T: fmt::Display> Ringkas for T {
    fn info_ringkas(&self) -> String {
        format!("[INFO] {self}")
    }
}

struct Tagihan(u64);
impl fmt::Display for Tagihan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Total Tagihan: Rp{}", self.0)
    }
}
impl Laporan for Tagihan {}

fn main() {
    let t = Tagihan(250_000);
    t.cetak_berbingkai();
    println!("{}", t.info_ringkas());

    let g = Gudang { utama: Some(String::from("Laptop")) };
    println!("Isi gudang: {:?}", g.ambil());
}
```

---

## 5. Arsitektur Proyek Multi-File, Visibilitas, Integration & Doc Tests

Saat proyek makin besar, memisahkan logika bisnis ke **`src/lib.rs`** (library internal) dan menyisakan **`src/main.rs`** hanya sebagai titik masuk CLI tipis adalah praktik terbaik di Rust — karena **`tests/` hanya bisa menguji kode yang diekspor dari `lib.rs`!**

```text
aplikasi_kasir/
├── Cargo.toml
├── src/
│   ├── main.rs            # Memanggil fungsi publik dari crate `aplikasi_kasir::...`
│   ├── lib.rs             # Mendeklarasikan `pub mod model; pub mod layanan;`
│   ├── model.rs           # Isi `mod model`
│   └── layanan/           # Folder submodul
│       ├── mod.rs         # Atau gunakan `src/layanan.rs` (keduanya valid)
│       └── diskon.rs
└── tests/
    └── integrasi_test.rs  # Integration test (diperlakukan seperti pengguna luar!)
```

**Aturan Path & Visibilitas Penting:**
| Sintaks | Arti |
| :--- | :--- |
| `crate::model::User` | Jalur absolut dari akar crate (`src/lib.rs` / `src/main.rs`) |
| `super::hitung` | Naik satu level ke modul induk |
| `pub(crate) fn bantu()` | Publik **hanya di dalam crate ini saja**, tersembunyi dari pengguna luar |
| `pub(super) struct X` | Publik hanya untuk modul induk langsungnya |
| `pub use layanan::diskon::hitung_diskon;` | **Re-export**: agar pengguna luar cukup menulis `aplikasi_kasir::hitung_diskon` |

**Integration Test (`tests/integrasi_test.rs`) vs Unit Test:**
- **Unit Test** berada di file yang sama (`#[cfg(test)] mod tests`) dan bisa menguji fungsi **private**.
- **Integration Test** berada di folder `tests/` di luar `src/`, otomatis dikompilasi sebagai crate terpisah saat `cargo test`, dan **hanya bisa memanggil item `pub`** dari `src/lib.rs`.
- **Doc Test** ditulis di dalam komentar `///` dengan blok ` ``` `: setiap contoh kode di dokumentasimu otomatis dicompile dan dijalankan saat `cargo test` (atau `cargo test --doc`)!

---

<div align="center">

⬅️ [Bab 15: Type System Lanjutan & `unsafe`](../15-fitur-lanjutan-type-system-dan-unsafe/materi.md) · [📝 Kerjakan Soal Bab 16](./soal.md) · ➡️ [Bab 17: Error Handling Industri, Waktu & OS](../17-error-handling-industri-waktu-dan-os/materi.md)

</div>
