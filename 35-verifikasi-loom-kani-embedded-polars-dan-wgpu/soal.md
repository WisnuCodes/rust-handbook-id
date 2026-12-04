[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 35](./materi.md)

# 📝 Soal Latihan Bab 35: Verifikasi (`loom`/`kani`), Embedded, Polars, & `wgpu`

**Daftar Progres:**
- [ ] Soal 1 — Fungsi Aritmetika Bebas Overflow yang Siap Diverifikasi (`kani` Style) (`🟢 Mudah–Menengah`)
- [ ] Soal 2 — Buffer Berkapasitas Statis Tanpa Heap (`heapless` Style di Stack) (`🟡 Menengah`)
- [ ] Soal 3 — Simulasi Penyimpanan Columnar vs Row-Oriented (`polars` Concept) (`🟡 Menengah`)
- [ ] Soal 4 — Simulasi Dispatch Compute Shader Paralel Per Workgroup (`wgpu` Concept) (`🟡 Menengah`)
- [ ] Soal 5 — Memilih Alat Ekosistem Khusus (`loom`, `kani`, `embassy`, `polars`, `wgpu`) (`🟢 Mudah`)

---

## Soal 1 (`🟢 Mudah–Menengah`) — Penjumlahan Saturating & Midpoint Bebas Overflow

Implementasikan dua fungsi `u64` yang dijamin **tidak pernah panic/overflow** untuk nilai `u64` apa pun (`0..=u64::MAX`):
1. `fn rata_rata_aman(a: u64, b: u64) -> u64` tanpa mengubah ke `u128`.
2. `fn selisih_absolut(a: u64, b: u64) -> u64` tanpa risiko *underflow* saat `a < b`.

Uji di `main()` dengan nilai ekstrem `u64::MAX` dan `u64::MAX - 10`.

<details><summary>💡 Petunjuk</summary>

Untuk `rata_rata_aman`, gunakan rumus bitwise `(a & b) + ((a ^ b) >> 1)` (atau `a.midpoint(b)`). Untuk `selisih_absolut`, gunakan `a.abs_diff(b)` atau `if a >= b { a - b } else { b - a }`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
const fn rata_rata_aman(a: u64, b: u64) -> u64 {
    (a & b) + ((a ^ b) >> 1)
}

const fn selisih_absolut(a: u64, b: u64) -> u64 {
    a.abs_diff(b)
}

fn main() {
    let a = u64::MAX;
    let b = u64::MAX - 10;

    assert_eq!(rata_rata_aman(a, b), u64::MAX - 5);
    assert_eq!(selisih_absolut(b, a), 10);
    println!("Rata-rata aman: {}, Selisih: {}", rata_rata_aman(a, b), selisih_absolut(b, a));
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Simulasi `heapless::Vec<T, CAP>` Berbasis Stack Array

Di environment `#![no_std]` tanpa heap, kita sering membuat struktur mirip `heapless::Vec`. Buat `struct StackVec<T: Copy, const CAP: usize> { data: [Option<T>; CAP], len: usize }` dengan method:
- `fn new() -> Self`
- `fn push(&mut self, val: T) -> Result<(), &'static str>` (gagal jika penuh `len == CAP`)
- `fn as_slice(&self) -> &[Option<T>]`

Uji dengan kapasitas `CAP = 3` dan masukkan 4 item agar item ke-4 mengembalikan `Err`.

<details><summary>💡 Petunjuk</summary>

Array `[None; CAP]` dapat dibuat di `new()` selama `T: Copy` (atau dengan `const { None }` di Rust modern!).

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
struct StackVec<T: Copy, const CAP: usize> {
    data: [Option<T>; CAP],
    len: usize,
}

impl<T: Copy, const CAP: usize> StackVec<T, CAP> {
    fn new() -> Self {
        Self {
            data: [None; CAP],
            len: 0,
        }
    }

    fn push(&mut self, val: T) -> Result<(), &'static str> {
        if self.len >= CAP {
            return Err("Kapasitas StackVec penuh!");
        }
        self.data[self.len] = Some(val);
        self.len += 1;
        Ok(())
    }

    fn as_slice(&self) -> &[Option<T>] {
        &self.data[..self.len]
    }
}

fn main() {
    let mut sensor: StackVec<u16, 3> = StackVec::new();
    println!("Push 1: {:?}", sensor.push(100));
    println!("Push 2: {:?}", sensor.push(200));
    println!("Push 3: {:?}", sensor.push(300));
    println!("Push 4: {:?}", sensor.push(400));
    println!("Isi aktif: {:?}", sensor.as_slice());
}
```
</details>

---

## Soal 3 (`🟡 Menengah`) — Pemrosesan Kolom (`Columnar` Style ala Apache Arrow / Polars)

Buat struct `KolomPenjualan { kategori: Vec<&'static str>, omzet: Vec<u64> }` (menyimpan kolom secara terpisah dalam array kontinu agar ramah CPU cache, seperti konsep *columnar* di `polars`). Buat fungsi `fn total_omzet_kategori(tabel: &KolomPenjualan, target: &str) -> u64` yang menjumlahkan omzet hanya untuk kategori tertentu.

<details><summary>💡 Petunjuk</summary>

Pasangkan `tabel.kategori.iter().zip(&tabel.omzet)`, filter berdasarkan `*kat == target`, lalu `.sum()`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
struct KolomPenjualan {
    kategori: Vec<&'static str>,
    omzet: Vec<u64>,
}

fn total_omzet_kategori(tabel: &KolomPenjualan, target: &str) -> u64 {
    tabel
        .kategori
        .iter()
        .zip(&tabel.omzet)
        .filter(|(kat, _)| **kat == target)
        .map(|(_, nilai)| *nilai)
        .sum()
}

fn main() {
    let tabel = KolomPenjualan {
        kategori: vec!["Buku", "Elektronik", "Buku", "Makanan", "Buku"],
        omzet: vec![50_000, 1_500_000, 75_000, 30_000, 25_000],
    };

    let total_buku = total_omzet_kategori(&tabel, "Buku");
    println!("Total omzet Buku: Rp{}", total_buku);
    assert_eq!(total_buku, 150_000);
}
```
</details>

---

## Soal 4 (`🟡 Menengah`) — Simulasi Dispatch Kernel GPU Compute Shader (`wgpu`)

Di `wgpu`, pekerjaan GPU dibagi ke sejumlah **workgroup** (`workgroup_size = 4`, misalnya), dan setiap invocation menerima indeks global `global_id = workgroup_id * workgroup_size + local_id`.
Buat fungsi `fn jalankan_compute_simulasi(buffer: &mut [u32], workgroup_size: usize)` yang memanggil "kernel shader" `|idx, val| *val = (*val * 2) + (idx as u32)` untuk seluruh `global_id < buffer.len()`.

<details><summary>💡 Petunjuk</summary>

Hitung jumlah workgroup dengan `buffer.len().div_ceil(workgroup_size)`. Loop `wg in 0..num_wg` lalu `local in 0..workgroup_size`, cek `if global_id < buffer.len()` agar invocation berlebih di workgroup terakhir aman (*bounds guard*, persis seperti di WGSL!).

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
fn kernel_wgsl(idx: usize, val: &mut u32) {
    *val = (*val * 2) + (idx as u32);
}

fn jalankan_compute_simulasi(buffer: &mut [u32], workgroup_size: usize) {
    let jumlah_wg = buffer.len().div_ceil(workgroup_size);
    for wg in 0..jumlah_wg {
        for local in 0..workgroup_size {
            let global_id = wg * workgroup_size + local;
            if global_id < buffer.len() {
                kernel_wgsl(global_id, &mut buffer[global_id]);
            }
        }
    }
}

fn main() {
    let mut gpu_buf = vec![10, 20, 30, 40, 50]; // 5 elemen, workgroup_size=4 -> 2 workgroup
    jalankan_compute_simulasi(&mut gpu_buf, 4);
    println!("Buffer hasil GPU simulasi: {:?}", gpu_buf);
}
```
</details>

---

## Soal 5 (`🟢 Mudah`) — Menentukan Alat Spesialis Industri yang Tepat

Cocokkan 5 skenario industri berikut dengan crate/alat yang paling tepat dari Bab 35:
1. Memastikan kode `AtomicUsize` *lock-free* tidak memiliki bug *memory ordering* di urutan eksekusi thread mana pun.
2. Membuktikan secara matematis bahwa fungsi konversi biner tidak pernah *panic* untuk semua input `u64`.
3. Mengontrol sensor & LED secara asinkron di chip RP2040 tanpa sistem operasi dan tanpa heap.
4. Membaca dan mengagregasi file Parquet 5 juta baris dengan format kolom Apache Arrow.
5. Menjalankan shader paralel WGSL di Vulkan/Metal/DX12/WebGPU dari Rust.

<details><summary>💡 Petunjuk</summary>

Gunakan daftar lima teknologi utama pada Bab 35: `loom`, `kani`, `embassy`, `polars`, `wgpu`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

1. Uji seluruh *interleaving* thread & memory ordering -> **`loom`**
2. Pembuktian matematis bebas *panic*/*overflow* -> **`kani`**
3. Async embedded `#![no_std]` mikrokontroler -> **`embassy`** (bersama `heapless` & `defmt`)
4. Pengolahan DataFrame & Parquet berkecepatan tinggi -> **`polars`**
5. GPU Compute & Graphics lintas platform -> **`wgpu`**

</details>

---

<div align="center">

⬅️ [Kembali ke Materi Bab 35](./materi.md) · [🏠 Daftar Isi](../README.md)

</div>
