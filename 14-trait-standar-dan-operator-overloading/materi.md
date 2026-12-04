[🏠 Daftar Isi](../README.md) · [⬅️ Bab 13](../13-semua-method-koleksi-dan-struktur-data/materi.md) · [📝 Latihan Soal Bab 14](./soal.md)

# 🟡 Bab 14: Standard Library Traits Penting & Operator Overloading

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 13 (Struktur Data Koleksi)](../13-semua-method-koleksi-dan-struktur-data/materi.md)** sekaligus memperdalam konsep `Trait` dari [Bab 04](../04-error-handling-generics-dan-trait/materi.md). Di sini kita mempelajari trait standar (`Default`, `From`/`TryFrom`, `AsRef`, `Deref`, `Drop`) dan *operator overloading* `std::ops`, yang menjadi landasan menuju type system lanjutan di [Bab 15](../15-fitur-lanjutan-type-system-dan-unsafe/materi.md).
>
> **Target Belajar Bab Ini:**
> - Memahami peran trait inti *standard library* (`Default`, `From`/`Into`, `TryFrom`/`TryInto`, `AsRef`, `Deref`, `Drop`).
> - Mengerti konsep **RAII** (*Resource Acquisition Is Initialization*) lewat trait `Drop`.
> - Mengaktifkan operator `+`, `-`, `*`, `+=`, `[]` pada `struct` buatan sendiri lewat `std::ops`.

---

## 1. Peta Lengkap Trait Standar di Rust

| Trait | Kegunaan Utama | Bisa `#[derive]`? |
| :--- | :--- | :---: |
| `Debug` | Format debug `{:?}` dan `{:#?}` | ✅ Ya |
| `Display` | Format tampilan user `{}` (`std::fmt::Display`) | ❌ Manual |
| `Clone` | Duplikasi eksplisit via `.clone()` | ✅ Ya |
| `Copy` | Salinan bitwise otomatis di Stack (butuh `Clone`) | ✅ Ya |
| `PartialEq` / `Eq` | Perbandingan `==` dan `!=` | ✅ Ya |
| `PartialOrd` / `Ord` | Perbandingan `<`, `<=`, `>`, `>=` & `.sort()` | ✅ Ya |
| `Hash` | Wajib untuk key `HashMap` / elemen `HashSet` | ✅ Ya |
| `Default` | Nilai bawaan via `T::default()` | ✅ Ya |
| `From<T>` / `Into<U>` | Konversi tipe yang **selalu berhasil** | ❌ Manual |
| `TryFrom<T>` / `TryInto<U>` | Konversi tipe yang **bisa gagal** (`Result`) | ❌ Manual |
| `AsRef<T>` | Meminjam sebagai `&T` secara fleksibel | ❌ Manual |
| `Deref` / `DerefMut` | Perilaku pointer `*x` dan *Deref Coercion* | ❌ Manual |
| `Drop` | Pembersihan otomatis saat keluar *scope* (RAII) | ❌ Manual |

---

## 2. `Default` & Struct Update Syntax (`..Default::default()`)

Trait `Default` memberi **nilai bawaan yang aman** untuk setiap field (`0` untuk angka, `false` untuk `bool`, `""` untuk `String`, `Vec::new()` untuk `Vec`). Sangat berguna saat sebuah `struct` konfigurasi punya banyak field opsional: kamu cukup isi field yang ingin diubah, lalu sisanya otomatis diisi lewat `..Default::default()`.

```rust
#[derive(Debug, Default)]
struct KonfigServer {
    host: String,
    port: u16,
    tls: bool,
}

fn main() {
    let k = KonfigServer {
        port: 8080,
        ..Default::default() // host = "", tls = false
    };
    println!("Host: '{}', Port: {}, TLS: {}", k.host, k.port, k.tls);
}
```

---

## 3. `From` / `Into` dan `TryFrom` / `TryInto`

Rust punya pasangan trait konversi standar agar konversi antar tipe seragam di seluruh ekosistem:
- **`From<A> for B`** (konversi yang **pasti berhasil**, misal `u8` -> `u32`, atau `&str` -> `String`): cukup implementasikan `From`, maka kamu **otomatis mendapat `Into`** secara gratis!
- **`TryFrom<A> for B`** (konversi yang **bisa gagal**, misalnya `i32` -> `Persentase(0..=100)` karena angka bisa di luar rentang): kembalikan `Result<Self, Self::Error>`, maka **`TryInto`** otomatis tersedia.

```rust
use std::convert::TryFrom;

#[derive(Debug)]
struct Persentase(u8);

impl TryFrom<i32> for Persentase {
    type Error = String;

    fn try_from(nilai: i32) -> Result<Self, Self::Error> {
        if (0..=100).contains(&nilai) {
            Ok(Persentase(nilai as u8))
        } else {
            Err(format!("{nilai} di luar rentang 0..=100"))
        }
    }
}

fn main() {
    let p1 = Persentase::try_from(85);
    let p2: Result<Persentase, _> = 150.try_into();
    if let Ok(Persentase(nilai)) = &p1 {
        println!("Persentase valid: {nilai}%");
    }
    println!("{:?} | {:?}", p1, p2);
}
```

---

## 4. `AsRef<T>`, `Deref`, & `Drop` (RAII)

### A. `AsRef<T>`
Kalau kamu menulis parameter `teks: &String`, pemanggil yang punya `"halo"` (`&str`) tidak bisa langsung masuk. Kalau menulis `teks: &str`, pemanggil yang punya `String` milik sendiri harus meminjam `&`. Dengan **`S: AsRef<str>`**, fungsi fleksibel menerima `&str`, `&String`, maupun `String` yang dipindahkan sekaligus!
```rust
fn cetak_panjang<S: AsRef<str>>(teks: S) {
    println!("Panjang '{}': {}", teks.as_ref(), teks.as_ref().len());
}

fn main() {
    cetak_panjang("halo");                // &str
    cetak_panjang(String::from("rust"));  // String
}
```

### B. `Drop` (Destructor Otomatis / Konsep RAII)
Di Rust, manajemen resource (memori, file terbuka, koneksi database, gembok `Mutex`) memakai pola **RAII**: resource dibersihkan otomatis di method `drop(&mut self)` tepat saat variabel keluar dari blok `{ ... }` — jadi kamu tidak akan lupa menutup file atau melepas gembok.

Catatan penting: kamu **tidak boleh** memanggil `s1.drop()` secara manual (agar tidak terjadi pembersihan ganda saat akhir blok). Jika ingin membuang variabel lebih awal, panggil fungsi bebas **`drop(s1)`** yang mengambil *ownership* `s1` lalu langsung menghancurkannya di situ!

```rust
struct SesiKoneksi { id: u32 }

impl Drop for SesiKoneksi {
    fn drop(&mut self) {
        println!("Menutup koneksi #{} secara otomatis...", self.id);
    }
}

fn main() {
    let s1 = SesiKoneksi { id: 1 };
    let _s2 = SesiKoneksi { id: 2 };
    drop(s1); // Dipaksa tutup lebih awal sebelum akhir main()
    println!("Akhir main()");
}
```

---

## 5. Operator Overloading (`std::ops`)

Di Rust, operator seperti `+`, `-`, `*`, `+=`, atau `[]` sebenarnya hanyalah sintaks manis (*syntactic sugar*) untuk pemanggilan trait di modul **`std::ops`**! Dengan mengimplementasikan trait `Add` untuk `struct Vektor2D`, kamu bisa langsung menulis `a + b` layaknya angka biasa.

| Operator | Trait di `std::ops` |
| :---: | :--- |
| `a + b` / `a - b` / `a * b` / `a / b` | `Add` / `Sub` / `Mul` / `Div` |
| `a += b` | `AddAssign` |
| `-a` | `Neg` |
| `a[i]` | `Index` / `IndexMut` |

```rust
use std::ops::{Add, AddAssign};

#[derive(Debug, Copy, Clone, PartialEq)]
struct Vektor2D { x: f64, y: f64 }

impl Add for Vektor2D {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self { x: self.x + other.x, y: self.y + other.y }
    }
}

impl AddAssign for Vektor2D {
    fn add_assign(&mut self, other: Self) {
        self.x += other.x;
        self.y += other.y;
    }
}

fn main() {
    let mut a = Vektor2D { x: 1.0, y: 2.0 };
    let b = Vektor2D { x: 3.0, y: 4.0 };
    let c = a + b;
    a += b;
    println!("c = {:?}, a = {:?}", c, a);
}
```

---

<div align="center">

⬅️ [Bab 13: Semua Method Koleksi](../13-semua-method-koleksi-dan-struktur-data/materi.md) · [📝 Kerjakan Soal Bab 14](./soal.md) · ➡️ [Bab 15: Type System Lanjutan & `unsafe`](../15-fitur-lanjutan-type-system-dan-unsafe/materi.md)

</div>
