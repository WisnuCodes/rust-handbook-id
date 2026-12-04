[🏠 Daftar Isi](../README.md) · [⬅️ Bab 25](../25-send-sync-rayon-dan-type-system-ekstrem/materi.md) · [📝 Latihan Soal Bab 26](./soal.md)

# 🔴 Bab 26: `unsafe` Lanjutan (`UnsafeCell`, `MaybeUninit`, `NonNull`, `ManuallyDrop`) & Miri

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 25 (`Send`/`Sync` & Type System Ekstrem)](../25-send-sync-rayon-dan-type-system-ekstrem/materi.md)** dan merupakan **kelanjutan langsung pengenalan `unsafe` & raw pointer di [Bab 15](../15-fitur-lanjutan-type-system-dan-unsafe/materi.md)**. Di sini kamu mendalami **`UnsafeCell`**, **`MaybeUninit`**, **`NonNull`**, **`ManuallyDrop`**, dan audit memori bebas *Undefined Behavior* memakai **`Miri`** sebelum masuk ke domain parsing & keamanan jaringan di [Bab 27](../27-regex-parsing-kriptografi-dan-realtime/materi.md).
>
> **Target Belajar Bab Ini:**
> - Memahami **`UnsafeCell<T>`** sebagai satu-satunya fondasi legal untuk mengubah data di balik `&T` (*interior mutability*).
> - Menginisialisasi array besar atau buffer FFI tanpa nilai awal boros memakai **`MaybeUninit<T>`**.
> - Mengenal **`NonNull<T>`**, **`ManuallyDrop<T>`**, dan cara mendeteksi *Undefined Behavior* dengan **`cargo miri test`**.

---

## 1. `UnsafeCell<T>` — Pondasi Asli `Cell`, `RefCell`, & `Mutex`

Di Rust aman, mengubah nilai lewat `&T` adalah **Undefined Behavior (UB)** kecuali nilai tersebut dibungkus di dalam **`std::cell::UnsafeCell<T>`**!

Compiler Rust memperlakukan `UnsafeCell<T>` secara spesial: ia memberi tahu pengoptimal LLVM bahwa memori di dalam `UnsafeCell` tetap boleh berubah meskipun hanya ada referensi `&`. Semua tipe *interior mutability* standar (`Cell`, `RefCell`, `Mutex`, `RwLock`, `OnceLock`) dibangun di atas `UnsafeCell<T>`!

```rust
use std::cell::UnsafeCell;

// Contoh mini Cell buatan sendiri (hanya untuk 1 thread, bukan Sync!)
struct SelMini<T> {
    isi: UnsafeCell<T>,
}

impl<T: Copy> SelMini<T> {
    fn baru(nilai: T) -> Self {
        Self { isi: UnsafeCell::new(nilai) }
    }

    fn ambil(&self) -> T {
        // Aman karena hanya 1 thread (UnsafeCell tidak Sync) dan T: Copy
        unsafe { *self.isi.get() }
    }

    fn ubah(&self, baru: T) {
        unsafe {
            *self.isi.get() = baru;
        }
    }
}

fn main() {
    let angka = SelMini::baru(10); // Perhatikan: `angka` TIDAK `mut`!
    angka.ubah(42);
    println!("Isi SelMini: {}", angka.ambil()); // 42
}
```

---

## 2. `MaybeUninit<T>` — Inisialisasi Memori Tanpa Nilai Awal

Bayangkan kamu butuh array berukuran `[String; 100]` atau buffer `[u8; 4096]` yang akan langsung diisi oleh fungsi C/OS (`read()`).
- Jika kamu mengisinya dengan nilai dummy dulu (`vec![String::new(); 100]`), itu membuang waktu.
- Di Rust aman, variabel **tidak boleh** dibiarkan *uninitialized*.

**`std::mem::MaybeUninit<T>`** memberi ruang memori berukuran `T` yang belum diinisialisasi secara aman, lalu setelah seluruh elemennya pasti terisi, kita memanggil **`assume_init()`** di dalam blok `unsafe`.

```rust
use std::mem::{self, MaybeUninit};

fn main() {
    // Membuat array 5 String tanpa mengalokasikan 5 String kosong terlebih dahulu!
    let mut arr: [MaybeUninit<String>; 5] = [const { MaybeUninit::uninit() }; 5];

    for (i, slot) in arr.iter_mut().enumerate() {
        slot.write(format!("Item-{i}"));
    }

    // Aman karena 100% seluruh elemen `0..5` sudah ditulis lewat `.write(...)`!
    // (Untuk array stabil di semua versi Rust, gunakan mem::transmute setelah penuh)
    let sudah_siap: [String; 5] = unsafe { mem::transmute(arr) };
    println!("Array terinisialisasi: {:?}", sudah_siap);
}
```

> [!CAUTION]
> Memanggil `.assume_init()` atau `transmute` saat masih ada bagian `MaybeUninit` yang belum diisi adalah **Undefined Behavior** berat! Jika terjadi `panic!` di tengah loop pengisian sebelum `assume_init`, elemen yang terlanjur ditulis bisa *leak* kecuali ditangani dengan hati-hati.

---

## 3. `NonNull<T>` dan `ManuallyDrop<T>`

- **`std::ptr::NonNull<T>`**: pengganti `*mut T` untuk struktur data kustom (seperti `Vec` atau *Linked List*) dengan jaminan tidak pernah bernilai `null`, sehingga `Option<NonNull<T>>` berukuran sama dengan 1 pointer (*null pointer optimization*)!
- **`std::mem::ManuallyDrop<T>`**: membungkus `T` agar Rust **tidak otomatis menjalankan `Drop`** saat keluar *scope* (berguna saat kamu ingin menentukan sendiri urutan penghancuran field di struktur data *low-level* atau di `union`).

```rust
use std::mem::ManuallyDrop;
use std::ptr::NonNull;

fn main() {
    let mut nilai = 100;
    let ptr = NonNull::new(&mut nilai as *mut i32).expect("Pointer tidak boleh null");
    unsafe {
        *ptr.as_ptr() += 50;
    }
    println!("Nilai via NonNull: {nilai}"); // 150

    // ManuallyDrop menahan Drop otomatis; kita panggil drop manual kapan mau
    let mut teks = ManuallyDrop::new(String::from("Dikelola manual"));
    println!("Isi ManuallyDrop: {}", *teks);
    unsafe {
        ManuallyDrop::drop(&mut teks);
    }
}
```

---

## 4. Mendeteksi *Undefined Behavior* dengan **Miri** (`cargo miri test`)

Saat menulis kode `unsafe`, lolos compile **bukan berarti bebas bug memori**! Kesalahan seperti *use-after-free*, *out-of-bounds pointer*, atau melanggar aturan *aliasing* (`Stacked Borrows` / `Tree Borrows`) bisa lolos diam-diam di test biasa.

**Miri** adalah interpreter resmi Rust untuk menjalankan test sambil mengecek setiap akses byte memori:
```bash
# Install komponen miri (sekali saja via rustup nightly)
rustup +nightly component add miri

# Jalankan seluruh unit test di bawah pengawasan Miri
cargo +nightly miri test
```
Jika ada akses memori ilegal di kode `unsafe`-mu, Miri langsung menunjuk baris persis terjadinya *Undefined Behavior*!

---

<div align="center">

⬅️ [Bab 25: `Send`/`Sync`, `rayon`, Sealed Trait & GATs](../25-send-sync-rayon-dan-type-system-ekstrem/materi.md) · [📝 Kerjakan Soal Bab 26](./soal.md) · ➡️ [Bab 27: Regex, Parsing, Kriptografi & Real-Time](../27-regex-parsing-kriptografi-dan-realtime/materi.md)

</div>
