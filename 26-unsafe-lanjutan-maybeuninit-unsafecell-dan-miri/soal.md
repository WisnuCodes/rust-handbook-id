[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 26](./materi.md) · [➡️ Materi Bab 27](../27-regex-parsing-kriptografi-dan-realtime/materi.md)

# 📝 Soal Latihan Bab 26: `UnsafeCell`, `MaybeUninit`, `NonNull`, & `ManuallyDrop`

**Daftar Progres:**
- [ ] Soal 1 — Menginisialisasi Struct dengan `MaybeUninit::uninit()` (`🟡 Menengah`)
- [ ] Soal 2 — Penghitung Aman di Balik `&self` dengan `UnsafeCell` (`🟡 Menengah–Susah`)
- [ ] Soal 3 — Membaca Nilai Melalui `NonNull<T>` (`🟢 Mudah–Menengah`)

---

## Soal 1 (`🟡 Menengah`) — Mengisi `MaybeUninit<[i32; 4]>` dengan Pointer

Buat `let mut buf: MaybeUninit<[i32; 4]> = MaybeUninit::uninit();`, isi keempat elemennya melalui pointer `buf.as_mut_ptr() as *mut i32`, lalu konversi menjadi `[i32; 4]` memakai `assume_init()` dan cetak hasilnya.

<details><summary>💡 Petunjuk</summary>

Di dalam loop `0..4`, tulis `unsafe { ptr.add(i).write((i as i32 + 1) * 10); }`, lalu `let hasil = unsafe { buf.assume_init() };`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
use std::mem::MaybeUninit;

fn main() {
    let mut buf: MaybeUninit<[i32; 4]> = MaybeUninit::uninit();
    let ptr = buf.as_mut_ptr() as *mut i32;

    for i in 0..4 {
        unsafe {
            ptr.add(i).write((i as i32 + 1) * 10);
        }
    }

    let hasil = unsafe { buf.assume_init() };
    println!("Hasil MaybeUninit: {:?}", hasil); // [10, 20, 30, 40]
}
```
</details>

---

## Soal 2 (`🟡 Menengah–Susah`) — `PenghitungLokal` Memakai `UnsafeCell<usize>`

Buat `struct PenghitungLokal { nilai: UnsafeCell<usize> }` dengan method `baru()`, `tambah(&self)` (tanpa `&mut self`!), dan `baca(&self) -> usize`. Pastikan tidak ada referensi `&mut` yang bocor keluar dari method!

<details><summary>💡 Petunjuk</summary>

Di dalam `tambah(&self)`, cukup lakukan `unsafe { *self.nilai.get() += 1; }` tanpa menyimpan `&mut usize` melintasi panggilan lain.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::cell::UnsafeCell;

struct PenghitungLokal {
    nilai: UnsafeCell<usize>,
}

impl PenghitungLokal {
    fn baru() -> Self {
        Self { nilai: UnsafeCell::new(0) }
    }

    fn tambah(&self) {
        unsafe {
            *self.nilai.get() += 1;
        }
    }

    fn baca(&self) -> usize {
        unsafe { *self.nilai.get() }
    }
}

fn main() {
    let p = PenghitungLokal::baru(); // Immutable `let`!
    p.tambah();
    p.tambah();
    p.tambah();
    println!("Total hitungan: {}", p.baca()); // 3
}
```
</details>

---

## Soal 3 (`🟢 Mudah–Menengah`) — Menggunakan `NonNull::dangling()` vs `NonNull::from`

Buat variabel `let mut skor = 80;`, buat `NonNull::from(&mut skor)`, ubah nilainya menjadi `100` lewat `.as_mut()` di dalam `unsafe`, lalu cetak `skor`.

<details><summary>💡 Petunjuk</summary>

`let mut ptr = NonNull::from(&mut skor); unsafe { *ptr.as_mut() = 100; }`

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
use std::ptr::NonNull;

fn main() {
    let mut skor = 80;
    let mut ptr = NonNull::from(&mut skor);
    unsafe {
        *ptr.as_mut() = 100;
    }
    println!("Skor terbaru: {skor}");
}
```
</details>
