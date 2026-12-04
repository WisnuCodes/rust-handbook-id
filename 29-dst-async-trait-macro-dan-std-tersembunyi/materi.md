[🏠 Daftar Isi](../README.md) · [⬅️ Bab 28](../28-binding-lintas-bahasa-docker-dan-security/materi.md) · [📝 Latihan Soal Bab 29](./soal.md)

# 🧩 Bab 29: DST (`?Sized`), Async Trait, `macro_rules!` Lanjutan, & Fitur Tersembunyi `std`

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 28](../28-binding-lintas-bahasa-docker-dan-security/materi.md)** sekaligus memperdalam topik Trait & Macro dari [Bab 11](../11-cargo-crates-macro-dan-ekosistem/materi.md), [Bab 16](../16-trait-lanjutan-deref-dan-arsitektur-modul/materi.md), dan [Bab 19](../19-type-state-const-generics-serde-dan-cli/materi.md). Setelah mendalami DST (`?Sized`), *async trait*, & permata tersembunyi `std`, kita membedah cara kerja internal `Future`/`Pin` di [Bab 30](../30-async-internals-pin-dan-sinkronisasi-std/materi.md).
>
> **Fokus Pembahasan:**  
> Di bab ini, kita membedah bagian-bagian penting Rust yang jarang dibahas di tutorial dasar tetapi sangat krusial saat merancang library bersih dan kode berperforma tinggi: *Dynamically Sized Types* (`?Sized`), `async fn` di dalam Trait, `PhantomData` & Drop Check, pola lanjutan `macro_rules!`, hingga "permata tersembunyi" di `std` (`Any`, `Cursor`, `NonZero*`, `hint::black_box`).

---

## 1. `Sized`, `?Sized`, & Dynamically Sized Types (DST)

Secara default, setiap generic `<T>` di Rust secara implisit memiliki bound `T: Sized` — artinya ukuran byte `T` harus diketahui saat kompilasi (*compile time*).

Namun beberapa tipe tidak punya ukuran tetap di *compile time* (**DST / Dynamically Sized Type**):
- `str` (panjang teks baru diketahui saat runtime)
- `[T]` (slice array)
- `dyn Trait` (trait object)

Karena ukurannya tidak diketahui di stack, DST **selalu harus berada di balik pointer** (`&str`, `Box<str>`, `Arc<[T]>`, `&dyn Trait`). Jika sebuah fungsi/struct ingin menerima DST, tambahkan **`T: ?Sized`** ("mungkin `Sized`, mungkin juga tidak").

### Trik Hemat Memori: `Box<str>` dan `Arc<[T]>`

```rust
use std::mem::size_of;
use std::sync::Arc;

fn cetak_teks<T: AsRef<str> + ?Sized>(teks: &T) {
    println!("Isi: {}", teks.as_ref());
}

fn main() {
    // Box<String> = fat pointer ke heap (24 byte di stack) -> menunjuk ke String -> heap buffer
    // Box<str>    = hanya (ptr + len) = 16 byte di stack (tanpa field capacity!)
    println!("size_of::<String>()   = {} byte", size_of::<String>());
    println!("size_of::<Box<str>>() = {} byte", size_of::<Box<str>>());

    let nama_immutable: Box<str> = "Rustacean".into();
    let angka_shared: Arc<[i32]> = Arc::from([10, 20, 30, 40]);

    cetak_teks(&nama_immutable);
    cetak_teks("Literal &str");
    println!("Arc slice: {:?}", &angka_shared[1..3]);
}
```

> [!TIP]
> Jika sebuah `String` atau `Vec<T>` **tidak akan diubah lagi panjangnya**, konversi dengan `.into_boxed_str()` / `.into_boxed_slice()` atau simpan dalam `Arc<str>` / `Arc<[T]>`. Kamu menghemat 1 field `capacity` (8 byte di 64-bit) sekaligus mengurangi satu lapisan *pointer indirection*!

---

## 2. `async fn` di Dalam Trait (AFIT & `dyn` Compatibility)

Sejak **Rust 1.75**, kita sudah bisa menulis `async fn` langsung di dalam `trait` (*Async Functions in Traits* / AFIT) tanpa perlu crate eksternal untuk penggunaan *static dispatch*:

```rust,ignore
trait PengambilData {
    async fn ambil(&self, id: u32) -> Result<String, String>;
}

struct RepoMemori;

impl PengambilData for RepoMemori {
    async fn ambil(&self, id: u32) -> Result<String, String> {
        Ok(format!("Data #{}", id))
    }
}

async fn proses<R: PengambilData>(repo: &R) {
    let hasil = repo.ambil(7).await;
    println!("{:?}", hasil);
}
```

### Kapan Masih Butuh `async-trait` atau `Pin<Box<dyn Future>>`?

`async fn` native di trait **belum mendukung `dyn Trait`** (*dyn-compatible*) secara langsung, karena setiap implementasi mengembalikan tipe `Future` anonim yang ukurannya berbeda-beda!

| Skenario | Solusi yang Tepat |
| :--- | :--- |
| Static dispatch (`<T: MyTrait>` / `impl MyTrait`) | Gunakan **native `async fn`** di trait (nol alokasi heap) |
| Perlu `Box<dyn MyTrait>` / `Vec<Box<dyn MyTrait>>` | Gunakan crate **`#[async_trait::async_trait]`** atau kembalikan `Pin<Box<dyn Future<Output = ...> + Send + '_>>` |
| Trait library publik dengan syarat `+ Send` ketat | Gunakan `fn foo(&self) -> impl Future<Output = T> + Send` agar caller bisa *spawn* ke multi-thread `tokio::spawn` |

---

## 3. Drop Check & `PhantomData` Lanjutan

Saat membuat tipe generik yang mengelola pointer atau phantom data, compiler melakukan **Drop Check (*dropck*)**: memastikan semua reference yang disimpan di dalam `T` masih valid saat `T` di-*drop*.

Perbedaan parameter tipe pada `PhantomData` memengaruhi dua hal penting: **kepemilikan (*drop check*)** dan **variance**:

```rust
use std::marker::PhantomData;

// 1. PhantomData<T>: Rust menganggap struct ini "memiliki" T
//    (T akan diperlakukan seperti punya destructor jika T membutuhkannya)
struct PenandaMilik<T> {
    _marker: PhantomData<T>,
}

// 2. PhantomData<fn() -> T>: hanya penanda tipe (covariant), TIDAK dianggap memiliki T
//    (Aman untuk ZST type-state tanpa memicu batasan Send/Sync/Drop milik T)
struct PenandaFungsi<T> {
    _marker: PhantomData<fn() -> T>,
}

fn main() {
    let _a: PenandaMilik<String> = PenandaMilik { _marker: PhantomData };
    let _b: PenandaFungsi<std::rc::Rc<i32>> = PenandaFungsi { _marker: PhantomData };
    println!("Ukuran PenandaMilik: {} byte", std::mem::size_of::<PenandaMilik<String>>());
}
```

> [!NOTE]
> Urutan drop field di dalam `struct` selalu **dari atas ke bawah** (sesuai urutan deklarasi di `struct`), **kebalikan** dari urutan drop variabel lokal di fungsi (LIFO). Jika sebuah field memegang borrow/handle ke field lain, letakkan peminjam di **atas** pemilik aslinya!

---

## 4. `macro_rules!` Tingkat Lanjut: TT Muncher, `@internal`, & `$crate`

Di [Bab 11](../11-cargo-crates-macro-dan-ekosistem/materi.md), kita mengenal macro dasar. Untuk membangun DSL (*Domain-Specific Language*) atau macro rekursif yang kompleks, ada tiga teknik andalan:

1. **Internal Rules (`@nama_aturan`):** aturan bantu di dalam macro yang tidak dimaksudkan dipanggil langsung dari luar.
2. **TT Muncher (*Token Tree Muncher*):** memproses argumen satu per satu dari kiri ke kanan secara rekursif (`$head:expr, $($tail:tt)*`).
3. **`$crate`:** menjamin path fungsi/struct tetap valid meskipun macro diekspor (`#[macro_export]`) dan dipanggil dari crate lain.

```rust
macro_rules! hitung_langkah {
    // Aturan publik: mulai akumulator dari 0 langkah
    ($($item:expr),* $(,)?) => {
        hitung_langkah!(@proses 0usize; $($item),*)
    };

    // Base case internal: tidak ada sisa token
    (@proses $acc:expr;) => {
        $acc
    };

    // TT Muncher internal: proses elemen pertama, lanjutkan sisanya
    (@proses $acc:expr; $head:expr $(, $tail:expr)*) => {{
        println!("Langkah #{}: nilai = {:?}", $acc + 1, $head);
        hitung_langkah!(@proses $acc + 1usize; $($tail),*)
    }};
}

fn main() {
    let total = hitung_langkah!("buka file", 42, true);
    println!("Total langkah dieksekusi: {}", total);
}
```

> [!IMPORTANT]
> Macro di Rust bersifat **hygienic** untuk variabel lokal: variabel `let x = ...;` yang dideklarasikan di dalam ekspansi macro **tidak akan membocorkan nama atau menabrak** variabel `x` milik pemanggil macro (kecuali parameter yang sengaja dimasukkan sebagai `$ident`).

---

## 5. Fitur Tersembunyi di Standard Library (`std`)

Banyak masalah yang sering membuat pemula mencari crate tambahan ternyata sudah punya solusi bawaan di `std`:

### A. `std::any::{Any, TypeId}` — Downcasting Dinamis di Runtime
Berguna untuk menyimpan heterogen object (misal *event bus* atau *ECS resource map* sederhana) lalu mengambil kembali tipe aslinya:

```rust
use std::any::Any;

fn inspeksi_dinamis(nilai: &dyn Any) {
    if let Some(teks) = nilai.downcast_ref::<String>() {
        println!("Ini String: {}", teks);
    } else if let Some(angka) = nilai.downcast_ref::<i32>() {
        println!("Ini i32: {}", angka);
    } else {
        println!("Tipe lain dengan TypeId: {:?}", nilai.type_id());
    }
}

fn main() {
    let daftar: Vec<Box<dyn Any>> = vec![
        Box::new(String::from("Halo Any")),
        Box::new(2026_i32),
        Box::new(3.14_f64),
    ];

    for item in &daftar {
        inspeksi_dinamis(item.as_ref());
    }
}
```

### B. `std::io::{Cursor, Seek, SeekFrom}` — In-Memory Stream untuk Test I/O
Alih-alih membuat file sementara saat unit test fungsi pembacaan `Read`/`Write`, bungkus `Vec<u8>` atau `&[u8]` dengan `Cursor`:

```rust
use std::io::{Cursor, Read, Seek, SeekFrom, Write};

fn main() -> std::io::Result<()> {
    let mut buffer = Cursor::new(Vec::new());
    buffer.write_all(b"RUST-2026")?;

    // Kembali ke byte ke-5 tanpa membuka file fisik
    buffer.seek(SeekFrom::Start(5))?;
    let mut tahun = String::new();
    buffer.read_to_string(&mut tahun)?;

    println!("Tahun yang dibaca dari Cursor: {}", tahun);
    Ok(())
}
```

### C. `std::num::{NonZeroU64, Wrapping, Saturating}` — Niche Optimization & Overflow Eksplisit
- **`NonZero*` (`NonZeroU8`..`NonZeroUsize`):** menjamin nilai tidak pernah `0`. Karena `0` "kosong", `Option<NonZeroU64>` memanfaatkan pola bit nol untuk mewakili `None` sehingga ukurannya tetap **8 byte** (bukan 16 byte!).
- **`Wrapping<T>` & `Saturating<T>`:** mengontrol aritmetika overflow secara eksplisit di level tipe (`Wrapping(u8::MAX) + Wrapping(1)` menjadi `0`, sedangkan `Saturating(u8::MAX) + Saturating(1)` mentok di `255`).

### D. `std::hint::{black_box, spin_loop}` & `bytemuck`
- **`std::hint::black_box(val)`:** memberi tahu compiler agar **tidak mengoptimasi-hilangkan** suatu ekspresi atau nilai (sangat penting saat menulis *micro-benchmark* manual).
- **`std::hint::spin_loop()`:** memberi sinyal ke CPU (instruksi `PAUSE` / `YIELD`) saat menunggu dalam *spin-lock* agar menghemat daya & mencegah pipeline stall.
- **Crate `bytemuck`:** cara aman untuk melakukan *zero-copy bit-cast* (`cast_slice::<u8, Vertex>(bytes)`) antar tipe `Pod` (*Plain Old Data*) tanpa menulis `std::mem::transmute` secara manual.

```rust
use std::hint::black_box;
use std::mem::size_of;
use std::num::{NonZeroU64, Saturating, Wrapping};

fn main() {
    println!("Option<u64>        = {} byte", size_of::<Option<u64>>());
    println!("Option<NonZeroU64> = {} byte", size_of::<Option<NonZeroU64>>());

    let id = NonZeroU64::new(101);
    println!("ID valid: {:?}", id.map(|n| n.get()));

    let w = Wrapping(250_u8) + Wrapping(10_u8);
    let s = Saturating(250_u8) + Saturating(10_u8);
    println!("Wrapping: {}, Saturating: {}", black_box(w.0), black_box(s.0));
}
```

---

<div align="center">

⬅️ [Bab 28: Binding Lintas Bahasa, Docker & Security](../28-binding-lintas-bahasa-docker-dan-security/materi.md) · [📝 Kerjakan Soal Bab 29](./soal.md) · [Bab 30: Async Internals, Pin & Sinkronisasi Std ➡️](../30-async-internals-pin-dan-sinkronisasi-std/materi.md)

</div>
