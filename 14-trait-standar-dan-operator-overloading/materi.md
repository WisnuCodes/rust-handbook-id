[🏠 Daftar Isi](../README.md) · [⬅️ Bab 13](../13-semua-method-koleksi-dan-struktur-data/materi.md) · [📝 Latihan Soal Bab 14](./soal.md)

# 🟡 Bab 14: Standard Library Traits Penting & Operator Overloading

> [!NOTE]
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
    println!("{:?}", k);
}
```

---

## 3. `From` / `Into` dan `TryFrom` / `TryInto`

- Implementasikan **`From<A> for B`** -> otomatis mendapat **`Into<B> for A`**.
- Implementasikan **`TryFrom<A> for B`** -> otomatis mendapat **`TryInto<B> for A`** (`Result`).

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
    println!("{:?} | {:?}", p1, p2);
}
```

---

## 4. `AsRef<T>`, `Deref`, & `Drop` (RAII)

### A. `AsRef<T>`
Membuat fungsi menerima baik `&str`, `&String`, maupun `String` secara fleksibel:
```rust
fn cetak_panjang<S: AsRef<str>>(teks: S) {
    println!("Panjang '{}': {}", teks.as_ref(), teks.as_ref().len());
}
```

### B. `Drop` (Destructor Otomatis)
`drop(&mut self)` otomatis dipanggil saat variabel keluar dari blok `{ ... }`. Untuk membuang variabel lebih awal, panggil fungsi `drop(variabel)`.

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
