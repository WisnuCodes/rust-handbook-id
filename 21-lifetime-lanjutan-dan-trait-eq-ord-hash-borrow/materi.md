[🏠 Daftar Isi](../README.md) · [⬅️ Bab 20](../20-custom-iterator-closure-dan-std-mem/materi.md) · [📝 Latihan Soal Bab 21](./soal.md)

# 🔴 Bab 21: Lifetime Lanjutan & Implementasi Manual `Eq`, `Ord`, `Hash`, `Borrow`

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 20](../20-custom-iterator-closure-dan-std-mem/materi.md)** dan memperdalam fondasi Lifetime dari [Bab 05](../05-lanjutan-lifetime-smart-pointer-async/materi.md) serta trait standar dari [Bab 14](../14-trait-standar-dan-operator-overloading/materi.md). Kita membedah 3 aturan elision, HRTB `for<'a>`, implementasi manual `Eq`/`Ord`/`Hash` (`total_cmp`), dan `Borrow<Q>` sebagai fondasi sebelum membangun layanan jaringan & web di [Bab 22](../22-networking-web-api-database-dan-logging/materi.md).
>
> **Target Belajar Bab Ini:**
> - Memahami **3 Aturan *Lifetime Elision*** agar mengerti kapan `'a` wajib atau tidak perlu ditulis.
> - Menguasai **multiple lifetimes (`<'a, 'b>`)**, **lifetime bounds (`'a: 'b`, `T: 'a`)**, dan **Higher-Rank Trait Bounds (`for<'a>`)**.
> - Mengimplementasikan manual `PartialEq`/`Eq`, `PartialOrd`/`Ord` (termasuk trik mengurutkan `f64`), `Hash`, dan memahami cara kerja **`Borrow<Q>`**.

---

## 1. Tiga Aturan *Lifetime Elision* & Lifetime Lanjutan

Kenapa `fn kata_pertama(s: &str) -> &str` tidak perlu ditulis `fn kata_pertama<'a>(s: &'a str) -> &'a str`? Karena compiler menerapkan **3 Aturan *Lifetime Elision*** secara berurutan:
1. Setiap parameter referensi mendapat lifetime berbeda secara otomatis (`fn foo(x: &str, y: &str)` → `fn foo<'a, 'b>(x: &'a str, y: &'b str)`).
2. Jika hanya ada **tepat 1 lifetime input**, lifetime itu otomatis diberikan ke semua referensi output.
3. Jika ada **`&self`** atau **`&mut self`** pada method, lifetime `self` otomatis diberikan ke semua referensi output.

Baru ketika ketiga aturan ini belum cukup menentukan umur output (misalnya menerima 2 referensi `&str` tanpa `&self`), barulah kamu wajib menulis `'a` secara manual!

### A. Multiple Lifetimes (`<'a, 'b>`) & Lifetime Subtyping (`'a: 'b`)
- Kadang dua field atau dua parameter punya umur **yang sengaja berbeda** (misal `teks_panjang` hidup lama `'a`, sementara `delimiter` hanya sementara `'b`), jadi jangan dipaksa memakai 1 `'a` yang sama!
- **`'a: 'b`** dibaca: *"`'a` hidup setidaknya selama `'b`"* (*outlives*).

### B. Higher-Rank Trait Bounds (`for<'a>`)
Ketika sebuah fungsi menerima closure atau trait yang harus bekerja untuk **sembarang lifetime `'a` yang berumur pendek di setiap panggilan**, gunakan sintaks `for<'a> Fn(&'a str) -> &'a str`.

```rust
// Multiple lifetimes: output hanya terikat pada `sumber` ('a), bukan `pemisah` ('b)!
fn potong_depan<'a, 'b>(sumber: &'a str, pemisah: &'b str) -> &'a str {
    match sumber.split_once(pemisah) {
        Some((depan, _)) => depan,
        None => sumber,
    }
}

// Higher-Rank Trait Bound (HRTB): `f` sanggup menerima &str dengan lifetime apa pun!
fn proses_teks_lokal<F>(f: F) -> usize
where
    F: for<'a> Fn(&'a str) -> &'a str,
{
    let lokal = String::from("  belajar rust  ");
    let hasil = f(&lokal);
    hasil.len()
}

fn main() {
    let kalimat = String::from("satu|dua|tiga");
    let bagian_depan;
    {
        let sep = String::from("|");
        // `sep` mati setelah blok ini, tapi `bagian_depan` tetap valid karena terikat ke `kalimat`!
        bagian_depan = potong_depan(&kalimat, &sep);
    }
    println!("Depan: {bagian_depan}");

    let panjang = proses_teks_lokal(|s| s.trim());
    println!("Panjang setelah trim: {panjang}");
}
```

---

## 2. Implementasi Manual `PartialEq`, `Eq`, `Ord`, & `Hash`

`#[derive(PartialEq, Eq, Ord, Hash)]` hanya memeriksa seluruh field apa adanya. Kadang kita perlu perilaku khusus:
1. **Kesetaraan & Hash *Case-Insensitive*:** `"Rust"` dan `"rust"` dianggap sama sebagai key `HashMap`. Aturan wajib: **jika `a == b`, maka `hash(a)` WAJIB sama dengan `hash(b)`!**
2. **Mengurutkan `f64` (`PartialOrd` vs `Ord`):** tipe float `f64` di Rust **tidak** mengimplementasikan `Eq` dan `Ord` karena adanya nilai `NaN` (`NaN != NaN`). Jika ingin menaruh skor desimal ke `BTreeSet` atau `.sort()`, bungkus dalam *Newtype* dan gunakan `f64::total_cmp`!

```rust
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap};
use std::hash::{Hash, Hasher};

// 1. Key HashMap Case-Insensitive
#[derive(Debug)]
struct KeyKecil(String);

impl PartialEq for KeyKecil {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}
impl Eq for KeyKecil {}

impl Hash for KeyKecil {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // Wajib di-lowercase saat hashing agar konsisten dengan PartialEq!
        for b in self.0.bytes() {
            b.to_ascii_lowercase().hash(state);
        }
    }
}

// 2. Wrapper f64 agar bisa masuk BTreeSet / di-.sort()
#[derive(Debug, Copy, Clone)]
struct Skor(f64);

impl PartialEq for Skor {
    fn eq(&self, other: &Self) -> bool {
        self.0.total_cmp(&other.0) == Ordering::Equal
    }
}
impl Eq for Skor {}

impl PartialOrd for Skor {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Skor {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

fn main() {
    let mut nilai_user = HashMap::new();
    nilai_user.insert(KeyKecil(String::from("Budi")), 95);
    println!("Cari 'budi': {:?}", nilai_user.get(&KeyKecil(String::from("budi")))); // Some(95)

    let mut peringkat = BTreeSet::new();
    peringkat.insert(Skor(88.5));
    peringkat.insert(Skor(92.3));
    peringkat.insert(Skor(75.0));
    println!("Terurut: {:?}", peringkat);
}
```

---

## 3. Rahasia `Borrow<Q>` (`HashMap::get("teks")` Tanpa Alokasi `String`!)

Pernah heran kenapa `map: HashMap<String, i32>` bisa dipanggil dengan `map.get("Apel")` (bertipe `&str`) tanpa harus menulis `map.get(&"Apel".to_string())`?

Rahasianya adalah trait **`std::borrow::Borrow<Q>`**:
- `String` mengimplementasikan `Borrow<str>`, dan `Vec<T>` mengimplementasikan `Borrow<[T]>`.
- Syarat kontrak `Borrow<Q>`: hasil `Hash`, `Eq`, dan `Ord` dari bentuk pinjaman `Q` (`&str`) **harus identik** dengan bentuk pemiliknya `K` (`String`)!
- Berbeda dengan `AsRef<T>` yang fokus ke konversi referensi umum, `Borrow<T>` khusus dipakai untuk **pencarian di koleksi (`HashMap`, `BTreeMap`, `HashSet`)** tanpa alokasi memori baru.

```rust
use std::borrow::Borrow;
use std::collections::HashMap;

#[derive(Debug, PartialEq, Eq, Hash)]
struct NamaUser(String);

// Izinkan pencarian HashMap<NamaUser, _> langsung memakai &str!
impl Borrow<str> for NamaUser {
    fn borrow(&self) -> &str {
        &self.0
    }
}

fn main() {
    let mut role = HashMap::new();
    role.insert(NamaUser(String::from("admin")), "Superuser");
    role.insert(NamaUser(String::from("andi")), "Editor");

    // Lookup langsung dengan &str tanpa membuat NamaUser(String::from("admin"))!
    println!("Role admin: {:?}", role.get("admin"));
}
```

---

<div align="center">

⬅️ [Bab 20: Custom Iterator, Closure & `std::mem`](../20-custom-iterator-closure-dan-std-mem/materi.md) · [📝 Kerjakan Soal Bab 21](./soal.md) · ➡️ [Bab 22: Networking, Web API, Database & Tracing](../22-networking-web-api-database-dan-logging/materi.md)

</div>
