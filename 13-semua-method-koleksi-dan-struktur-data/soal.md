[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 13](./materi.md) · [➡️ Materi Bab 14](../14-trait-standar-dan-operator-overloading/materi.md)

# 📝 Soal Latihan Bab 13: Struktur Data & Method Koleksi

**Daftar Progres:**
- [ ] Soal 1 — Simulasi Antrean Kasir dengan `VecDeque` (`🟢 Mudah`)
- [ ] Soal 2 — Analisis Tag Artikel dengan `HashSet` (`🟡 Menengah`)
- [ ] Soal 3 — Rentang Harga dengan `BTreeMap` (`🟡 Menengah`)
- [ ] Soal 4 — Antrean Tugas Berprioritas dengan `BinaryHeap` (`🟡 Menengah–Susah`)
- [ ] Soal 5 — Top-K Terkecil dengan `BinaryHeap<Reverse<i32>>` (`🔴 Susah`)

---

## Soal 1 (`🟢 Mudah`) — Simulasi Antrean Kasir dengan `VecDeque`

Buat fungsi `simulasi_antrean(perintah: &[&str]) -> Vec<String>`:
- `"DATANG <nama>"` -> masuk belakang (`push_back`)
- `"VIP <nama>"` -> masuk depan (`push_front`)
- `"LAYANI"` -> keluarkan 1 orang dari depan (`pop_front`) dan catat ke output.

<details><summary>💡 Petunjuk</summary>

Gunakan `.strip_prefix("DATANG ")` dan `.strip_prefix("VIP ")` untuk mengambil nama secara aman tanpa slicing manual.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
use std::collections::VecDeque;

fn simulasi_antrean(perintah: &[&str]) -> Vec<String> {
    let mut antrean = VecDeque::new();
    let mut terlayani = Vec::new();

    for cmd in perintah {
        if let Some(nama) = cmd.strip_prefix("DATANG ") {
            antrean.push_back(nama.to_string());
        } else if let Some(nama) = cmd.strip_prefix("VIP ") {
            antrean.push_front(nama.to_string());
        } else if *cmd == "LAYANI" {
            if let Some(orang) = antrean.pop_front() {
                terlayani.push(orang);
            }
        }
    }
    terlayani
}

fn main() {
    let urutan = simulasi_antrean(&["DATANG Budi", "DATANG Ani", "VIP Citra", "LAYANI", "LAYANI"]);
    println!("{:?}", urutan); // ["Citra", "Budi"]
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Analisis Tag Artikel dengan `HashSet`

Diberikan Tag A `["rust", "backend", "api", "sistem"]` dan Tag B `["rust", "web", "api", "wasm"]`. Temukan tag yang sama (`intersection`), gabungan (`union`), dan yang hanya ada di salah satu (`symmetric_difference`).

<details><summary>💡 Petunjuk</summary>

Setiap method operasi himpunan `HashSet` mengembalikan iterator `&T`, jadi tambahkan `.copied().collect()`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::collections::HashSet;

fn main() {
    let a = HashSet::from(["rust", "backend", "api", "sistem"]);
    let b = HashSet::from(["rust", "web", "api", "wasm"]);

    let sama: Vec<_> = a.intersection(&b).copied().collect();
    let gabungan: Vec<_> = a.union(&b).copied().collect();
    let eksklusif: Vec<_> = a.symmetric_difference(&b).copied().collect();

    println!("Sama: {:?}\nGabungan: {:?}\nEksklusif: {:?}", sama, gabungan, eksklusif);
}
```
</details>

---

## Soal 3 (`🟡 Menengah`) — Rentang Harga dengan `BTreeMap` & `.range()`

Simpan `(harga_u32, nama_produk)` ke `BTreeMap<u32, &str>`, lalu tampilkan semua produk dengan harga `20_000..=75_000`.

<details><summary>💡 Petunjuk</summary>

Panggil `katalog.range(20_000..=75_000)` langsung di dalam `for (harga, nama) in ...`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
use std::collections::BTreeMap;

fn main() {
    let katalog = BTreeMap::from([
        (15_000, "Pena"),
        (35_000, "Buku Tulis"),
        (75_000, "Mousepad"),
        (120_000, "Keyboard"),
        (50_000, "Kabel USB-C"),
    ]);

    for (harga, nama) in katalog.range(20_000..=75_000) {
        println!("- {nama}: Rp{harga}");
    }
}
```
</details>

---

## Soal 4 (`🟡 Menengah–Susah`) — Antrean Tugas Berprioritas dengan `BinaryHeap`

Buat `struct Tugas { prioritas: u8, nama: String }` dan implementasikan `Ord` & `PartialOrd` agar `prioritas` tertinggi selalu keluar duluan dari `BinaryHeap`.

<details><summary>💡 Petunjuk</summary>

Implementasikan `self.prioritas.cmp(&other.prioritas)` di dalam `impl Ord for Tugas` (dan `Some(self.cmp(other))` pada `PartialOrd`).

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Debug, Eq, PartialEq)]
struct Tugas {
    prioritas: u8,
    nama: String,
}

impl Ord for Tugas {
    fn cmp(&self, other: &Self) -> Ordering {
        self.prioritas
            .cmp(&other.prioritas)
            .then_with(|| other.nama.cmp(&self.nama))
    }
}

impl PartialOrd for Tugas {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn main() {
    let mut antrean = BinaryHeap::new();
    antrean.push(Tugas { prioritas: 2, nama: "Rapikan log".into() });
    antrean.push(Tugas { prioritas: 10, nama: "Perbaiki server down".into() });
    antrean.push(Tugas { prioritas: 5, nama: "Review PR".into() });

    while let Some(t) = antrean.pop() {
        println!("[P{}] {}", t.prioritas, t.nama);
    }
}
```
</details>

---

## Soal 5 (`🔴 Susah`) — Top-K Terkecil dengan `BinaryHeap<Reverse<i32>>`

Ambil **3 angka terkecil** secara berurutan dari `[40, 5, 99, 12, 3, 27, 8, 15]` menggunakan `BinaryHeap` + `Reverse` tanpa memanggil `.sort()`.

<details><summary>💡 Petunjuk</summary>

Kumpulkan slice menjadi `BinaryHeap<Reverse<i32>>` dengan `.map(Reverse).collect()`, lalu `.pop()` sebanyak `k` kali.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn top_k_terkecil(data: &[i32], k: usize) -> Vec<i32> {
    let mut min_heap: BinaryHeap<Reverse<i32>> = data.iter().copied().map(Reverse).collect();
    let mut hasil = Vec::with_capacity(k);

    for _ in 0..k {
        if let Some(Reverse(val)) = min_heap.pop() {
            hasil.push(val);
        }
    }
    hasil
}

fn main() {
    let angka = [40, 5, 99, 12, 3, 27, 8, 15];
    println!("{:?}", top_k_terkecil(&angka, 3)); // [3, 5, 8]
}
```
</details>

---

<div align="center">

⬅️ [Materi Bab 13](./materi.md) · ➡️ [Bab 14: Standard Library Traits & Operator Overloading](../14-trait-standar-dan-operator-overloading/materi.md)

</div>
