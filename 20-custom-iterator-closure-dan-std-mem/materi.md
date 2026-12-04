[🏠 Daftar Isi](../README.md) · [⬅️ Bab 19](../19-type-state-const-generics-serde-dan-cli/materi.md) · [📝 Latihan Soal Bab 20](./soal.md)

# 🟡 Bab 20: Custom `Iterator`, Mengembalikan Closure, & Manipulasi Memori (`std::mem`)

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 19](../19-type-state-const-generics-serde-dan-cli/materi.md)** dengan menggali sisi internal Iterator & Closure dari [Bab 03](../03-koleksi-closure-dan-iterator/materi.md) serta *layout memori* dari [Bab 15](../15-fitur-lanjutan-type-system-dan-unsafe/materi.md). Kamu akan membangun `Iterator`/`FromIterator` sendiri, mengembalikan closure (`impl Fn`/`Box<dyn Fn>`), dan memakai `std::mem::{take, replace, swap}` sebelum mendalami lifetime tingkat lanjut di [Bab 21](../21-lifetime-lanjutan-dan-trait-eq-ord-hash-borrow/materi.md).
>
> **Target Belajar Bab Ini:**
> - Membuat tipe buatan sendiri yang bisa di-loop dengan `for` dan `.collect()` menggunakan **`Iterator`**, **`IntoIterator`**, dan **`FromIterator`**.
> - Mengembalikan closure dari fungsi memakai **`impl Fn`** dan **`Box<dyn Fn>`**, serta membedakannya dengan *function pointer* **`fn()`**.
> - Mengatasi error Borrow Checker di `&mut self` secara bersih menggunakan **`std::mem::take`**, **`replace`**, dan **`swap`**.
> - Memahami ukuran & tata letak struct di RAM (`size_of`, `align_of`, `#[repr(C)]`).

---

## 1. Membuat `Iterator`, `IntoIterator`, & `FromIterator` Sendiri

Di Bab 03 kita sudah sering memakai `.iter()`, `.map()`, dan `.collect()`. Sekarang bagaimana jika kamu membuat `struct` atau koleksi sendiri dan ingin ia mendukung:
1. Semua method iterator (`.map()`, `.filter()`, `.sum()`, dll.) → implementasikan **`Iterator`**!
2. Dipakai langsung di `for item in koleksiku` → implementasikan **`IntoIterator`**!
3. Dibangun lewat `.collect::<Koleksiku>()` → implementasikan **`FromIterator`**!

Hebatnya trait `Iterator` di Rust: kamu **hanya wajib menulis satu method saja (`fn next(&mut self) -> Option<Self::Item>`)**, maka puluhan method lain (`.map()`, `.filter()`, `.take()`, `.zip()`, `.sum()`, dll.) otomatis tersedia gratis!

```rust
// 1. Custom Iterator: Penghitung rentang dengan langkah kustom
struct LangkahRentang {
    saat_ini: i32,
    batas: i32,
    langkah: i32,
}

impl LangkahRentang {
    fn baru(awal: i32, batas: i32, langkah: i32) -> Self {
        Self { saat_ini: awal, batas, langkah }
    }
}

impl Iterator for LangkahRentang {
    type Item = i32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.saat_ini <= self.batas {
            let hasil = self.saat_ini;
            self.saat_ini += self.langkah;
            Some(hasil)
        } else {
            None // Menandakan iterasi selesai
        }
    }
}

// 2. Koleksi buatan sendiri dengan IntoIterator & FromIterator
#[derive(Debug)]
struct KeranjangAngka(Vec<i32>);

impl IntoIterator for KeranjangAngka {
    type Item = i32;
    type IntoIter = std::vec::IntoIter<i32>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl FromIterator<i32> for KeranjangAngka {
    fn from_iter<T: IntoIterator<Item = i32>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

fn main() {
    // Memakai semua method Iterator gratis di struct buatan sendiri!
    let genap_kuadrat: Vec<i32> = LangkahRentang::baru(2, 10, 2)
        .map(|x| x * x)
        .collect();
    println!("Genap kuadrat: {:?}", genap_kuadrat); // [4, 16, 36, 64, 100]

    // Mengumpulkan langsung ke KeranjangAngka lewat FromIterator
    let keranjang: KeranjangAngka = (1..=5).map(|x| x * 10).collect();
    println!("Keranjang: {:?}", keranjang);

    // Loop langsung berkat IntoIterator
    let mut total = 0;
    for angka in keranjang {
        total += angka;
    }
    println!("Total isi keranjang: {total}");
}
```

---

## 2. Mengembalikan Closure & *Function Pointer* (`fn()`)

### A. Mengembalikan Closure dari Fungsi (`impl Fn` vs `Box<dyn Fn>`)
Setiap closure di Rust sebenarnya memiliki **tipe struct anonim unik** yang dibuat compiler — jadi dua closure yang kelihatan identik pun punya tipe berbeda! Karena itu:
- Jika fungsi hanya mengembalikan **1 jenis closure**, gunakan **`-> impl Fn(...) -> ...`**.
- Jika fungsi punya **cabang `if/else` yang mengembalikan closure berbeda**, kamu wajib membungkusnya dengan **`-> Box<dyn Fn(...) -> ...>`** (*trait object*).
- Gunakan kata kunci **`move`** pada closure yang dikembalikan agar variabel yang ditangkap dipindahkan masuk ke closure (tidak menggantung ke stack frame fungsi yang sudah selesai!).

### B. *Function Pointer* (`fn(i32) -> i32`)
Berbeda dengan trait `Fn` (huruf kapital `F`), **`fn(...) -> ...`** (huruf kecil `f`) adalah **tipe data pointer fungsi konkret** berukuran tetap. Closure yang **tidak menangkap variabel luar apa pun** otomatis bisa diubah menjadi `fn(...)`, sehingga bisa disimpan langsung di `struct` tanpa generics atau `Box`!

```rust
// 1. Mengembalikan 1 closure spesifik dengan `impl Fn`
fn buat_pengali(faktor: i32) -> impl Fn(i32) -> i32 {
    move |x| x * faktor // Wajib `move` agar `faktor` ikut berpindah ke closure!
}

// 2. Mengembalikan closure berbeda tergantung kondisi -> pakai Box<dyn Fn>
fn buat_operasi(tambah_mode: bool) -> Box<dyn Fn(i32, i32) -> i32> {
    if tambah_mode {
        Box::new(|a, b| a + b)
    } else {
        Box::new(|a, b| a - b)
    }
}

// 3. Function pointer `fn(i32) -> i32`
fn terapkan_dua_kali(f: fn(i32) -> i32, nilai: i32) -> i32 {
    f(f(nilai))
}

fn main() {
    let kali_3 = buat_pengali(3);
    println!("5 * 3 = {}", kali_3(5));

    let op = buat_operasi(true);
    println!("10 + 4 = {}", op(10, 4));

    // Closure tanpa capture variabel luar otomatis kompatibel dengan `fn(i32) -> i32`!
    println!("Tambah 1 dua kali: {}", terapkan_dua_kali(|x| x + 1, 10));
}
```

---

## 3. Manipulasi Memori Aman (`std::mem`) & Layout Memori

### A. Mengambil Ownership dari `&mut` dengan `std::mem::take` & `replace`
Salah satu error Borrow Checker paling sering dialami pemula: kamu punya `&mut self`, dan ingin **memindahkan ownership** sebuah `String` atau `Vec` keluar dari `self.daftar`, padahal `self` hanya dipinjam (`&mut`) sehingga tidak boleh ditinggalkan kosong (*uninitialized*)!

Solusinya dari modul **`std::mem`**:
- **`std::mem::take(&mut field)`**: mengambil nilai `field` lalu langsung menggantinya dengan `Default::default()` (misal `String::new()` atau `Vec::new()`).
- **`std::mem::replace(&mut field, nilai_baru)`**: mengambil nilai lama dan sekaligus menaruh `nilai_baru` di tempatnya.
- **`std::mem::swap(&mut a, &mut b)`**: menukar isi dua variabel mutabel secara langsung tanpa alokasi tambahan.

```rust
use std::mem;

#[derive(Debug)]
struct AntreanPesan {
    menunggu: Vec<String>,
}

impl AntreanPesan {
    fn kirim_semua(&mut self) -> Vec<String> {
        // Mengambil kepemilikan Vec `menunggu` dan menggantinya dengan Vec kosong []!
        mem::take(&mut self.menunggu)
    }
}

fn main() {
    let mut antrean = AntreanPesan {
        menunggu: vec![String::from("Halo"), String::from("Apa kabar?")],
    };

    let terkirim = antrean.kirim_semua();
    println!("Terkirim: {:?}, Sisa antrean: {:?}", terkirim, antrean.menunggu);

    let mut x = String::from("Lama");
    let lama = mem::replace(&mut x, String::from("Baru"));
    println!("Lama: {lama}, Sekarang: {x}");

    let mut a = 1;
    let mut b = 99;
    mem::swap(&mut a, &mut b);
    println!("Setelah swap -> a: {a}, b: {b}");
}
```

### B. Tata Letak Memori Struct (`size_of`, `align_of`, & `#[repr(C)]`)
Secara default, Rust **bebas mengurutkan ulang field di dalam `struct`** untuk meminimalkan *padding* (ruang kosong demi *alignment* CPU) agar ukuran RAM sekecil mungkin!
- Gunakan **`std::mem::size_of::<T>()`** dan **`align_of::<T>()`** untuk melihat ukuran byte aslinya.
- Jika struct harus dikirim ke bahasa C (FFI) atau protokol biner dengan urutan field **persis seperti yang ditulis**, tambahkan atribut **`#[repr(C)]`**.

```rust
use std::mem::{align_of, size_of};

struct StructRust {
    a: u8,
    b: u64,
    c: u8,
}

#[repr(C)]
struct StructC {
    a: u8,
    b: u64,
    c: u8,
}

fn main() {
    let sr = StructRust { a: 1, b: 2, c: 3 };
    let sc = StructC { a: 1, b: 2, c: 3 };
    // Compiler Rust otomatis mengelompokkan `a` & `c` (1+1 byte) -> total 16 byte!
    println!(
        "StructRust ({}, {}, {}) -> size: {} byte, align: {}",
        sr.a, sr.b, sr.c, size_of::<StructRust>(), align_of::<StructRust>()
    );
    // #[repr(C)] mengunci urutan field persis seperti tertulis -> butuh padding lebih banyak (24 byte)!
    println!(
        "StructC    ({}, {}, {}) -> size: {} byte, align: {}",
        sc.a, sc.b, sc.c, size_of::<StructC>(), align_of::<StructC>()
    );
}
```

---

<div align="center">

⬅️ [Bab 19: Type-State, Const Generics & Ekosistem](../19-type-state-const-generics-serde-dan-cli/materi.md) · [📝 Kerjakan Soal Bab 20](./soal.md) · ➡️ [Bab 21: Lifetime Lanjutan & `Eq`/`Ord`/`Hash`/`Borrow`](../21-lifetime-lanjutan-dan-trait-eq-ord-hash-borrow/materi.md)

</div>
