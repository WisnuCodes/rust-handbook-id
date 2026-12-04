[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 14](./materi.md) · [➡️ Materi Bab 15](../15-fitur-lanjutan-type-system-dan-unsafe/materi.md)

# 📝 Soal Latihan Bab 14: Standard Library Traits & Operator Overloading

**Daftar Progres:**
- [ ] Soal 1 — Konfigurasi dengan `Default` Manual (`🟢 Mudah`)
- [ ] Soal 2 — Validasi Tipe `Port` dengan `TryFrom` (`🟡 Menengah`)
- [ ] Soal 3 — Operator Overloading `+` dan `-` pada `Rupiah` (`🟡 Menengah`)
- [ ] Soal 4 — Smart Wrapper dengan `Deref`, `DerefMut`, dan `Drop` (`🔴 Susah`)

---

## Soal 1 (`🟢 Mudah`) — Konfigurasi dengan `Default` Manual

Buat `struct Pengaturan { tema: String, ukuran_font: u8, auto_save: bool }`, implementasikan `Default` manual (`"gelap"`, `14`, `true`), lalu buat instance baru yang hanya mengubah `ukuran_font: 18` dengan `..Default::default()`.

<details><summary>💡 Petunjuk</summary>

Implementasikan `impl Default for Pengaturan { fn default() -> Self { ... } }`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
#[derive(Debug)]
struct Pengaturan {
    tema: String,
    ukuran_font: u8,
    auto_save: bool,
}

impl Default for Pengaturan {
    fn default() -> Self {
        Self {
            tema: String::from("gelap"),
            ukuran_font: 14,
            auto_save: true,
        }
    }
}

fn main() {
    let p = Pengaturan {
        ukuran_font: 18,
        ..Default::default()
    };
    println!("{:?}", p);
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Validasi Tipe dengan `TryFrom`

Buat `struct Port(u16)` yang hanya menerima nilai `1..=65535`. Implementasikan `TryFrom<i32> for Port` dengan error `&'static str`.

<details><summary>💡 Petunjuk</summary>

Cek `if !(1..=65535).contains(&val)` lalu kembalikan `Err(...)`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::convert::TryFrom;

#[derive(Debug, PartialEq)]
struct Port(u16);

impl TryFrom<i32> for Port {
    type Error = &'static str;

    fn try_from(val: i32) -> Result<Self, Self::Error> {
        if !(1..=65535).contains(&val) {
            return Err("Port harus berada di antara 1 sampai 65535");
        }
        Ok(Port(val as u16))
    }
}

fn main() {
    println!("{:?}", Port::try_from(8080));
    println!("{:?}", Port::try_from(0));
    let p: Result<Port, _> = 70_000.try_into();
    println!("{:?}", p);
}
```
</details>

---

## Soal 3 (`🟡 Menengah`) — Operator Overloading `+` dan `-` pada `Rupiah`

Buat `struct Rupiah(i64)` yang mengimplementasikan `Add`, `Sub`, dan `Display` (`"Rp50000"`) agar `let sisa = dompet + bonus - belanja;` berfungsi langsung.

<details><summary>💡 Petunjuk</summary>

Turunkan `#[derive(Debug, Copy, Clone, PartialEq)]` dan implementasikan `std::ops::Add`, `std::ops::Sub`, serta `std::fmt::Display`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
use std::fmt;
use std::ops::{Add, Sub};

#[derive(Debug, Copy, Clone, PartialEq)]
struct Rupiah(i64);

impl Add for Rupiah {
    type Output = Self;
    fn add(self, rhs: Self) -> Self { Rupiah(self.0 + rhs.0) }
}

impl Sub for Rupiah {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self { Rupiah(self.0 - rhs.0) }
}

impl fmt::Display for Rupiah {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Rp{}", self.0)
    }
}

fn main() {
    let sisa = Rupiah(100_000) + Rupiah(50_000) - Rupiah(35_000);
    println!("Sisa uang: {sisa}"); // Rp115000
}
```
</details>

---

## Soal 4 (`🔴 Susah`) — Smart Wrapper dengan `Deref`, `DerefMut`, dan `Drop`

Buat generic `struct KotakTerpantau<T> { nama: String, isi: T }` yang mengimplementasikan `Deref<Target = T>`, `DerefMut`, dan `Drop`.

<details><summary>💡 Petunjuk</summary>

`deref` mengembalikan `&self.isi`, `deref_mut` mengembalikan `&mut self.isi`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
use std::ops::{Deref, DerefMut};

struct KotakTerpantau<T> {
    nama: String,
    isi: T,
}

impl<T> Deref for KotakTerpantau<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target { &self.isi }
}

impl<T> DerefMut for KotakTerpantau<T> {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.isi }
}

impl<T> Drop for KotakTerpantau<T> {
    fn drop(&mut self) {
        println!("Kotak '{}' dibersihkan dari memori!", self.nama);
    }
}

fn main() {
    let mut teks = KotakTerpantau {
        nama: String::from("Pesan"),
        isi: String::from("Halo"),
    };
    teks.push_str(" Rust!"); // Memanggil method String langsung via DerefMut
    println!("Isi: {}, Panjang: {}", *teks, teks.len());
}
```
</details>

---

<div align="center">

⬅️ [Materi Bab 14](./materi.md) · ➡️ [Bab 15: Type System Lanjutan & `unsafe`](../15-fitur-lanjutan-type-system-dan-unsafe/materi.md)

</div>
