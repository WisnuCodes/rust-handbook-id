[🏠 Daftar Isi](../README.md) · [⬅️ Bab 24](../24-proc-macro-build-script-no-std-dan-wasm/materi.md) · [📝 Latihan Soal Bab 25](./soal.md)

# 🔴 Bab 25: `Send`/`Sync`, Paralelisme Data (`rayon`), Sealed Trait, GATs & Variance

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 24](../24-proc-macro-build-script-no-std-dan-wasm/materi.md)** sekaligus memperdalam topik Concurrency dari [Bab 18](../18-concurrency-lanjutan-dan-async-praktis/materi.md) dan Trait/Lifetime dari [Bab 16](../16-trait-lanjutan-deref-dan-arsitektur-modul/materi.md) & [Bab 21](../21-lifetime-lanjutan-dan-trait-eq-ord-hash-borrow/materi.md). Kamu akan menguasai jaminan keamanan thread **`Send`/`Sync`**, paralelisme data **`rayon`**, **Sealed Trait**, **GATs**, & **Variance** sebelum menyelami `unsafe` tingkat lanjut di [Bab 26](../26-unsafe-lanjutan-maybeuninit-unsafecell-dan-miri/materi.md).
>
> **Target Belajar Bab Ini:**
> - Memahami cara compiler menjamin keamanan thread lewat marker trait **`Send`** dan **`Sync`**.
> - Mengubah pemrosesan data besar menjadi paralel multi-core dalam 1 baris memakai **`rayon`**.
> - Menguasai teknik trait tingkat lanjut: **Sealed Trait Pattern**, **GATs (*Generic Associated Types*)**, dan konsep **Variance**.

---

## 1. Memahami Marker Trait `Send` dan `Sync`

Bagaimana Rust tahu `Arc<Mutex<T>>` aman dibawa ke thread lain, sedangkan `Rc<RefCell<T>>` harus ditolak saat kompilasi? Jawabannya adalah dua **auto-trait** (marker trait tanpa method) berikut:

- **`Send`:** suatu tipe aman untuk **dipindahkan kepemilikannya (*move*)** ke thread lain.
- **`Sync`:** suatu tipe aman untuk **dibagikan referensinya (`&T`)** ke banyak thread sekaligus. *(Secara definisi: `T` adalah `Sync` jika dan hanya jika `&T` adalah `Send`.)*

| Tipe | `Send`? | `Sync`? | Alasannya |
| :--- | :---: | :---: | :--- |
| `i32`, `String`, `Vec<T>`, `Box<T>` | ✅ | ✅ | Tidak punya shared mutable state tersembunyi |
| `Rc<T>` | ❌ | ❌ | Penghitung referensinya tidak atomik (bisa *data race*!) |
| `RefCell<T>`, `Cell<T>` | ✅ | ❌ | Boleh dipindah ke 1 thread lain, tapi tidak aman diakses `&RefCell` dari banyak thread |
| `Arc<T>` *(jika `T: Send + Sync`)* | ✅ | ✅ | Penghitung referensi atomik |
| `Mutex<T>` *(jika `T: Send`)* | ✅ | ✅ | Melindungi akses mutabel dengan gembok OS/atomik |
| `MutexGuard<'_, T>` | ❌ | tergantung `T` | Gembok harus dibuka di thread yang sama yang menguncinya |
| `*const T` / `*mut T` | ❌ | ❌ | Raw pointer tidak punya jaminan keamanan otomatis |

Kamu bisa mengecek sifat `Send` / `Sync` suatu tipe saat kompilasi dengan fungsi bantu kosong:

```rust
use std::rc::Rc;
use std::sync::{Arc, Mutex};

fn pastikan_send_sync<T: Send + Sync>(_val: &T) {}

fn main() {
    let aman = Arc::new(Mutex::new(10));
    pastikan_send_sync(&aman); // ✅ Lolos compile!

    let satu_thread = Rc::new(10);
    // pastikan_send_sync(&satu_thread); // ❌ ERROR compile: `Rc<i32>` cannot be sent/shared safely
    println!("Aman: {:?}, Lokal: {}", aman.lock().unwrap(), satu_thread);
}
```

> [!WARNING]
> **Kapan `unsafe impl Send` / `Sync` Dipakai?**
> Kamu hampir tidak pernah perlu menulis `impl Send` atau `impl Sync` secara manual karena compiler otomatis menurunkannya jika semua field struct-mu aman. Mengimplementasikan `unsafe impl Send/Sync` hanya dilakukan saat membungkus *raw pointer* / FFI C, dan kamu wajib membuktikan sendiri keamanannya.

---

## 2. Paralelisme Data Cepat dengan `rayon`

Jika `tokio` (Bab 18 & 23) cocok untuk tugas **I/O** (jaringan, DB), maka **`rayon`** adalah rajanya tugas **CPU-bound** (pengolahan jutaan angka, gambar, parsing paralel). Cukup ganti `.iter()` menjadi **`.par_iter()`**, dan `rayon` otomatis membagi pekerjaan ke seluruh core CPU menggunakan *work-stealing thread pool*!

> [!NOTE]
> Memerlukan `rayon = "1"` di `Cargo.toml` sehingga blok di bawah memakai penanda `rust,ignore`.

```rust,ignore
use rayon::prelude::*;

fn main() {
    let angka: Vec<u64> = (1..=1_000_000).collect();

    // Cukup ubah .iter() -> .par_iter(), langsung berjalan paralel di semua core CPU!
    let total_kuadrat: u64 = angka
        .par_iter()
        .filter(|&&x| x % 2 == 0)
        .map(|&x| x * x)
        .sum();

    println!("Total kuadrat genap: {total_kuadrat}");
}
```

*(Untuk struktur data konkuren tanpa mengunci seluruh map seperti `Mutex<HashMap>`, ekosistem sering memakai **`dashmap`** untuk `HashMap` paralel atau **`crossbeam`** untuk channel MPMC berkinerja tinggi.)*

---

## 3. Sealed Trait Pattern (Mengunci Trait dari Implementasi Luar)

Kadang sebagai pembuat *library*, kamu ingin trait `FormatEkspor` bersifat `pub` agar pengguna bisa memakainya sebagai *trait bound*, tetapi kamu **melarang pengguna membuat implementasi baru** untuk trait tersebut (supaya kamu bebas menambah method tanpa memecah kompatibilitas).

Trik standar di Rust adalah **Sealed Trait Pattern**: jadikan sebuah trait `private` di submodul tertutup sebagai *supertrait*!

```rust
mod internal {
    pub trait Sealed {}
    impl Sealed for super::FormatJson {}
    impl Sealed for super::FormatCsv {}
}

// Trait ini `pub`, tapi karena mewajibkan `internal::Sealed` yang private,
// crate luar TIDAK BISA mengimplementasikan `FormatEkspor` pada tipe mereka sendiri!
pub trait FormatEkspor: internal::Sealed {
    fn ekstensi(&self) -> &'static str;
}

pub struct FormatJson;
pub struct FormatCsv;

impl FormatEkspor for FormatJson {
    fn ekstensi(&self) -> &'static str { "json" }
}

impl FormatEkspor for FormatCsv {
    fn ekstensi(&self) -> &'static str { "csv" }
}

fn nama_file<F: FormatEkspor>(dasar: &str, format: &F) -> String {
    format!("{dasar}.{}", format.ekstensi())
}

fn main() {
    println!("{}", nama_file("laporan", &FormatJson));
    println!("{}", nama_file("laporan", &FormatCsv));
}
```

---

## 4. Generic Associated Types (GATs) & Sekilas Variance

### A. Generic Associated Types (GATs)
Pada `Iterator` biasa, `type Item;` tidak bisa meminjam `&mut self` (karena signature `next(&mut self) -> Option<Self::Item>` tidak punya lifetime yang terikat ke `&mut self`). Dengan **GATs**, associated type boleh memiliki parameter lifetime atau generic sendiri: `type Item<'a> where Self: 'a;`! Ini memungkinkan pola **Lending Iterator** (iterator yang meminjam buffer internalnya sendiri).

```rust
trait LendingBaca {
    type Item<'a> where Self: 'a;
    fn baca_berikutnya<'a>(&'a mut self) -> Option<Self::Item<'a>>;
}

struct JendelaTeks {
    teks: String,
    pos: usize,
}

impl LendingBaca for JendelaTeks {
    type Item<'a> = &'a str where Self: 'a;

    fn baca_berikutnya<'a>(&'a mut self) -> Option<Self::Item<'a>> {
        if self.pos >= self.teks.len() {
            return None;
        }
        let sisa = &self.teks[self.pos..];
        let langkah = sisa.chars().next()?.len_utf8();
        let potongan = &self.teks[self.pos..self.pos + langkah];
        self.pos += langkah;
        Some(potongan)
    }
}

fn main() {
    let mut j = JendelaTeks { teks: String::from("RST"), pos: 0 };
    while let Some(c) = j.baca_berikutnya() {
        println!("Karakter: {c}");
    }
}
```

### B. Memahami *Variance* (Kenapa `&'a mut T` Lebih Ketat dari `&'a T`)
- **`&'a T` bersifat *Covariant* atas `'a` dan `T`:** data berumur panjang (`&'static str`) boleh dipinjam ke tempat yang hanya meminta umur pendek (`&'a str`).
- **`&'a mut T` bersifat *Invariant* atas `T`:** tipe di dalam `&mut T` harus **sama persis** (termasuk lifetime-nya!). Kenapa? Jika `&mut &'static str` boleh dianggap `&mut &'pendek str`, seseorang bisa menyelipkan string sementara ke dalamnya sehingga referensi `'static` tadi menjadi *dangling pointer*!

---

<div align="center">

⬅️ [Bab 24: `build.rs`, Proc Macro, `no_std` & WASM](../24-proc-macro-build-script-no-std-dan-wasm/materi.md) · [📝 Kerjakan Soal Bab 25](./soal.md) · ➡️ [Bab 26: `unsafe` Lanjutan, `UnsafeCell`, `MaybeUninit` & Miri](../26-unsafe-lanjutan-maybeuninit-unsafecell-dan-miri/materi.md)

</div>
