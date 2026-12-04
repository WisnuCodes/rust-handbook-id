[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 43](./materi.md)

# 📝 Soal Latihan Bab 43: *Partial Move*, *Interior Mutability*, & *Closure Capture*

**Daftar Progres:**
- [ ] Soal 1 — Mengatasi *Partial Move* dengan `ref` Destructuring (`🟢 Mudah`)
- [ ] Soal 2 — Memahami `std::mem::drop` untuk Melepas Lock Lebih Awal (`🟡 Menengah`)
- [ ] Soal 3 — Mencegah Panic `RefCell` dengan Scoping & `try_borrow_mut` (`🟡 Menengah`)
- [ ] Soal 4 — *Disjoint Capture* di Closure vs Mutasi Field Lain (`🟡 Menengah`)
- [ ] Soal 5 — Memilih Primitif *Interior Mutability* yang Tepat (`🟢 Mudah`)

---

## Soal 1 (`🟢 Mudah`) — Destructuring Tanpa Memicu *Partial Move*

Diberikan `struct Buku { judul: String, tahun: u16 }`. Destructure `buku` dengan pola `let Buku { ref judul, tahun } = buku;` sehingga kamu bisa mencetak `judul` dan `tahun`, sekaligus tetap mencetak `buku.judul` setelahnya tanpa `.clone()`.

<details><summary>💡 Petunjuk</summary>

Kata kunci `ref` pada pattern matching meminjam field (`&String`) alih-alih memindahkan ownership-nya.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
struct Buku {
    judul: String,
    tahun: u16,
}

fn main() {
    let buku = Buku {
        judul: String::from("Pemrograman Rust"),
        tahun: 2026,
    };

    let Buku { ref judul, tahun } = buku;
    println!("Destructure -> {} ({})", judul, tahun);
    println!("Struct asli masih utuh -> {}", buku.judul);
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Melepas `MutexGuard` Lebih Cepat Memakai `std::mem::drop`

Buat `let data = std::sync::Mutex::new(10);`. Ambil lock `let mut guard = data.lock().unwrap();`, ubah nilainya menjadi `25`, lalu panggil **`drop(guard)`** sebelum mengunci ulang `data.lock().unwrap()` di fungsi `main()` yang sama (tanpa membuat deadlock!).

<details><summary>💡 Petunjuk</summary>

Di thread yang sama, mengunci `Mutex` dua kali berturut-turut tanpa melepas `MutexGuard` pertama akan menyebabkan thread hang (*self-deadlock*)! Memanggil `std::mem::drop(guard)` (atau `drop(guard)`) segera membuka kunci sebelum baris berikutnya.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::sync::Mutex;

fn main() {
    let data = Mutex::new(10);

    let mut guard = data.lock().unwrap();
    *guard = 25;
    drop(guard); // Melepas lock segera agar baris di bawah tidak deadlock!

    let baca_lagi = data.lock().unwrap();
    println!("Nilai terbaru di dalam Mutex: {}", *baca_lagi);
    assert_eq!(*baca_lagi, 25);
}
```
</details>

---

## Soal 3 (`🟡 Menengah`) — Menangani `RefCell` Secara Aman dengan `try_borrow_mut`

Buat `let kotak = std::cell::RefCell::new(String::from("Awal"));`. Saat sebuah variabel `let _pinjam = kotak.borrow();` masih hidup di scope, panggil fungsi `fn coba_ubah(r: &std::cell::RefCell<String>, baru: &str) -> bool` yang menggunakan `.try_borrow_mut()` agar mengembalikan `false` (tidak panic!). Setelah `_pinjam` keluar dari scope `{ ... }`, panggil lagi agar mengembalikan `true`.

<details><summary>💡 Petunjuk</summary>

`if let Ok(mut s) = r.try_borrow_mut() { *s = baru.to_string(); true } else { false }`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
use std::cell::RefCell;

fn coba_ubah(r: &RefCell<String>, baru: &str) -> bool {
    if let Ok(mut s) = r.try_borrow_mut() {
        *s = baru.to_string();
        true
    } else {
        false
    }
}

fn main() {
    let kotak = RefCell::new(String::from("Awal"));

    {
        let _pinjam = kotak.borrow();
        assert!(!coba_ubah(&kotak, "Gagal"));
    }

    assert!(coba_ubah(&kotak, "Berhasil"));
    println!("Isi akhir: {}", kotak.borrow());
}
```
</details>

---

## Soal 4 (`🟡 Menengah`) — Membuktikan *Disjoint Field Capture* pada Closure

Buat `struct Pemain { nama: String, nyawa: u8 }`. Buat closure `let sapa = || println!("Halo {}", p.nama);` (yang hanya membaca `p.nama`). Sebelum memanggil `sapa()`, kurangi `p.nyawa -= 1;`! Pastikan program lolos kompilasi di Edition 2024 dan mencetak kedua hasilnya.

<details><summary>💡 Petunjuk</summary>

Karena `sapa` hanya meng-capture `&p.nama`, field `p.nyawa` tetap bebas dimutasi secara independen!

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
struct Pemain {
    nama: String,
    nyawa: u8,
}

fn main() {
    let mut p = Pemain {
        nama: String::from("Bima"),
        nyawa: 3,
    };

    let sapa = || println!("Halo {}", p.nama);
    p.nyawa -= 1; // Disjoint capture mengizinkan mutasi field `nyawa`!
    sapa();
    println!("Sisa nyawa: {}", p.nyawa);
}
```
</details>

---

## Soal 5 (`🟢 Mudah`) — Memilih Primitif *Interior Mutability*

Cocokkan 4 kebutuhan di bawah dengan primitif yang paling tepat (`Cell`, `RefCell`, `AtomicUsize`, atau `RwLock`):
1. Penghitung jumlah klik di UI 1-thread pada `struct` yang hanya punya method `&self`.
2. Menyimpan `Vec<String>` di tree single-thread yang butuh mutasi lewat `&self`.
3. Penghitung total request HTTP lintas banyak thread tanpa overhead lock OS.
4. Cache konfigurasi lintas banyak thread yang dibaca 99% waktu dan diubah 1% waktu.

<details><summary>💡 Petunjuk</summary>

Perhatikan dua dimensi utama: **single-thread vs multi-thread**, serta **`Copy` vs tipe besar/`Vec`**.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

1. Penghitung `Copy` single-thread -> **`Cell<usize>`**
2. `Vec<String>` mutable single-thread -> **`RefCell<Vec<String>>`**
3. Counter lintas thread lock-free -> **`AtomicUsize`**
4. Cache read-heavy multi-thread -> **`RwLock<T>`**

</details>

---

<div align="center">

⬅️ [Kembali ke Materi Bab 43](./materi.md) · [🏠 Daftar Isi](../README.md)

</div>
