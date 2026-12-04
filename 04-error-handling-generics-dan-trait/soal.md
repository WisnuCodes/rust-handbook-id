[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 04](./materi.md) · [➡️ Materi Bab 05](../05-lanjutan-lifetime-smart-pointer-async/materi.md)

# 📝 Soal Latihan Bab 04: Error Handling, Generics, dan Trait

**Daftar Progres:**
- [ ] Soal 1 — Parser Umur & Email dengan `Result` dan `?` (`🟡 Menengah`)
- [ ] Soal 2 — Fungsi & Struct Generik (`🟡 Menengah`)
- [ ] Soal 3 — Trait `DapatDiskon` & Polymorphism (`🟡 Menengah–Susah`)
- [ ] Soal 4 — Implementasi Trait `Display` dan `From` (`🔴 Susah`)
- [ ] Soal 5 — Fungsi Pencarian Generik dengan Closure `Fn` (`🔴 Susah`)

---

## Soal 1 (`🟡 Menengah`) — Parser Umur & Email dengan `Result` dan `?`

Buat `enum ValidasiError` (`FormatEmailSalah`, `UmurTidakValid`, `UmurTerlaluMuda`), struct `Pendaftar { email: String, umur: u8 }`, dan fungsi `daftar_akun(email: &str, umur_str: &str) -> Result<Pendaftar, ValidasiError>` dengan aturan:
1. `email` wajib mengandung `'@'` dan `'.'`.
2. `umur_str` di-parse menjadi `u8`; jika gagal -> `Err(ValidasiError::UmurTidakValid)`.
3. Jika `umur < 17` -> `Err(ValidasiError::UmurTerlaluMuda)`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Gunakan `.parse().map_err(|_| ValidasiError::UmurTidakValid)?` untuk mengubah error bawaan `ParseIntError` menjadi `ValidasiError` buatanmu sendiri.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
#[derive(Debug)]
enum ValidasiError {
    FormatEmailSalah,
    UmurTidakValid,
    UmurTerlaluMuda,
}

#[derive(Debug)]
struct Pendaftar {
    email: String,
    umur: u8,
}

fn daftar_akun(email: &str, umur_str: &str) -> Result<Pendaftar, ValidasiError> {
    if !email.contains('@') || !email.contains('.') {
        return Err(ValidasiError::FormatEmailSalah);
    }

    let umur: u8 = umur_str
        .trim()
        .parse()
        .map_err(|_| ValidasiError::UmurTidakValid)?;

    if umur < 17 {
        return Err(ValidasiError::UmurTerlaluMuda);
    }

    Ok(Pendaftar {
        email: email.to_string(),
        umur,
    })
}

fn main() {
    println!("{:?}", daftar_akun("budi@mail.com", "20"));
    println!("{:?}", daftar_akun("budi_salah", "20"));
    println!("{:?}", daftar_akun("budi@mail.com", "abc"));
    println!("{:?}", daftar_akun("budi@mail.com", "15"));
}
```

</details>

---

## Soal 2 (`🟡 Menengah`) — Fungsi & Struct Generik

1. Buat fungsi generik `ambil_elemen<T: Clone>(slice: &[T], idx: usize, default: T) -> T` yang mengembalikan salinan elemen pada `idx`, atau `default` jika indeks di luar batas.
2. Buat struct generik `Pasangan<A, B> { pertama: A, kedua: B }` beserta method `tukar(self) -> Pasangan<B, A>`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Gunakan `slice.get(idx).cloned().unwrap_or(default)` untuk poin 1. Untuk method `tukar`, tulis `impl<A, B> Pasangan<A, B>`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
fn ambil_elemen<T: Clone>(slice: &[T], idx: usize, default: T) -> T {
    slice.get(idx).cloned().unwrap_or(default)
}

#[derive(Debug)]
struct Pasangan<A, B> {
    pertama: A,
    kedua: B,
}

impl<A, B> Pasangan<A, B> {
    fn tukar(self) -> Pasangan<B, A> {
        Pasangan {
            pertama: self.kedua,
            kedua: self.pertama,
        }
    }
}

fn main() {
    let nama = vec![String::from("Ani"), String::from("Budi")];
    println!("{}", ambil_elemen(&nama, 5, String::from("Anonim")));

    let p = Pasangan { pertama: "Umur", kedua: 25 };
    println!("{:?}", p.tukar());
}
```

</details>

---

## Soal 3 (`🟡 Menengah–Susah`) — Trait `DapatDiskon`

Buat trait `DapatDiskon`:
- Method wajib: `harga_asli(&self) -> f64`
- Method default: `harga_setelah_diskon(&self, persen: f64) -> f64`

Implementasikan untuk `Buku { judul: String, harga: f64 }` dan `Langganan { paket: String, biaya_bulanan: f64, bulan: u32 }`, lalu buat fungsi generik `total_bayar<T: DapatDiskon>(items: &[T], diskon_persen: f64) -> f64`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Di dalam trait `DapatDiskon`, implementasi default bisa langsung memanggil `self.harga_asli() * (1.0 - persen / 100.0)`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
trait DapatDiskon {
    fn harga_asli(&self) -> f64;

    fn harga_setelah_diskon(&self, persen: f64) -> f64 {
        self.harga_asli() * (1.0 - persen / 100.0)
    }
}

struct Buku {
    judul: String,
    harga: f64,
}

impl DapatDiskon for Buku {
    fn harga_asli(&self) -> f64 {
        self.harga
    }
}

struct Langganan {
    paket: String,
    biaya_bulanan: f64,
    bulan: u32,
}

impl DapatDiskon for Langganan {
    fn harga_asli(&self) -> f64 {
        self.biaya_bulanan * self.bulan as f64
    }
}

fn total_bayar<T: DapatDiskon>(items: &[T], diskon_persen: f64) -> f64 {
    items.iter().map(|i| i.harga_setelah_diskon(diskon_persen)).sum()
}

fn main() {
    let daftar_buku = vec![
        Buku { judul: "Rust 101".into(), harga: 100_000.0 },
        Buku { judul: "Algoritma".into(), harga: 200_000.0 },
    ];
    let paket = Langganan { paket: "Pro".into(), biaya_bulanan: 50_000.0, bulan: 6 };

    println!("Total buku: Rp{}", total_bayar(&daftar_buku, 10.0));
    println!("Langganan: Rp{}", paket.harga_setelah_diskon(20.0));
}
```

</details>

---

## Soal 4 (`🔴 Susah`) — Implementasi Trait `Display` dan `From`

Buat *tuple struct* `struct SuhuCelcius(f64);` lalu implementasikan:
1. `std::fmt::Display` agar `println!("{suhu}")` mencetak format seperti `"25.5 °C"`.
2. `From<f64> for SuhuCelcius` agar bisa dipanggil `SuhuCelcius::from(30.0)` maupun `let s: SuhuCelcius = 30.0.into();`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Di dalam `impl fmt::Display`, gunakan `write!(f, "{:.1} °C", self.0)`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
use std::fmt;

struct SuhuCelcius(f64);

impl fmt::Display for SuhuCelcius {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.1} °C", self.0)
    }
}

impl From<f64> for SuhuCelcius {
    fn from(nilai: f64) -> Self {
        SuhuCelcius(nilai)
    }
}

fn main() {
    let s1 = SuhuCelcius::from(25.54);
    let s2: SuhuCelcius = 36.8.into();
    println!("Suhu 1: {s1}, Suhu 2: {s2}");
}
```

</details>

---

## Soal 5 (`🔴 Susah`) — Fungsi Pencarian Generik dengan Closure `Fn`

Buat fungsi generik `cari_pertama<T, F>(data: &[T], predikat: F) -> Option<&T>` di mana `F: Fn(&T) -> bool`.
Gunakan untuk mencari angka pertama kelipatan 7 di `[10, 15, 21, 28]` dan kata pertama yang panjangnya `> 5` di `["rust", "c++", "haskell", "go"]`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Lakukan loop `for item in data { if predikat(item) { return Some(item); } }` dan akhiri dengan `None`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

```rust
fn cari_pertama<T, F>(data: &[T], predikat: F) -> Option<&T>
where
    F: Fn(&T) -> bool,
{
    for item in data {
        if predikat(item) {
            return Some(item);
        }
    }
    None
}

fn main() {
    let angka = [10, 15, 21, 28];
    let bahasa = ["rust", "c++", "haskell", "go"];

    let kelipatan_7 = cari_pertama(&angka, |&x| x % 7 == 0);
    let kata_panjang = cari_pertama(&bahasa, |s| s.len() > 5);

    println!("Kelipatan 7: {:?}", kelipatan_7);     // Some(21)
    println!("Kata > 5 huruf: {:?}", kata_panjang); // Some("haskell")
}
```

</details>

---

<div align="center">

⬅️ [Materi Bab 04](./materi.md) · ➡️ [Bab 05: Lifetime, Smart Pointer & Async](../05-lanjutan-lifetime-smart-pointer-async/materi.md)

</div>
