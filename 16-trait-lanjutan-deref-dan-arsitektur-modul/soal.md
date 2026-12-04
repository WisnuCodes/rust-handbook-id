[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 16](./materi.md) · [➡️ Materi Bab 17](../17-error-handling-industri-waktu-dan-os/materi.md)

# 📝 Soal Latihan Bab 16: Trait Lanjutan, `Deref`, & Arsitektur Modul

**Daftar Progres:**
- [ ] Soal 1 — Implementasi `std::fmt::Display` untuk Struct (`🟢 Mudah`)
- [ ] Soal 2 — Smart Pointer Mini dengan `Deref` (`🟡 Menengah`)
- [ ] Soal 3 — Koleksi Polimorfik `Box<dyn Trait>` (`🟡 Menengah`)
- [ ] Soal 4 — Associated Types & Supertrait (`🟡 Menengah–Susah`)

---

## Soal 1 (`🟢 Mudah`) — Implementasi `std::fmt::Display`

Buat `struct Koordinat { x: i32, y: i32 }` dan implementasikan `std::fmt::Display` sehingga saat dicetak dengan `println!("{k}")` tampil sebagai `(x, y)`, misalnya `(10, -5)`. Buktikan bahwa `k.to_string()` juga otomatis bekerja.

<details><summary>💡 Petunjuk</summary>

Implementasikan `impl std::fmt::Display for Koordinat` dan gunakan `write!(f, "({}, {})", self.x, self.y)`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
use std::fmt;

struct Koordinat {
    x: i32,
    y: i32,
}

impl fmt::Display for Koordinat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

fn main() {
    let k = Koordinat { x: 10, y: -5 };
    println!("Lokasi: {k}");
    let teks = k.to_string();
    assert_eq!(teks, "(10, -5)");
    println!("String: {teks}");
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Pembungkus Validasi dengan `Deref`

Buat `struct TeksRapi(String)` dengan constructor `TeksRapi::baru(s: &str)` yang otomatis memanggil `.trim()`. Implementasikan `Deref<Target = str>` agar `TeksRapi` bisa langsung dikirim ke fungsi `fn panjang(s: &str) -> usize` dan bisa langsung memanggil method `&str` seperti `.to_uppercase()`.

<details><summary>💡 Petunjuk</summary>

Di dalam `impl Deref for TeksRapi`, tetapkan `type Target = str;` dan kembalikan `&self.0` dari `fn deref(&self) -> &str`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::ops::Deref;

struct TeksRapi(String);

impl TeksRapi {
    fn baru(s: &str) -> Self {
        Self(s.trim().to_string())
    }
}

impl Deref for TeksRapi {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn panjang(s: &str) -> usize {
    s.len()
}

fn main() {
    let t = TeksRapi::baru("   rust   ");
    println!("Panjang: {}", panjang(&t));           // Deref coercion &TeksRapi -> &str
    println!("Kapital: {}", t.to_uppercase());      // Auto-deref memanggil method str
}
```
</details>

---

## Soal 3 (`🟡 Menengah`) — Koleksi Polimorfik dengan `Box<dyn Diskon>`

Buat trait `Diskon` dengan method `hitung(&self, harga: f64) -> f64`. Implementasikan untuk dua struct:
- `DiskonPersen(f64)` (memotong sebesar persen, misal `10.0` berarti potong 10%)
- `DiskonNominal(f64)` (memotong langsung nominal rupiah, minimal hasil `0.0`)

Buat `Vec<Box<dyn Diskon>>` dan terapkan semua diskon secara berurutan pada harga awal `100_000.0`.

<details><summary>💡 Petunjuk</summary>

Gunakan `.max(0.0)` pada `DiskonNominal` agar harga tidak pernah negatif.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
trait Diskon {
    fn hitung(&self, harga: f64) -> f64;
}

struct DiskonPersen(f64);
struct DiskonNominal(f64);

impl Diskon for DiskonPersen {
    fn hitung(&self, harga: f64) -> f64 {
        harga * (1.0 - self.0 / 100.0)
    }
}

impl Diskon for DiskonNominal {
    fn hitung(&self, harga: f64) -> f64 {
        (harga - self.0).max(0.0)
    }
}

fn main() {
    let daftar_diskon: Vec<Box<dyn Diskon>> = vec![
        Box::new(DiskonPersen(10.0)),
        Box::new(DiskonNominal(15_000.0)),
    ];

    let mut harga = 100_000.0;
    for d in &daftar_diskon {
        harga = d.hitung(harga);
    }
    println!("Harga akhir: Rp{harga:.0}"); // 75000
}
```
</details>

---

## Soal 4 (`🟡 Menengah–Susah`) — Associated Types & Supertrait

Buat trait `SumberData` dengan associated type `type Output;` dan method `fn baca(&self) -> Self::Output;`. Lalu buat supertrait `SumberTercetak: SumberData` dengan syarat `Self::Output: std::fmt::Display` dan default method `fn tampilkan(&self)` yang mencetak hasil `self.baca()`. Implementasikan keduanya untuk `struct SensorSuhu(f64);`.

<details><summary>💡 Petunjuk</summary>

Deklarasikan `trait SumberTercetak: SumberData where Self::Output: std::fmt::Display { ... }`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
use std::fmt;

trait SumberData {
    type Output;
    fn baca(&self) -> Self::Output;
}

trait SumberTercetak: SumberData
where
    Self::Output: fmt::Display,
{
    fn tampilkan(&self) {
        println!("Nilai terbaca: {}", self.baca());
    }
}

struct SensorSuhu(f64);

impl SumberData for SensorSuhu {
    type Output = f64;
    fn baca(&self) -> Self::Output {
        self.0
    }
}

impl SumberTercetak for SensorSuhu {}

fn main() {
    let sensor = SensorSuhu(28.5);
    sensor.tampilkan();
}
```
</details>
