[🏠 Daftar Isi](../README.md) · [⬅️ Bab 03](../03-koleksi-closure-dan-iterator/materi.md) · [📝 Latihan Soal Bab 04](./soal.md)

# 🟡 Bab 04: Error Handling, Generics, Trait, dan Modul

> [!NOTE]
> **Target Belajar Bab Ini:**
> - Menangani nilai kosong & error secara aman dengan `Option<T>`, `Result<T, E>`, dan operator `?`.
> - Menghindari penggunaan `.unwrap()` sembarangan di kode produksi.
> - Menulis kode *reusable* menggunakan **Generics (`<T>`)** dan **Trait** (kontrak perilaku).
> - Mengatur visibilitas modul menggunakan `mod`, `pub`, dan `use`.

---

## 1. Error Handling yang Aman (`Option` & `Result`)

Rust tidak mengenal konsep `null` ataupun pengecualian (*exception*) tersembunyi. Kemungkinan nilai kosong atau gagal terlihat langsung dari tipe kembalian fungsi.

```mermaid
flowchart TD
    F["Pemanggilan Fungsi"] -->|"Bisa Kosong"| OPT["Option&lt;T&gt;"]
    F -->|"Bisa Gagal"| RES["Result&lt;T, E&gt;"]
    OPT -->|"Ada Nilai"| SOME["Some(T)"]
    OPT -->|"Kosong"| NONE["None"]
    RES -->|"Berhasil"| OK["Ok(T)"]
    RES -->|"Gagal"| ERR["Err(E)"]
```

### A. `Option<T>` (Nilai Ada atau Kosong)
**Method penting agar kode bersih tanpa `match` panjang:**
- `.unwrap_or(default)` -> pakai nilai cadangan jika `None`.
- `.unwrap_or_else(|| hitung())` -> jalankan closure hanya jika `None` (*lazy*).
- `.map(|v| ...)` -> ubah nilai di dalam `Some(v)` tanpa membuang bungkus `Option`.
- `.and_then(|v| ...)` -> rangkai fungsi lain yang juga mengembalikan `Option`.
- `.ok_or(err)` -> ubah `Option<T>` menjadi `Result<T, E>`.

```rust
let teks = Some("  42  ");
let angka = teks
    .map(|s| s.trim())
    .and_then(|s| s.parse::<i32>().ok())
    .unwrap_or(0); // 42
```

### B. `Result<T, E>` dan Operator `?`
Ketika sebuah fungsi bisa gagal karena berbagai alasan, definisikan `enum` error khusus lalu gunakan operator **`?`** untuk meneruskan error secara otomatis ke pemanggil:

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
```

> [!WARNING]
> **Kapan `.unwrap()` / `.expect()` dan `panic!` Boleh Dipakai?**
> `.unwrap()` dan `panic!` akan **menghentikan program seketika**. Gunakan hanya pada tes otomatis (`#[test]`), prototipe cepat, atau kondisi yang secara logika **tidak mungkin gagal**. Untuk input user, file, atau jaringan, selalu tangani `Result` dengan `match`, `if let`, atau `?`.

---

## 2. Generics (`<T>`)

Generics memungkinkan kita menulis satu fungsi atau struct yang bekerja pada berbagai tipe data tanpa duplikasi kode—dan tetap secepat kode spesifik tipe (*monomorphization* saat kompilasi).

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
```

---

## 3. Trait (Kontrak Perilaku)

`Trait` mendefinisikan method apa saja yang **harus dimiliki** oleh sebuah tipe agar dapat berperilaku seragam.

```rust
trait DapatDirangkum {
    fn ringkasan(&self) -> String;

    // Default implementation (boleh dipakai langsung atau di-override)
    fn cetak(&self) {
        println!("[RINGKASAN] {}", self.ringkasan());
    }
}

struct Artikel {
    judul: String,
    penulis: String,
}

impl DapatDirangkum for Artikel {
    fn ringkasan(&self) -> String {
        format!("{} (oleh {})", self.judul, self.penulis)
    }
}
```

### Trait Bounds (`impl Trait` & `where`)
Membatasi parameter generik agar hanya menerima tipe yang memenuhi kontrak trait tertentu:
```rust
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
```

*(Untuk pembahasan lengkap trait lanjutan seperti `Default`, `TryFrom`, `AsRef`, `Deref`, `Drop`, dan `std::ops`, lihat [Bab 14](../14-trait-standar-dan-operator-overloading/materi.md).)*

---

## 4. Organisasi Kode: `mod`, `pub`, `use`

> [!IMPORTANT]
> Di Rust, seluruh item di dalam modul bersifat **private secara default**. Tambahkan kata kunci `pub` pada fungsi, struct, maupun field struct jika ingin diakses dari luar modul.

```rust
mod matematika {
    pub fn tambah(a: i32, b: i32) -> i32 {
        a + b
    }

    fn rahasia() -> i32 {
        42 // Private, hanya bisa dipanggil dari dalam `mod matematika`
    }
}

use matematika::tambah;

fn main() {
    println!("3 + 4 = {}", tambah(3, 4));
}
```

---

<div align="center">

⬅️ [Bab 03: Koleksi & Iterator](../03-koleksi-closure-dan-iterator/materi.md) · [📝 Kerjakan Soal Bab 04](./soal.md) · ➡️ [Bab 05: Lifetime, Smart Pointer & Async](../05-lanjutan-lifetime-smart-pointer-async/materi.md)

</div>
