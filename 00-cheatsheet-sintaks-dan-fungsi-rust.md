[🏠 Daftar Isi](./README.md) · [📘 Bab 01: Dasar & Sintaks](./01-dasar-dan-sintaks/materi.md) · [📘 Bab 03: Semua Fungsi Iterator](./03-koleksi-closure-dan-iterator/materi.md)

# 📌 Bab 00: Cheatsheet Lengkap Sintaks & Fungsi Penting Rust

Panduan referensi cepat ini dirancang untuk dibuka kapan saja saat kamu sedang ngoding atau mengerjakan latihan soal. Semua sintaks inti dan method *standard library* Rust dirangkum dengan contoh ringkas yang langsung bisa dicoba.

> [!IMPORTANT]
> **Aturan Emas Iterator di Rust:**
> Method seperti `.find()`, `.filter()`, dan `.map()` tidak dipanggil langsung di `Vec` atau array, melainkan pada **Iterator**. Gunakan:
> - `.iter()` -> meminjam elemen (`&T`) — data asli tetap utuh.
> - `.iter_mut()` -> meminjam untuk diubah (`&mut T`).
> - `.into_iter()` -> mengambil alih *ownership* (`T`).

---

## 1. Sintaks Inti Sehari-hari

| Kategori | Sintaks Rust | Penjelasan Singkat |
| :--- | :--- | :--- |
| **Variabel tetap** | `let x = 10;` | Tidak bisa diubah nilainya (*immutable*) |
| **Variabel ubah** | `let mut y = 10; y = 20;` | Wajib memakai `mut` agar bisa diubah |
| **Konstanta** | `const MAX: i32 = 100;` | Tipe data wajib ditulis eksplisit |
| **Shadowing** | `let x = "5"; let x = 5;` | Mendeklarasikan ulang nama variabel (boleh beda tipe) |
| **String Slice** | `let s: &str = "halo";` | Teks pinjaman (ukuran tetap, sangat ringan) |
| **Owned String** | `let mut s = String::from("halo");` | Disimpan di Heap, bisa ditambah/diubah |
| **Format Teks** | `format!("Halo {nama}")` | Membentuk `String` baru tanpa memindahkan *ownership* |
| **Cetak Layar** | `println!("{x}")` / `println!("{:?}", v)` | `{}` untuk `Display`, `{:?}` untuk `Debug`, `{:#?}` rapi |
| **Fungsi** | `fn tambah(a: i32, b: i32) -> i32 { a + b }` | Baris terakhir tanpa `;` otomatis di-return |
| **Closure** | `\|x\| x * 2` | Fungsi anonim dengan parameter di antara `\|...\|` |
| **Opsional (`Option`)** | `Some(nilai)` / `None` | Menggantikan konsep nilai kosong secara aman |
| **Fallback `Option`** | `opt.unwrap_or(0)` | Pakai `0` jika `opt` bernilai `None` |
| **Propagasi (`?`)** | `let v = parse()?;` | Langsung return `Err` atau `None` jika ekspresi gagal |
| **Pattern Matching** | `match x { 1 => ..., _ => ... }` | Wajib menangani seluruh kemungkinan nilai |
| **Koleksi Dinamis** | `let v = vec![1, 2, 3];` | `Vec<T>` untuk daftar dinamis di Heap |
| **Key-Value** | `HashMap<K, V>` / `BTreeMap<K, V>` | `HashMap` cepat O(1), `BTreeMap` otomatis terurut |

### Daftar Lengkap Tipe Data di Rust
| Kelompok | Daftar Tipe | Keterangan Singkat |
| :--- | :--- | :--- |
| **Integer Bertanda** | `i8`, `i16`, `i32` *(default)*, `i64`, `i128`, `isize` | Bilangan bulat negatif & positif |
| **Integer Tak Bertanda** | `u8`, `u16`, `u32`, `u64`, `u128`, `usize` | Bilangan bulat `>= 0` (`usize` untuk indeks & `.len()`) |
| **Desimal (Float)** | `f32`, `f64` *(default)* | Bilangan desimal standar IEEE-754 |
| **Logika & Karakter** | `bool`, `char`, `()` *(unit)* | `true`/`false`, 1 huruf Unicode (4 byte), nilai kosong 0 byte |
| **Compound** | `(A, B)` *(Tuple)*, `[T; N]` *(Array)*, `&[T]` *(Slice)* | Gabungan tipe beda, daftar panjang tetap, irisan referensi |
| **Teks** | `&str`, `String` | String slice pinjaman vs string dinamis milik sendiri di Heap |
| **Koleksi Standar** | `Vec<T>`, `VecDeque<T>`, `HashMap<K, V>`, `BTreeMap<K, V>`, `HashSet<T>`, `BTreeSet<T>`, `BinaryHeap<T>` | Seluruh koleksi dinamis di `std::collections` |
| **Kustom & Error** | `struct`, `enum`, `Option<T>`, `Result<T, E>` | Struktur data buatan sendiri & penanganan kondisi kosong/gagal |
| **Pointer & Khusus** | `&T`, `&mut T`, `Box<T>`, `Rc<T>`, `Arc<T>`, `RefCell<T>`, `Mutex<T>`, `Cow<'a, B>`, `fn()`, `*const T`, `!` | Referensi, Smart Pointers, Function/Raw Pointer, & Never Type |

*(Penjelasan rentang angka, ukuran byte, casting `as`, dan contoh tiap tipe dibahas tuntas di [Bab 01](./01-dasar-dan-sintaks/materi.md#3-semua-tipe-data-di-rust-penjelasan-lengkap--detail).)*

---

## 2. Contoh Cepat Fungsi Pengolahan Data & Iterator

```mermaid
flowchart LR
    V["Vec / Slice\n[1, 2, 3, 4]"] -->|".iter()"| IT["Iterator\n(Lazy)"]
    IT -->|".filter(...)"| F["Saring Elemen"]
    F -->|".map(...)"| M["Ubah Bentuk"]
    M -->|".collect() / .find() / .fold()"| OUT["Hasil Akhir"]
```

### A. Pencarian & Pengecekan (`find`, `position`, `rfind`, `any`, `all`, `contains`)
```rust
fn main() {
    let angka = vec![3, 7, 12, 5, 20];

    // 1. Cari elemen pertama yang cocok -> Option<&i32>
    let ketemu = angka.iter().find(|&&x| x > 10);       // Some(&12)

    // 2. Cari indeks pertama yang cocok -> Option<usize>
    let indeks = angka.iter().position(|&x| x > 10);    // Some(2)

    // 3. Cari elemen yang cocok dari belakang -> Option<&i32>
    let dari_belakang = angka.iter().rfind(|&&x| x > 10); // Some(&20)

    // 4. Cek boolean (any = minimal 1 cocok, all = semua harus cocok)
    let ada_besar = angka.iter().any(|&x| x > 15);      // true
    let semua_positif = angka.iter().all(|&x| x > 0);   // true

    // 5. Cek keberadaan nilai spesifik pada slice/Vec
    let ada_12 = angka.contains(&12);                   // true

    println!("{ketemu:?} | {indeks:?} | {dari_belakang:?} | {ada_besar} | {semua_positif} | {ada_12}");
}
```

### B. Transformasi, Penyaringan, & Agregasi (`filter`, `map`, `filter_map`, `fold`, `sum`)
```rust
fn main() {
    // 1. filter + map + collect
    let angka = [1, 2, 3, 4, 5, 6];
    let genap_kali_10: Vec<i32> = angka
        .iter()
        .copied()
        .filter(|&x| x % 2 == 0)
        .map(|x| x * 10)
        .collect(); // [20, 40, 60]

    // 2. filter_map: saring sekaligus ubah nilai yang menghasilkan Option
    let mentah = ["10", "rusak", "25", "abc"];
    let valid: Vec<i32> = mentah
        .iter()
        .filter_map(|s| s.parse::<i32>().ok())
        .collect(); // [10, 25]

    // 3. fold (reduksi dengan nilai awal) & sum
    let total_fold = valid.iter().fold(0, |acc, &x| acc + x); // 35
    let total_sum: i32 = valid.iter().sum();                  // 35

    println!("{genap_kali_10:?} | {valid:?} | {total_fold} | {total_sum}");
}
```

### C. Pengelompokan, Pengurutan, Pemotongan, & Unik
```rust
use std::collections::{HashMap, HashSet};

fn main() {
    // 1. chunks (potong per N) & windows (geser per N)
    let data = [1, 2, 3, 4, 5];
    let potongan: Vec<&[i32]> = data.chunks(2).collect();  // [[1,2], [3,4], [5]]
    let jendela: Vec<&[i32]> = data.windows(3).collect();  // [[1,2,3], [2,3,4], [3,4,5]]

    // 2. Hapus duplikat sambil menjaga urutan asli dengan HashSet
    let duplikat = vec![3, 1, 2, 1, 3, 4];
    let mut terlihat = HashSet::new();
    let unik: Vec<i32> = duplikat
        .into_iter()
        .filter(|x| terlihat.insert(*x))
        .collect(); // [3, 1, 2, 4]

    // 3. Kelompokkan data & hitung frekuensi dengan HashMap::entry
    let buah = ["apel", "anggur", "jeruk", "alpukat"];
    let mut grup: HashMap<char, Vec<&str>> = HashMap::new();
    for b in buah {
        if let Some(huruf) = b.chars().next() {
            grup.entry(huruf).or_default().push(b);
        }
    }

    println!("{potongan:?} | {jendela:?} | {unik:?} | {grup:?}");
}
```

---

## 3. Memahami `&`, `*`, `.copied()`, `.cloned()`, dan `::<>`

> [!NOTE]
> Bagian ini sering membuat pemula bingung saat membaca error compiler pada rantai iterator:
> 1. **Kenapa `|&&x|` di `.find()`?** Karena `.iter()` meminjam elemen (`&T`), dan `.find()` meminjam item dari iterator (`&&T`). Kamu bisa pakai `|&&x|` atau tambahkan `.copied()` di depan (`angka.iter().copied().find(|&x| x > 10)`).
> 2. **`.copied()` vs `.cloned()`:** Pakai `.copied()` untuk tipe ringan (`i32`, `f64`, `bool`, `char`), dan pakai `.cloned()` untuk tipe di Heap (`String`, `Vec`, `struct`).
> 3. **Turbofish `::<>`:** Karena `.collect()` bisa menghasilkan `Vec`, `HashSet`, `HashMap`, `String`, bahkan `Result`, tulis target tipenya di variabel (`let v: Vec<_> = ...`) atau langsung di method (`...collect::<Vec<_>>()`).

---

## 4. Peta Cepat Seluruh Method `Iterator` (`std::iter`)

| Kategori | Daftar Method Lengkap |
| :--- | :--- |
| **Generator (`std::iter`)** | `iter::once()`, `iter::empty()`, `iter::repeat()`, `iter::repeat_with()`, `iter::successors()`, `iter::from_fn()` |
| **Adapters — Transformasi** | `.map()`, `.filter()`, `.filter_map()`, `.flat_map()`, `.flatten()`, `.map_while()`, `.scan()`, `.copied()`, `.cloned()` |
| **Adapters — Urutan & Kontrol** | `.enumerate()`, `.zip()`, `.chain()`, `.cycle()`, `.step_by()`, `.rev()`, `.take()`, `.take_while()`, `.skip()`, `.skip_while()`, `.peekable()`, `.inspect()`, `.fuse()`, `.by_ref()` |
| **Consumers — Pencarian** | `.next()`, `.next_back()`, `.nth()`, `.last()`, `.find()`, `.rfind()`, `.find_map()`, `.position()`, `.rposition()`, `.any()`, `.all()` |
| **Consumers — Agregasi** | `.collect()`, `.count()`, `.sum()`, `.product()`, `.fold()`, `.rfold()`, `.try_fold()`, `.reduce()`, `.min()`, `.max()`, `.min_by()`, `.max_by()`, `.min_by_key()`, `.max_by_key()`, `.partition()`, `.unzip()`, `.for_each()`, `.try_for_each()` |
| **Consumers — Perbandingan** | `.eq()`, `.ne()`, `.cmp()`, `.lt()`, `.le()`, `.gt()`, `.ge()` |
| **Slice Helpers (`&[T]`)** | `.chunks()`, `.chunks_exact()`, `.rchunks()`, `.windows()`, `.split()`, `.splitn()`, `.contains()`, `.sort()`, `.sort_by()`, `.sort_by_key()`, `.sort_unstable()`, `.binary_search()` |

---

<div align="center">

⬅️ [Kembali ke Daftar Isi](./README.md) · ➡️ [Mulai Bab 01: Dasar & Sintaks](./01-dasar-dan-sintaks/materi.md)

</div>
