[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 33](./materi.md)

# 📝 Soal Latihan Bab 33: Systems Programming — Allocator, `mmap`, I/O Safety, & Panic

**Daftar Progres:**
- [ ] Soal 1 — Mengukur Jumlah Pemanggilan Alokasi Heap via `GlobalAlloc` (`🟡 Menengah`)
- [ ] Soal 2 — Arena Bump Allocator Mini di Atas Slice `Vec<u8>` (`🟡 Menengah–Susah`)
- [ ] Soal 3 — Batas FFI Aman Menggunakan `std::panic::catch_unwind` (`🟢 Mudah–Menengah`)
- [ ] Soal 4 — Custom Panic Hook untuk Logging Lokasi File & Baris (`🟢 Mudah`)
- [ ] Soal 5 — Analisis I/O Safety (`OwnedFd` vs `RawFd`) & Keamanan `Mmap` (`🟢 Mudah`)

---

## Soal 1 (`🟡 Menengah`) — Penghitung Frekuensi Alokasi dengan `GlobalAlloc`

Buat `#[global_allocator]` sederhana bernama `CountingAlloc` yang menghitung **berapa kali** `alloc()` dipanggil menggunakan `AtomicUsize`. Di `main()`, bandingkan jumlah pemanggilan alokasi saat membuat `Vec::new()` lalu `.push()` 10 kali vs `Vec::with_capacity(10)` lalu `.push()` 10 kali.

<details><summary>💡 Petunjuk</summary>

`Vec::new()` melakukan beberapa kali *re-allocation* seiring kapasitas bertambah (`0 -> 4 -> 8 -> 16`), sedangkan `Vec::with_capacity(10)` hanya memanggil `alloc()` 1 kali!

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct CountingAlloc;
static JUMLAH_ALLOC: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        JUMLAH_ALLOC.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;

fn main() {
    let a0 = JUMLAH_ALLOC.load(Ordering::Relaxed);
    let mut v1 = Vec::new();
    for i in 0..10 {
        v1.push(i);
    }
    let a1 = JUMLAH_ALLOC.load(Ordering::Relaxed);

    let b0 = JUMLAH_ALLOC.load(Ordering::Relaxed);
    let mut v2 = Vec::with_capacity(10);
    for i in 0..10 {
        v2.push(i);
    }
    let b1 = JUMLAH_ALLOC.load(Ordering::Relaxed);

    println!("Alokasi Vec::new()           : {} kali", a1 - a0);
    println!("Alokasi Vec::with_capacity(10): {} kali", b1 - b0);
}
```
</details>

---

## Soal 2 (`🟡 Menengah–Susah`) — Arena Bump Allocator Mini (Safe Rust)

Implementasikan konsep *bump allocation* versi safe Rust: buat `struct MiniArena { buf: Vec<u8>, pos: usize }` dengan method `fn alloc_slice(&mut self, data: &[u8]) -> Option<&[u8]>` yang menyalin `data` ke posisi `pos..pos + data.len()` lalu memajukan `pos` (*bump!*), dan `fn reset(&mut self)` yang cukup mengatur ulang `self.pos = 0` tanpa dealokasi memori.

<details><summary>💡 Petunjuk</summary>

Cek dulu apakah `self.pos + data.len() <= self.buf.len()`. Jika muat, salin lewat `.copy_from_slice(data)`, geser `self.pos`, lalu kembalikan `&self.buf[mulai..akhir]`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
struct MiniArena {
    buf: Vec<u8>,
    pos: usize,
}

impl MiniArena {
    fn with_capacity(kapasitas: usize) -> Self {
        Self {
            buf: vec![0; kapasitas],
            pos: 0,
        }
    }

    fn alloc_slice(&mut self, data: &[u8]) -> Option<&[u8]> {
        let akhir = self.pos.checked_add(data.len())?;
        if akhir > self.buf.len() {
            return None;
        }
        let mulai = self.pos;
        self.buf[mulai..akhir].copy_from_slice(data);
        self.pos = akhir;
        Some(&self.buf[mulai..akhir])
    }

    fn reset(&mut self) {
        self.pos = 0; // O(1) membebaskan seluruh objek arena sekaligus!
    }
}

fn main() {
    let mut arena = MiniArena::with_capacity(32);
    let a = arena.alloc_slice(b"Rust").unwrap().to_vec();
    let b = arena.alloc_slice(b"Arena").unwrap().to_vec();
    println!("Alokasi 1: {:?}, Alokasi 2: {:?}, pos: {}", a, b, arena.pos);

    arena.reset();
    println!("Setelah reset pos: {}", arena.pos);
}
```
</details>

---

## Soal 3 (`🟢 Mudah–Menengah`) — Simulasi Wrapper FFI Anti-Panic dengan `catch_unwind`

Buat fungsi `pub extern "C" fn bagi_aman_c(a: i32, b: i32) -> i32` yang memanggil logika pembagian berisiko panic di dalam `std::panic::catch_unwind`. Jika terjadi panic (misal `b == 0`), fungsi harus mengembalikan kode error `-1` alih-alih melepaskan unwind melintasi `extern "C"`.

<details><summary>💡 Petunjuk</summary>

Bungkus eksekusi dengan `std::panic::catch_unwind(|| a / b).unwrap_or(-1)`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
use std::panic;

pub extern "C" fn bagi_aman_c(a: i32, b: i32) -> i32 {
    panic::catch_unwind(|| {
        assert!(b != 0, "Pembagi nol pada panggilan C");
        a / b
    })
    .unwrap_or(-1)
}

fn main() {
    // Agar output test rapi, pasang hook diam sementara
    panic::set_hook(Box::new(|_| {}));

    println!("20 / 4 = {}", bagi_aman_c(20, 4));
    println!("20 / 0 = {} (aman, tidak abort FFI!)", bagi_aman_c(20, 0));
}
```
</details>

---

## Soal 4 (`🟢 Mudah`) — Custom Panic Hook Menampilkan Lokasi File & Baris

Gunakan `std::panic::set_hook` untuk mencetak `[ALERT]` beserta `info.location()` (`file()` dan `line()`) saat sebuah blok di dalam `catch_unwind` mengalami `panic!("Koneksi putus")`.

<details><summary>💡 Petunjuk</summary>

`if let Some(loc) = info.location()` menyediakan method `loc.file()` dan `loc.line()`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
use std::panic;

fn main() {
    panic::set_hook(Box::new(|info| {
        if let Some(loc) = info.location() {
            println!("[ALERT] Panic di {}:{} -> {}", loc.file(), loc.line(), info);
        } else {
            println!("[ALERT] Panic tanpa info lokasi: {}", info);
        }
    }));

    let _ = panic::catch_unwind(|| {
        panic!("Koneksi putus");
    });
}
```
</details>

---

## Soal 5 (`🟢 Mudah`) — Memahami Risiko `RawFd` vs `OwnedFd` dan `Mmap`

Jawab dua pertanyaan konseptual berikut:
1. Mengapa fungsi API modern di Rust memilih menerima `BorrowedFd<'a>` atau `OwnedFd` alih-alih `RawFd` (`i32`) mentah?
2. Mengapa `memmap2::Mmap::map(&file)` ditandai `unsafe`?

<details><summary>💡 Petunjuk</summary>

Ingat dua konsep inti: lifetime/ownership descriptor dan jaminan imutabilitas `&[u8]` terhadap file di disk yang bisa diubah proses eksternal.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

1. **`RawFd` (`i32`) hanyalah angka tanpa ownership dan tanpa lifetime**, sehingga rentan bug *use-after-close* atau *double close* jika ada kode lain menutup descriptor yang sama. `OwnedFd` menjamin hanya ada 1 pemilik yang otomatis menutupnya saat `Drop`, sedangkan `BorrowedFd<'a>` menjamin descriptor tetap terbuka selama lifetime `'a`.
2. **`Mmap::map` bersifat `unsafe`** karena slice `&[u8]` yang dikembalikannya dianggap Rust sebagai memori immutable, padahal proses lain di OS dapat memodifikasi atau memotong (*truncate*) file tersebut secara bersamaan—yang dapat menyebabkan *Undefined Behavior* / *data race* / `SIGBUS`.

</details>

---

<div align="center">

⬅️ [Kembali ke Materi Bab 33](./materi.md) · [🏠 Daftar Isi](../README.md)

</div>
