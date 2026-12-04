[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 32](./materi.md)

# 📝 Soal Latihan Bab 32: Observability, Cache, Zero-Copy, SIMD, & GUI/ECS

**Daftar Progres:**
- [ ] Soal 1 — Pola Auto-Vectorization Penjumlahan Dot Product Aman (`🟢 Mudah–Menengah`)
- [ ] Soal 2 — Simulasi Cache In-Memory dengan TTL (Pola Cache-Aside Redis) (`🟡 Menengah`)
- [ ] Soal 3 — Desain Arsitektur Mini ECS Menggunakan `Vec<Option<T>>` (`🟡 Menengah–Susah`)
- [ ] Soal 4 — Pemetaan Alat Observability & Format Serialisasi (`🟢 Mudah`)
- [ ] Soal 5 — Simulasi Pencatat Metrics Counter & Latency Histogram Sederhana (`🟡 Menengah`)

---

## Soal 1 (`🟢 Mudah–Menengah`) — Dot Product Ramah Auto-Vectorization

Buat fungsi `fn dot_product(a: &[f32], b: &[f32]) -> f32` menggunakan `.iter().zip(...)` tanpa indexing manual (`a[i]`) sehingga compiler Rust bisa menghilangkan pengecekan batas (*bounds check*) dan mengoptimasinya memakai instruksi SIMD CPU saat `--release`.

<details><summary>💡 Petunjuk</summary>

Gabungkan `a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
fn dot_product(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

fn main() {
    let v1 = [1.0_f32, 2.0, 3.0, 4.0];
    let v2 = [5.0_f32, 6.0, 7.0, 8.0];
    let hasil = dot_product(&v1, &v2);
    println!("Dot product = {}", hasil); // 1*5 + 2*6 + 3*7 + 4*8 = 70.0
    assert!((hasil - 70.0).abs() < f32::EPSILON);
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Pola Cache-Aside dengan TTL Berbasis `Instant`

Implementasikan struct `CacheTtl` di atas `HashMap<String, (String, Instant)>` dengan dua method:
- `fn set(&mut self, kunci: &str, nilai: &str, ttl: Duration)`
- `fn get(&mut self, kunci: &str) -> Option<&str>`: mengembalikan `None` (dan menghapus entri jika sudah kedaluwarsa `Instant::now() >= batas`).

<details><summary>💡 Petunjuk</summary>

Cek dulu apakah entri ada dan masih berlaku (`Instant::now() < exp`). Jika sudah kedaluwarsa, panggil `self.data.remove(kunci)` lalu kembalikan `None`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::collections::HashMap;
use std::time::{Duration, Instant};

struct CacheTtl {
    data: HashMap<String, (String, Instant)>,
}

impl CacheTtl {
    fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }

    fn set(&mut self, kunci: &str, nilai: &str, ttl: Duration) {
        self.data
            .insert(kunci.to_string(), (nilai.to_string(), Instant::now() + ttl));
    }

    fn get(&mut self, kunci: &str) -> Option<&str> {
        let kadaluarsa = self
            .data
            .get(kunci)
            .map(|(_, exp)| Instant::now() >= *exp)?;
        if kadaluarsa {
            self.data.remove(kunci);
            return None;
        }
        self.data.get(kunci).map(|(v, _)| v.as_str())
    }
}

fn main() {
    let mut cache = CacheTtl::new();
    cache.set("token", "abc-123", Duration::from_millis(20));
    println!("Langsung baca: {:?}", cache.get("token"));

    std::thread::sleep(Duration::from_millis(30));
    println!("Setelah TTL habis: {:?}", cache.get("token"));
}
```
</details>

---

## Soal 3 (`🟡 Menengah–Susah`) — Mini ECS (`Posisi`, `Kecepatan`, & `sistem_gerak`)

Simulasikan cara kerja *Entity-Component-System* di `std`:
- Buat `struct Posisi { x: f32, y: f32 }` dan `struct Kecepatan { dx: f32, dy: f32 }`.
- Simpan komponen tiap entity dalam `Vec<Option<Posisi>>` dan `Vec<Option<Kecepatan>>` (di mana indeks `usize` adalah Entity ID).
- Buat fungsi `fn sistem_gerak(pos: &mut [Option<Posisi>], kec: &[Option<Kecepatan>], dt: f32)` yang hanya memperbarui entity jika kedua komponennya `Some`. Uji dengan 2 entity (hanya 1 yang punya komponen `Kecepatan`).

<details><summary>💡 Petunjuk</summary>

Gunakan `pos.iter_mut().zip(kec.iter())`, lalu cocokkan `(Some(p), Some(k))`. Entity statis yang hanya punya `Posisi` tanpa `Kecepatan` otomatis tidak bergerak!

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
#[derive(Debug)]
struct Posisi {
    x: f32,
    y: f32,
}

#[derive(Debug)]
struct Kecepatan {
    dx: f32,
    dy: f32,
}

fn sistem_gerak(posisi: &mut [Option<Posisi>], kecepatan: &[Option<Kecepatan>], dt: f32) {
    for (opt_p, opt_k) in posisi.iter_mut().zip(kecepatan.iter()) {
        if let (Some(p), Some(k)) = (opt_p, opt_k) {
            p.x += k.dx * dt;
            p.y += k.dy * dt;
        }
    }
}

fn main() {
    // Entity 0: Pemain (punya Posisi & Kecepatan)
    // Entity 1: Tembok (hanya punya Posisi)
    let mut posisi = vec![
        Some(Posisi { x: 0.0, y: 0.0 }),
        Some(Posisi { x: 10.0, y: 5.0 }),
    ];
    let kecepatan = vec![Some(Kecepatan { dx: 4.0, dy: -2.0 }), None];

    sistem_gerak(&mut posisi, &kecepatan, 0.5);
    println!("Posisi setelah dt=0.5: {:?}", posisi);
}
```
</details>

---

## Soal 4 (`🟢 Mudah`) — Memilih Teknologi Ekosistem yang Tepat

Pilih crate/teknologi yang paling cocok untuk masing-masing kebutuhan berikut:
1. Serialisasi biner *zero-copy* agar data cache berjuta struct langsung terbaca tanpa parsing ke heap.
2. Serialisasi biner sangat kecil untuk mikrokontroler `#![no_std]`.
3. Aplikasi desktop berbasis frontend web (HTML/CSS/JS) dengan backend Rust ringan.
4. Aplikasi desktop GUI *immediate-mode* 100% kode Rust.

<details><summary>💡 Petunjuk</summary>

Bandingkan peran `rkyv`, `postcard`, `tauri`, dan `egui`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

1. *Zero-copy deserialization* -> **`rkyv`**
2. Format ringkas untuk `#![no_std]` / embedded -> **`postcard`**
3. Desktop app UI web + backend Rust -> **`tauri`**
4. GUI *immediate-mode* 100% Rust -> **`egui`** (bersama `eframe`)

</details>

---

## Soal 5 (`🟡 Menengah`) — Pencatat Counter & Rata-rata Latency Sederhana

Buat struct `MetrikEndpoint` menggunakan `HashMap<String, u64>` untuk menghitung total hit per endpoint dan `Vec<u64>` untuk menyimpan sampel latency (ms). Buat method `catat(endpoint: &str, latency_ms: u64)` dan `ringkasan()` yang mencetak total hit per endpoint serta latency rata-rata dan maksimum.

<details><summary>💡 Petunjuk</summary>

Gunakan `*self.hits.entry(endpoint.to_string()).or_insert(0) += 1;` untuk counter dan `.iter().max()` untuk latency maksimum.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

```rust
use std::collections::HashMap;

struct MetrikEndpoint {
    hits: HashMap<String, u64>,
    latencies_ms: Vec<u64>,
}

impl MetrikEndpoint {
    fn new() -> Self {
        Self {
            hits: HashMap::new(),
            latencies_ms: Vec::new(),
        }
    }

    fn catat(&mut self, endpoint: &str, latency_ms: u64) {
        *self.hits.entry(endpoint.to_string()).or_insert(0) += 1;
        self.latencies_ms.push(latency_ms);
    }

    fn ringkasan(&self) {
        println!("Hits per endpoint: {:?}", self.hits);
        if !self.latencies_ms.is_empty() {
            let total: u64 = self.latencies_ms.iter().sum();
            let avg = total as f64 / self.latencies_ms.len() as f64;
            let maks = self.latencies_ms.iter().max().copied().unwrap_or(0);
            println!("Latency rata-rata: {:.2}ms | Maks: {}ms", avg, maks);
        }
    }
}

fn main() {
    let mut m = MetrikEndpoint::new();
    m.catat("/api/users", 12);
    m.catat("/api/users", 18);
    m.catat("/api/orders", 45);
    m.ringkasan();
}
```
</details>

---

<div align="center">

⬅️ [Kembali ke Materi Bab 32](./materi.md) · [🏠 Daftar Isi](../README.md)

</div>
