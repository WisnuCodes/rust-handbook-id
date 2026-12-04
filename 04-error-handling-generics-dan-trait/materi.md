[🏠 Daftar Isi](../README.md) · [⬅️ Bab 03](../03-koleksi-closure-dan-iterator/materi.md) · [📝 Latihan Soal Bab 04](./soal.md)

# 🟡 Bab 04: Error Handling, Generics, Trait, dan Modul

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 03 (Koleksi, Closure & Iterator)](../03-koleksi-closure-dan-iterator/materi.md)** dan memanfaatkan `enum` dari [Bab 02](../02-ownership-borrowing-dan-struct/materi.md). Setelah bisa mengolah data dengan iterator, sekarang kita belajar menangani kegagalan secara aman tanpa `null`/`try-catch` (`Option`, `Result`, `?`) sekaligus membuat kode generik yang *reusable* (`<T>`, `Trait`, `mod`) sebelum menyentuh lifetime & concurrency di [Bab 05](../05-lanjutan-lifetime-smart-pointer-async/materi.md).
>
> **Target Belajar Bab Ini:**
> - Menangani nilai kosong & error secara aman dengan `Option<T>`, `Result<T, E>`, dan operator `?`.
> - Menghindari penggunaan `.unwrap()` sembarangan di kode produksi.
> - Menulis kode *reusable* menggunakan **Generics (`<T>`)** dan **Trait** (kontrak perilaku).
> - Mengatur visibilitas modul menggunakan `mod`, `pub`, dan `use`.

---

## 1. Error Handling yang Aman (`Option` & `Result`)

Di banyak bahasa lain, fungsi yang gagal akan melempar *exception* tersembunyi atau mengembalikan `null` — kalau programmer lupa mengeceknya, program bisa crash mendadak di produksi (*NullPointerException*).

Rust tidak punya `null` maupun *exception*. Sebagai gantinya, fungsi yang bisa kosong atau gagal **wajib menyatakan kemungkinannya langsung di tipe kembalian** lewat dua `enum` bawaan:
- **`Option<T>`** (`Some(nilai)` atau `None`): untuk sesuatu yang **bisa ada atau tidak ada** (misal mencari data di array, belum tentu ketemu).
- **`Result<T, E>`** (`Ok(nilai)` atau `Err(error)`): untuk operasi yang **bisa berhasil atau gagal dengan alasan tertentu** (misal membuka file, mem-parsing angka, login).

```mermaid
flowchart TD
    F["Pemanggilan Fungsi"] -->|"Bisa Kosong"| OPT["Option"]
    F -->|"Bisa Gagal"| RES["Result"]
    OPT -->|"Ada Nilai"| SOME["Some(T)"]
    OPT -->|"Kosong"| NONE["None"]
    RES -->|"Berhasil"| OK["Ok(T)"]
    RES -->|"Gagal"| ERR["Err(E)"]
```

### A. `Option<T>` (Nilai Ada atau Kosong)
Selain memakai `match` atau `if let`, `Option` punya method berantai yang sangat praktis agar kode tetap bersih:
- `.unwrap_or(default)` → pakai nilai cadangan jika `None`.
- `.unwrap_or_else(|| hitung())` → jalankan closure hanya jika `None` (*lazy*, hemat jika cadangannya mahal dihitung).
- `.map(|v| ...)` → ubah nilai di dalam `Some(v)` tanpa membuang bungkus `Option` (kalau `None`, tetap `None`).
- `.and_then(|v| ...)` → rangkai fungsi lain yang **juga mengembalikan `Option`** (mencegah `Option<Option<T>>`).
- `.ok_or(err)` → ubah `Option<T>` menjadi `Result<T, E>` (`Some(v)` jadi `Ok(v)`, `None` jadi `Err(err)`).

```rust
fn main() {
    let teks = Some("  42  ");
    let angka = teks
        .map(|s| s.trim())                      // Some("42")
        .and_then(|s| s.parse::<i32>().ok())    // .ok() ubah Result -> Option -> Some(42)
        .unwrap_or(0);                          // 42 (atau 0 jika di langkah mana pun None)
    println!("Angka: {angka}");
}
```

### B. `Result<T, E>` dan Operator `?`
Ketika sebuah fungsi bisa gagal karena beberapa alasan berbeda, definisikan `enum` error khusus agar pemanggil tahu persis penyebab kegagalannya.

Daripada menulis `match` berulang-ulang di setiap langkah untuk meneruskan `Err`, gunakan **operator `?`**:
- Jika hasilnya `Ok(nilai)` → `?` membongkar `nilai` dan melanjutkan baris berikutnya.
- Jika hasilnya `Err(e)` → `?` **langsung melakukan `return Err(e.into())`** keluar dari fungsi saat ini!
*(Syarat memakai `?`: fungsi tempat `?` berada harus mengembalikan `Result` atau `Option` yang cocok.)*

```rust
#[derive(Debug)]
enum AuthError {
    UsernameKosong,
    PasswordTerlaluPendek,
}

fn validasi_login(user: &str, pass: &str) -> Result<String, AuthError> {
    if user.trim().is_empty() {
        return Err(AuthError::UsernameKosong);
    }
    if pass.len() < 8 {
        return Err(AuthError::PasswordTerlaluPendek);
    }
    Ok(format!("Selamat datang, {user}!"))
}

// Operator `?` otomatis membongkar Ok(val) atau langsung mengembalikan Err(...) ke pemanggil:
fn proses_sesi(user: &str, pass: &str) -> Result<usize, AuthError> {
    let pesan = validasi_login(user, pass)?;
    Ok(pesan.len())
}

fn main() {
    println!("{:?}", proses_sesi("budi", "rahasia123")); // Ok(21)
    println!("{:?}", proses_sesi("budi", "123"));        // Err(PasswordTerlaluPendek)
}
```

> [!TIP]
> **Menangani Banyak Jenis Error Sekaligus (`Box<dyn std::error::Error>`):**
> Saat menulis program cepat atau `fn main() -> Result<(), Box<dyn std::error::Error>>`, kamu bisa memakai `?` untuk **berbagai jenis error sekaligus** (misal error I/O file + error parsing angka), karena semua error standar mengimplementasikan trait `std::error::Error`.

> [!WARNING]
> **Kapan `.unwrap()` / `.expect()` dan `panic!` Boleh Dipakai?**
> `.unwrap()` dan `panic!` akan **menghentikan program seketika**. Gunakan hanya pada tes otomatis (`#[test]`), prototipe cepat, atau kondisi yang secara logika **tidak mungkin gagal**. Untuk input user, file, atau jaringan, selalu tangani `Result` dengan `match`, `if let`, atau `?`.

---

## 2. Generics (`<T>`)

Tanpa Generics, kita harus menulis `terbesar_i32`, `terbesar_f64`, `terbesar_char`, dst. Dengan **Generics (`<T>`)**, kita cukup menulis satu fungsi atau `struct` yang bekerja untuk berbagai tipe `T`.

**Bagaimana performanya?** Di Rust, Generics tidak membuat program lambat! Saat kompilasi, compiler otomatis menggandakan kode untuk tiap tipe konkret yang dipakai (*monomorphization*), sehingga kecepatannya setara dengan menulis fungsi manual per tipe.

Perhatikan pula **Trait Bound** pada `<T: PartialOrd>`: karena tidak semua tipe bisa dibandingkan dengan `>`, kita memberi syarat bahwa `T` wajib bisa dibandingkan (`PartialOrd`).

```rust
// Fungsi generik mencari elemen terbesar (mensyaratkan Trait `PartialOrd`)
fn terbesar<T: PartialOrd>(daftar: &[T]) -> Option<&T> {
    let mut maks = daftar.first()?;
    for item in daftar {
        if item > maks {
            maks = item;
        }
    }
    Some(maks)
}

#[derive(Debug)]
struct KotakRespon<T> {
    sukses: bool,
    data: Option<T>,
}

fn main() {
    let angka = [10, 45, 23, 8];
    println!("Terbesar: {:?}", terbesar(&angka));

    let respon = KotakRespon { sukses: true, data: Some("Data OK") };
    println!("Sukses: {}, Data: {:?}", respon.sukses, respon.data);
}
```

---

## 3. Trait (Kontrak Perilaku)

`Trait` mirip dengan *interface* di bahasa lain: ia mendefinisikan **daftar method yang wajib dimiliki** oleh sebuah tipe agar tipe-tipe berbeda dapat diperlakukan secara seragam.
- Sebuah trait juga boleh menyediakan **implementasi default** (seperti `fn cetak` di bawah) yang otomatis didapat tipe pengimplementasinya.

```rust
trait DapatDirangkum {
    fn ringkasan(&self) -> String;

    // Default implementation (boleh dipakai langsung atau di-override)
    fn cetak(&self) {
        println!("[RINGKASAN] {}", self.ringkasan());
    }
}

#[derive(PartialEq)]
struct Artikel {
    judul: String,
    penulis: String,
}

impl DapatDirangkum for Artikel {
    fn ringkasan(&self) -> String {
        format!("{} (oleh {})", self.judul, self.penulis)
    }
}

fn main() {
    let a = Artikel {
        judul: String::from("Belajar Rust"),
        penulis: String::from("Wisnu"),
    };
    a.cetak();
}
```

### Trait Bounds (`impl Trait`, `where`, vs `dyn Trait`)
Membatasi parameter fungsi agar hanya menerima tipe yang memenuhi kontrak trait tertentu:
- **`&impl Trait`:** sintaks ringkas (*Static Dispatch* — cepat, tipe ditentukan saat compile, tetapi setiap panggilan di-monomorphize).
- **`<T: Trait1 + Trait2>` atau `where`:** cocok jika butuh lebih dari 1 trait atau dua parameter harus bertipe `T` yang sama persis (seperti `a: &T, b: &T` di bawah).
- **`&dyn Trait` / `Box<dyn Trait>`:** *Dynamic Dispatch* (dibahas di Bab 05) — berguna jika ingin menyimpan **berbagai tipe berbeda** dalam satu `Vec` yang sama saat runtime.
```rust
trait DapatDirangkum {
    fn ringkasan(&self) -> String;
    fn cetak(&self) {
        println!("[RINGKASAN] {}", self.ringkasan());
    }
}

#[derive(PartialEq)]
struct Catatan {
    teks: String,
}

impl DapatDirangkum for Catatan {
    fn ringkasan(&self) -> String {
        self.teks.clone()
    }
}

// Cara ringkas:
fn tampilkan(item: &impl DapatDirangkum) {
    item.cetak();
}

// Cara eksplisit (`where` clause — rapi jika syarat trait banyak):
fn bandingkan_dan_cetak<T>(a: &T, b: &T)
where
    T: DapatDirangkum + PartialEq,
{
    if a == b {
        println!("Isinya sama: {}", a.ringkasan());
    }
}

fn main() {
    let c1 = Catatan { teks: String::from("Belajar Trait") };
    let c2 = Catatan { teks: String::from("Belajar Trait") };
    tampilkan(&c1);
    bandingkan_dan_cetak(&c1, &c2);
}
```

*(Untuk pembahasan lengkap trait lanjutan seperti `Default`, `TryFrom`, `AsRef`, `Deref`, `Drop`, dan `std::ops`, lihat [Bab 14](../14-trait-standar-dan-operator-overloading/materi.md).)*

---

## 4. Organisasi Kode: `mod`, `pub`, `use`, dan Multi-File

Agar kode tidak menumpuk di `main.rs`, Rust memakai sistem modul (`mod`).

> [!IMPORTANT]
> **Aturan Visibilitas Rust:**
> Di Rust, seluruh item (fungsi, struct, **dan tiap field di dalam struct!**) bersifat **private secara default**. Tambahkan `pub` jika ingin bisa diakses dari luar modul. (Tambahan: `pub(crate)` membuat item bisa dipakai di seluruh proyek/crate kita sendiri, tapi tetap tersembunyi dari proyek luar.)

```rust
mod matematika {
    pub fn tambah(a: i32, b: i32) -> i32 {
        a + b
    }

    fn rahasia() -> i32 {
        42 // Private, hanya bisa dipanggil dari dalam `mod matematika`
    }

    pub fn ambil_rahasia_ganda() -> i32 {
        rahasia() * 2 // ✅ Boleh memanggil `rahasia()` karena masih satu modul
    }
}

use matematika::{ambil_rahasia_ganda, tambah};

fn main() {
    println!("3 + 4 = {}", tambah(3, 4));
    println!("Rahasia x 2 = {}", ambil_rahasia_ganda());
    // matematika::rahasia(); // ❌ ERROR compile: function `rahasia` is private
}
```

### Memecah Kode ke Banyak File (`src/`)
Saat proyek membesar, kamu tidak menulis `mod nama { ... }` di satu file, melainkan membuat file baru:
```text
src/
├── main.rs        # Deklarasikan `mod model;` dan `mod layanan;`
├── model.rs       # Otomatis menjadi isi `mod model`
└── layanan/
    ├── mod.rs     # Atau buat `src/layanan.rs` + folder `src/layanan/` (gaya modern)
    └── auth.rs    # Di `layanan.rs`, tulis `pub mod auth;`
```
Di dalam file modul lain, gunakan awalan jalur:
- **`crate::...`** → merujuk mulai dari akar proyek (`src/main.rs` atau `src/lib.rs`).
- **`super::...`** → naik satu tingkat ke modul induknya.
- **`pub use ...`** → mengekspos ulang (*re-export*) item dari submodul supaya pemanggil luar cukup menulis path yang lebih pendek.

---

<div align="center">

⬅️ [Bab 03: Koleksi & Iterator](../03-koleksi-closure-dan-iterator/materi.md) · [📝 Kerjakan Soal Bab 04](./soal.md) · ➡️ [Bab 05: Lifetime, Smart Pointer & Async](../05-lanjutan-lifetime-smart-pointer-async/materi.md)

</div>
