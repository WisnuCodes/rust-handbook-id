[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 18](./materi.md) · [➡️ Materi Bab 19](../19-type-state-const-generics-serde-dan-cli/materi.md)

# 📝 Soal Latihan Bab 18: Concurrency Lanjutan & Async Praktis

**Daftar Progres:**
- [ ] Soal 1 — Memproses Slice Secara Paralel dengan `thread::scope` (`🟢 Mudah–Menengah`)
- [ ] Soal 2 — Counter Lock-Free dengan `AtomicUsize` (`🟡 Menengah`)
- [ ] Soal 3 — Cache Multi-Reader dengan `RwLock` (`🟡 Menengah`)
- [ ] Soal 4 — Referensi Aman Tanpa Siklus dengan `Weak<T>` (`🟡 Menengah–Susah`)

---

## Soal 1 (`🟢 Mudah–Menengah`) — Menghitung Nilai Maksimum Paralel dengan `thread::scope`

Diberikan `let data = vec![12, 99, 45, 7, 150, 34, 88, 61];`. Bagi `data` menjadi dua bagian dengan `.split_at(...)`, cari nilai maksimum tiap bagian pada 2 thread menggunakan `std::thread::scope`, lalu cetak nilai maksimum keseluruhannya tanpa memakai `Arc` atau `.clone()`.

<details><summary>💡 Petunjuk</summary>

Di tiap `s.spawn(|| ...)`, gunakan `.iter().copied().max().unwrap_or(0)`, lalu gabungkan hasilnya dengan `.max()`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
use std::thread;

fn main() {
    let data = vec![12, 99, 45, 7, 150, 34, 88, 61];
    let (bagian1, bagian2) = data.split_at(data.len() / 2);

    let maks = thread::scope(|s| {
        let t1 = s.spawn(|| bagian1.iter().copied().max().unwrap_or(0));
        let t2 = s.spawn(|| bagian2.iter().copied().max().unwrap_or(0));
        t1.join().unwrap().max(t2.join().unwrap())
    });

    println!("Data: {:?}\nMaksimum: {maks}", data);
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Menghitung Jumlah Angka Genap Secara Lock-Free (`AtomicUsize`)

Diberikan range `1..=10_000`. Bagi tugas pengecekan ke 4 thread memakai `thread::scope`, dan tambah penghitung `AtomicUsize` setiap kali sebuah thread menemukan angka genap. Pastikan hasil akhirnya tepat `5000`.

<details><summary>💡 Petunjuk</summary>

Gunakan `&hitung` (immutable reference) karena `AtomicUsize::fetch_add` mendukung mutasi aman lintas thread lewat `&self` (*interior mutability*).

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let jumlah_genap = AtomicUsize::new(0);
    let hitung_ref = &jumlah_genap;
    let data: Vec<u32> = (1..=10_000).collect();

    thread::scope(|s| {
        for potongan in data.chunks(2_500) {
            s.spawn(move || {
                for &n in potongan {
                    if n % 2 == 0 {
                        hitung_ref.fetch_add(1, Ordering::Relaxed);
                    }
                }
            });
        }
    });

    println!("Total angka genap: {}", jumlah_genap.load(Ordering::SeqCst));
}
```
</details>

---

## Soal 3 (`🟡 Menengah`) — Konfigurasi Bersama dengan `RwLock<HashMap<String, String>>`

Buat `RwLock<HashMap<String, String>>` yang berisi konfigurasi awal `"host" -> "localhost"`.
1. Buat 2 thread pembaca (`.read().unwrap()`) untuk membaca `"host"` secara bersamaan.
2. Setelah pembaca selesai, ubah `"host"` menjadi `"prod.internal"` memakai `.write().unwrap()` lalu cetak hasil terbarunya.

<details><summary>💡 Petunjuk</summary>

Pastikan guard hasil `.read().unwrap()` sudah di-*drop* (misal di dalam `thread::scope` atau blok `{ ... }`) sebelum memanggil `.write().unwrap()` agar tidak *deadlock*.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
use std::collections::HashMap;
use std::sync::RwLock;
use std::thread;

fn main() {
    let mut awal = HashMap::new();
    awal.insert(String::from("host"), String::from("localhost"));
    let konfig = RwLock::new(awal);
    let konfig_ref = &konfig;

    thread::scope(|s| {
        for id in 1..=2 {
            s.spawn(move || {
                let guard = konfig_ref.read().unwrap();
                println!("Reader #{id}: host = {:?}", guard.get("host"));
            });
        }
    });

    konfig.write().unwrap().insert(String::from("host"), String::from("prod.internal"));
    println!("Setelah update: {:?}", konfig.read().unwrap().get("host"));
}
```
</details>

---

## Soal 4 (`🟡 Menengah–Susah`) — Struktur Cache Referensi Lemah dengan `Weak<T>`

Simulasikan sebuah `Arc<String>` yang mewakili data besar di memori, lalu simpan 1 `Weak<String>` ke dalam variabel `cadangan`. Cek apakah `cadangan.upgrade()` masih mengembalikan `Some(...)` sebelum dan sesudah `Arc` utamanya di-`drop()`.

<details><summary>💡 Petunjuk</summary>

Gunakan `Arc::downgrade(&utama)` untuk membuat `Weak<String>`, lalu `drop(utama)` untuk membuktikan memori langsung dibebaskan.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
use std::sync::{Arc, Weak};

fn main() {
    let utama = Arc::new(String::from("Dataset 500MB"));
    let cadangan: Weak<String> = Arc::downgrade(&utama);

    println!("Sebelum drop -> {:?}", cadangan.upgrade());
    drop(utama);
    println!("Sesudah drop -> {:?}", cadangan.upgrade()); // None!
}
```
</details>
