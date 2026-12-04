[🏠 Daftar Isi](../README.md) · [⬅️ Bab 34](../34-tower-joinset-const-eval-dan-pgo/materi.md) · [📝 Latihan Soal Bab 35](./soal.md)

# 🛡️ Bab 35: Verifikasi Formal (`loom` & `kani`), Embedded (`embassy`), Data (`polars`), & GPU (`wgpu`)

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 34](../34-tower-joinset-const-eval-dan-pgo/materi.md)** sekaligus menjadi kelanjutan praktis dari `#![no_std]` di [Bab 24](../24-proc-macro-build-script-no-std-dan-wasm/materi.md) dan audit memori Miri di [Bab 26](../26-unsafe-lanjutan-maybeuninit-unsafecell-dan-miri/materi.md). Selanjutnya kita memperbarui wawasan ke fitur bahasa terbaru **Rust Edition 2024** di [Bab 36](../36-edition-2024-cancellation-safety-dan-rustls-quic/materi.md).
>
> **Fokus Pembahasan:**  
> Bab penutup spesialisasi industri ini membahas alat verifikasi matematis untuk kode kritis (*mission-critical*), serta cuplikan arsitektur nyata di tiga domain besar Rust modern: **Embedded Real-Time**, **Data Engineering**, dan **GPU Compute**.

---

## 1. Pengujian Konkurensi `loom` & Verifikasi Formal `kani`

Tes multi-thread biasa hanya menjalankan **satu** urutan penjadwalan thread acak, sehingga bug langka (*race condition* yang hanya muncul 1 dari 100.000 eksekusi) sering lolos.

| Alat | Metode Verifikasi | Target Kegunaan |
| :--- | :--- | :--- |
| **`loom`** | Mengeksplorasi **semua kemungkinan interleaving thread & memory ordering (`Acquire`/`Release`/`Relaxed`)** secara sistematis | Menguji struktur data *lock-free*, `Atomic*`, dan primitif `unsafe` multi-thread |
| **`kani` (AWS)** | **Model Checker matematis** (symbolic execution) yang membuktikan suatu fungsi bebas *panic*, *overflow*, dan *Undefined Behavior* untuk **seluruh input yang mungkin** | Mengaudit parser kritis, kriptografi, smart contract, dan fungsi `unsafe` |

### Contoh `loom`: Menangkap Bug Memory Ordering

```rust,ignore
use loom::sync::atomic::{AtomicUsize, Ordering};
use loom::sync::Arc;
use loom::thread;

#[test]
fn uji_semua_interleaving_atomic() {
    loom::model(|| {
        let counter = Arc::new(AtomicUsize::new(0));
        let c1 = counter.clone();
        let c2 = counter.clone();

        let t1 = thread::spawn(move || c1.fetch_add(1, Ordering::SeqCst));
        let t2 = thread::spawn(move || c2.fetch_add(1, Ordering::SeqCst));

        t1.join().unwrap();
        t2.join().unwrap();
        assert_eq!(counter.load(Ordering::SeqCst), 2);
    });
}
```

### Contoh `kani`: Pembuktian Matematis Bebas Panic

```rust,ignore
#[kani::proof]
fn buktikan_rata_rata_tidak_pernah_overflow() {
    let a: u32 = kani::any(); // Menguji SEMUA kombinasi 2^32 * 2^32 nilai!
    let b: u32 = kani::any();
    // Rumus `(a + b) / 2` akan gagal diverifikasi karena bisa overflow!
    // Rumus aman yang lolos bukti matematis:
    let rata = a / 2 + b / 2 + (a % 2 + b % 2) / 2;
    assert!(rata >= a.min(b) && rata <= a.max(b));
}
```

> [!TIP]
> Meskipun `kani` dipakai pada audit formal, **rumus anti-overflow** seperti `(a & b) + ((a ^ b) >> 1)` atau `a.midpoint(b)` (metode standar integer sejak Rust 1.85 / atau `(a / 2) + (b / 2) + ...`) dapat langsung kita terapkan dan uji di Rust standar!

---

## 2. Embedded Real-Time Async: `embassy` & `heapless`

Di mikrokontroler (`STM32`, `RP2040`, `ESP32`) tanpa OS dan tanpa allocator heap (`#![no_std]`), **`embassy`** memungkinkan kita menulis kode I/O perangkat keras dengan `async/await` super hemat daya (CPU otomatis masuk mode *sleep* saat menunggu timer/interrupt):

```rust,ignore
#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use heapless::Vec; // Vec berkapasitas statis di stack tanpa allocator heap!

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    // Menyimpan hingga 16 pembacaan sensor tanpa alloc crate
    let mut riwayat: Vec<u16, 16> = Vec::new();
    let _ = riwayat.push(420);

    loop {
        // Mengirim sinyal kedip LED lalu menidurkan CPU selama 500ms
        Timer::after(Duration::from_millis(500)).await;
    }
}
```

> [!NOTE]
> Untuk logging di mikrokontroler, ekosistem embedded Rust memakai **`defmt`** (*deferred formatting*): mikrokontroler hanya mengirim ID string + byte mentah lewat debugger probe, lalu komputer host yang memformat teksnya sehingga ukuran flash hampir tidak terbebani.

---

## 3. Data Engineering Berkecepatan Tinggi: `polars` (Arrow / Parquet)

Saat mengolah jutaan baris data CSV/Parquet di Rust, **`polars`** menyimpan data secara **kolom (*columnar Apache Arrow*)** dan mengeksekusi query secara *lazy*, paralel (SIMD + multi-core), serta jauh lebih cepat daripada mengiterasi `Vec<Record>` satu per satu:

```rust,ignore
use polars::prelude::*;

fn analisis_penjualan() -> PolarsResult<()> {
    let df = LazyCsvReader::new("transaksi.csv")
        .finish()?
        .filter(col("nominal").gt(lit(100_000)))
        .group_by([col("kategori")])
        .agg([
            col("nominal").sum().alias("total_omzet"),
            col("id").count().alias("jumlah_transaksi"),
        ])
        .sort(["total_omzet"], SortMultipleOptions::default())
        .collect()?; // Eksekusi query plan yang sudah dioptimasi!

    println!("{}", df);
    Ok(())
}
```

---

## 4. GPU Compute & Graphics Pipeline: `wgpu`

**`wgpu`** adalah implementasi WebGPU murni Rust yang berjalan lintas *Vulkan* (Linux/Windows/Android), *Metal* (macOS/iOS), *DX12* (Windows), hingga browser *WebAssembly*. Selain render 3D, `wgpu` sangat populer untuk **GPGPU Compute Shader** menggunakan bahasa shader **WGSL**:

```wgsl
// Contoh shader WGSL (shader.wgsl): mengalikan setiap elemen buffer dengan 2 secara paralel di GPU
@group(0) @binding(0) var<storage, read_write> data: array<u32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let idx = id.x;
    if (idx < arrayLength(&data)) {
        data[idx] = data[idx] * 2u;
    }
}
```

Alur eksekusi dari sisi Rust (`wgpu`):
1. Inisialisasi `Instance` -> `Adapter` -> `Device` & `Queue`.
2. Buat `Buffer` GPU (`STORAGE | COPY_DST | COPY_SRC`) dan salin input slice via `bytemuck::cast_slice(&input)`.
3. Muat shader WGSL ke `ComputePipeline`, ikat buffer via `BindGroup`, lalu kirim perintah `dispatch_workgroups(...)` ke `queue.submit(...)`.

### Simulasi Safe Integer Midpoint (Tanpa Overflow) di Pure Rust

```rust
// Rumus midpoint bebas overflow yang dapat dibuktikan benar untuk SEMUA u32!
const fn midpoint_aman(a: u32, b: u32) -> u32 {
    (a & b) + ((a ^ b) >> 1)
}

fn main() {
    // Kasus yang akan PANIC jika memakai `(a + b) / 2`:
    let x = u32::MAX;
    let y = u32::MAX - 2;
    println!("Midpoint aman({}, {}) = {}", x, y, midpoint_aman(x, y));
    assert_eq!(midpoint_aman(x, y), u32::MAX - 1);
}
```

---

<div align="center">

⬅️ [Bab 34: Tower Service, JoinSet, Const Eval & PGO](../34-tower-joinset-const-eval-dan-pgo/materi.md) · [📝 Kerjakan Soal Bab 35](./soal.md) · [Bab 36: Edition 2024, Cancellation Safety & `rustls`/QUIC ➡️](../36-edition-2024-cancellation-safety-dan-rustls-quic/materi.md)

</div>
