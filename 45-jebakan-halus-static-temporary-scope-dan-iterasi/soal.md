[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 45](./materi.md)

# 📝 Soal Latihan Bab 45: Jebakan Halus `T: 'static`, Temporary Scope, & Iterasi

**Daftar Progres:**
- [ ] Soal 1 — Membuktikan `String` Dinamis Memenuhi `T: 'static` di Thread (`🟢 Mudah`)
- [ ] Soal 2 — Menghindari Deadlock `MutexGuard` pada Loop Antrean (`🟡 Menengah`)
- [ ] Soal 3 — Menghapus & Memodifikasi Elemen `Vec` Sekaligus dengan `.retain_mut()` (`🟢 Mudah–Menengah`)
- [ ] Soal 4 — Menukar Elemen Berbeda di Satu `Vec` dengan `.split_at_mut()` (`🟡 Menengah`)
- [ ] Soal 5 — *Match Ergonomics* & Destructuring di Parameter Fungsi/Closure (`🟢 Mudah`)

---

## Soal 1 (`🟢 Mudah`) — Mengirim `String` Runtime ke Fungsi Berbatas `T: 'static`

Buat fungsi `fn kirim_ke_thread<T: std::fmt::Display + Send + 'static>(pesan: T)`. Di `main()`, buat string dinamis dari `let angka = 99; let teks = format!("Tugas #{}", angka);` dan panggil `kirim_ke_thread(teks)`. Jelaskan secara singkat mengapa kode itu berhasil walau `teks` dibuat saat runtime!

<details><summary>💡 Petunjuk</summary>

`T: 'static` berarti tipe `T` **tidak menyimpan pinjaman sementara** — `String` memiliki buffer heap-nya sendiri secara penuh.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
use std::thread;

fn kirim_ke_thread<T: std::fmt::Display + Send + 'static>(pesan: T) {
    thread::spawn(move || {
        println!("[Thread] Menerima: {}", pesan);
    })
    .join()
    .unwrap();
}

fn main() {
    let angka = 99;
    let teks = format!("Tugas #{}", angka); // String dinamis tetap memenuhi `String: 'static`!
    kirim_ke_thread(teks);
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Menghindari Panic `BorrowMutError` pada `RefCell` di Loop

Jika menulis `while let Some(&v) = antrean.borrow().last() { antrean.borrow_mut().pop(); }` pada `RefCell<Vec<i32>>`, program akan **panic** saat runtime karena pinjaman `.borrow()` di header `while let` tetap aktif di dalam body loop!
Perbaiki pola loop tersebut dengan mengambil nilai di scope blok `{ ... }` terpisah agar `antrean.borrow_mut()` tidak pernah bertabrakan dengan `.borrow()`.

<details><summary>💡 Petunjuk</summary>

Bungkus pembacaan di `{ let v = antrean.borrow().last().copied(); }` sehingga guard `Ref` langsung ter-drop sebelum `antrean.borrow_mut().pop()`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::cell::RefCell;

fn main() {
    let antrean = RefCell::new(vec![10, 20, 30]);

    loop {
        let terakhir = { antrean.borrow().last().copied() }; // Guard `Ref` langsung lepas di `}`!
        let Some(v) = terakhir else { break };

        println!("Memproses nilai terakhir: {}", v);
        antrean.borrow_mut().pop(); // Aman 100%, tidak pernah BorrowMutError!
    }

    assert!(antrean.borrow().is_empty());
}
```
</details>

---

## Soal 3 (`🟢 Mudah–Menengah`) — Filter & Update Harga Sekaligus dengan `.retain_mut()`

Diberikan `let mut harga = vec![5_000, 12_000, 8_000, 25_000];`. Gunakan `.retain_mut()` untuk memotong setiap harga sebesar `2_000` **sekaligus** menghapus barang yang setelah dipotong bernilai `< 7_000`!

<details><summary>💡 Petunjuk</summary>

Di dalam closure `|h| { *h -= 2_000; *h >= 7_000 }`, atau pakai `.saturating_sub(2_000)` agar ekstra aman.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
fn main() {
    let mut harga = vec![5_000_u32, 12_000, 8_000, 25_000];
    harga.retain_mut(|h| {
        *h = h.saturating_sub(2_000);
        *h >= 7_000
    });

    println!("Harga tersisa setelah diskon: {:?}", harga);
    assert_eq!(harga, vec![10_000, 23_000]);
}
```
</details>

---

## Soal 4 (`🟡 Menengah`) — Mutasi Dua Indeks Berbeda Memakai `.split_at_mut()`

Buat fungsi `fn tambah_ke_keduanya(slice: &mut [i32], idx_kiri: usize, idx_kanan: usize, delta: i32)` dengan syarat `idx_kiri < idx_kanan && idx_kanan < slice.len()`. Gunakan `.split_at_mut(idx_kanan)` untuk meminjam `&mut slice[idx_kiri]` dan `&mut slice[idx_kanan]` secara bersamaan lalu tambahkan `delta` ke keduanya!

<details><summary>💡 Petunjuk</summary>

`let (bagian_kiri, bagian_kanan) = slice.split_at_mut(idx_kanan);` — elemen yang diinginkan ada di `&mut bagian_kiri[idx_kiri]` dan `&mut bagian_kanan[0]`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
fn tambah_ke_keduanya(slice: &mut [i32], idx_kiri: usize, idx_kanan: usize, delta: i32) {
    assert!(idx_kiri < idx_kanan && idx_kanan < slice.len());
    let (bagian_kiri, bagian_kanan) = slice.split_at_mut(idx_kanan);
    let a = &mut bagian_kiri[idx_kiri];
    let b = &mut bagian_kanan[0];
    *a += delta;
    *b += delta;
}

fn main() {
    let mut angka = [10, 20, 30, 40, 50];
    tambah_ke_keduanya(&mut angka, 1, 3, 5);
    println!("Hasil split_at_mut: {:?}", angka);
    assert_eq!(angka, [10, 25, 30, 45, 50]);
}
```
</details>

---

## Soal 5 (`🟢 Mudah`) — *Match Ergonomics* & Destructuring Tuple

Diberikan `let daftar = vec![("Apel", 10), ("Jeruk", 25), ("Mangga", 15)];`.
1. Gunakan `.iter().map(|&(buah, qty)| format!("{}: {}", buah, qty))` untuk memformat semua elemen menjadi `Vec<String>`.
2. Cocokkan `match &daftar.first()` dengan *match ergonomics* (tanpa `ref`) untuk mencetak nama buah pertama jika ada.

<details><summary>💡 Petunjuk</summary>

`|&(buah, qty)|` otomatis mengikat `buah: &str` dan `qty: i32` sekaligus menghilangkan satu lapisan referensi `&` dari `.iter()`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

```rust
fn main() {
    let daftar = vec![("Apel", 10), ("Jeruk", 25), ("Mangga", 15)];

    let terformat: Vec<String> = daftar
        .iter()
        .map(|&(buah, qty)| format!("{}: {}", buah, qty))
        .collect();
    println!("Terformat: {:?}", terformat);

    if let Some(&(buah, _)) = daftar.first() {
        println!("Buah pertama: {}", buah);
    }
}
```
</details>

---

<div align="center">

⬅️ [Kembali ke Materi Bab 45](./materi.md) · [🏠 Daftar Isi](../README.md)

</div>
