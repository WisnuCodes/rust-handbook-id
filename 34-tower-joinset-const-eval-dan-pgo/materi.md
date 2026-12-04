[🏠 Daftar Isi](../README.md) · [⬅️ Bab 33](../33-systems-allocator-mmap-dan-panic-internals/materi.md) · [📝 Latihan Soal Bab 34](./soal.md)

# ⚡ Bab 34: `tower::Service`, `JoinSet`, `const` Evaluation, Orphan Rule, & PGO

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 33](../33-systems-allocator-mmap-dan-panic-internals/materi.md)** sekaligus membedah lapisan internal di balik `axum`/`tokio` dari [Bab 18](../18-concurrency-lanjutan-dan-async-praktis/materi.md) & [Bab 22](../22-networking-web-api-database-dan-logging/materi.md) dan *Newtype* di [Bab 15](../15-fitur-lanjutan-type-system-dan-unsafe/materi.md). Berikutnya di [Bab 35](../35-verifikasi-loom-kani-embedded-polars-dan-wgpu/materi.md), kita masuk ke verifikasi formal & domain industri khusus.
>
> **Fokus Pembahasan:**  
> Bab ini menjembatani celah antara memahami sintaks Rust dengan memahami **arsitektur crate ekosistem produksi**: bagaimana middleware di `axum`/`tonic` bekerja lewat `tower::Service`, *structured concurrency* `JoinSet`, komputasi *compile-time* `const`, aturan *Orphan Rule*, hingga optimasi kompilasi **PGO**.

---

## 1. Pola Middleware Universal: `tower::Service` & `tower::Layer`

Di balik `axum`, `tonic`, dan `hyper`, ada satu trait pemersatu yang sangat elegan dari crate **`tower`**: **`Service<Request>`**.

Secara konseptual, `Service` hanyalah sebuah fungsi asinkron dari `Request` menjadi `Result<Response, Error>`, yang dapat **dibungkus berlapis-lapis (*middleware*)** secara modular dengan trait `Layer`:

```rust,ignore
use std::task::{Context, Poll};
use tower::{Layer, Service};

// Pola konseptual: Wrapper Service untuk mencatat setiap request masuk
#[derive(Clone)]
struct LoggingService<S> {
    inner: S,
}

impl<S, Req> Service<Req> for LoggingService<S>
where
    S: Service<Req>,
    Req: std::fmt::Debug,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = S::Future;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx) // Cek backpressure service di dalamnya!
    }

    fn call(&mut self, req: Req) -> Self::Future {
        println!("[TOWER LOG] Request masuk: {:?}", req);
        self.inner.call(req)
    }
}
```

> [!TIP]
> Keunggulan terbesar `tower`: middleware seperti *Timeout*, *RateLimit*, *Retry*, dan *Load Shedding* yang ditulis di `tower` **langsung bisa dipakai di `axum` maupun gRPC `tonic`** tanpa menulis ulang satu baris pun!

---

## 2. Structured Concurrency (`tokio::task::JoinSet` & `io_uring`)

Menjalankan `tokio::spawn` di dalam loop tanpa menyimpan handle-nya dapat menyebabkan **task leak** (task terus berjalan walau request induk sudah dibatalkan).

Gunakan **`tokio::task::JoinSet`** untuk meluncurkan banyak task dinamis yang **otomatis dibatalkan (di-abort)** jika `JoinSet` di-*drop*:

```rust,ignore
use tokio::task::JoinSet;

async fn proses_semua_url(urls: Vec<&'static str>) -> Vec<String> {
    let mut set = JoinSet::new();

    for url in urls {
        set.spawn(async move {
            format!("Selesai fetch: {}", url)
        });
    }

    let mut hasil = Vec::new();
    // Panen hasil segera begitu ada SATU task yang selesai duluan!
    while let Some(res) = set.join_next().await {
        if let Ok(teks) = res {
            hasil.push(teks);
        }
    }
    hasil
}
```

### Catatan Tentang Async File I/O & `io_uring`
Di Linux/Windows standar, `tokio::fs` sebenarnya menjalankan operasi file I/O sinkron di atas *blocking thread pool* (`spawn_blocking`) karena API file POSIX klasik tidak benar-benar non-blocking. Untuk server database atau file-server Linux dengan puluhan ribu IOPS per detik, crate **`tokio-uring`** atau **`compio`** memanfaatkan antarmuka kernel **`io_uring`** untuk async disk & network I/O murni tanpa context-switch thread!

---

## 3. Komputasi Compile-Time: `const fn` & Inline `const { ... }`

Setiap hitungan yang bergantung pada nilai tetap dapat dipindahkan ke waktu kompilasi menggunakan `const fn` dan **inline `const` blocks** (stabil sejak Rust 1.79). Hasilnya tertanam langsung sebagai konstanta biner — **nol biaya CPU saat program berjalan**!

```rust
const fn buat_tabel_kuadrat<const N: usize>() -> [u32; N] {
    let mut tabel = [0; N];
    let mut i = 0;
    while i < N {
        // Catatan: di const fn, gunakan `while` alih-alih `for` iterator!
        tabel[i] = (i * i) as u32;
        i += 1;
    }
    tabel
}

const TABEL_KUADRAT: [u32; 8] = buat_tabel_kuadrat();

fn main() {
    // Inline const block: dihitung 100% saat compile time, dijamin gagal compile jika overflow!
    let batas_detik = const { 24 * 60 * 60 };

    println!("Tabel kuadrat[5] = {}", TABEL_KUADRAT[5]);
    println!("Detik per hari   = {}", batas_detik);
}
```

---

## 4. Trait Coherence & Orphan Rule (`E0117`)

Mengapa Rust melarang kita menulis `impl Display for Vec<String>`? Karena aturan **Coherence / Orphan Rule**:

> **Aturan Orphan Rule:** Kamu hanya boleh mengimplementasikan trait `T` untuk tipe `S` jika **minimal salah satu** (`T` *atau* `S`) didefinisikan di dalam **crate milikmu sendiri**!

Jika diizinkan, dua crate pihak ketiga bisa sama-sama mengimplementasikan `Display` untuk `Vec<String>`, dan ketika digabungkan dalam 1 aplikasi, compiler tidak tahu implementasi mana yang sah.

### Cara Sah Mengatasinya (Pola Newtype)

```rust
use std::fmt;

// `Vec<String>` dan `fmt::Display` keduanya milik std (asing),
// maka bungkus dengan Newtype struct milik kita sendiri:
struct DaftarCetak(Vec<String>);

impl fmt::Display for DaftarCetak {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join(" | "))
    }
}

fn main() {
    let daftar = DaftarCetak(vec!["Rust".into(), "Cargo".into(), "Clippy".into()]);
    println!("Tampilan: {}", daftar);
}
```

---

## 5. Profile-Guided Optimization (`PGO`) untuk Performa Maksimal

Even dengan `cargo build --release`, compiler LLVM harus *menebak* cabang `if` mana yang paling sering diambil di dunia nyata. **PGO** memberi tahu compiler berdasarkan data rekaman eksekusi nyata (*hot path* vs *cold path*):

```bash
cargo install cargo-pgo

# 1. Build binary dengan instrumentasi perekam profil
cargo pgo build

# 2. Jalankan binary dengan skenario beban kerja nyata (menghasilkan .profdata)
./target/x86_64-unknown-linux-gnu/release/aplikasi_ku --benchmark-beban

# 3. Compile ulang binary final dengan optimasi berbasis data profil (+10-20% speedup!)
cargo pgo optimize
```

---

<div align="center">

⬅️ [Bab 33: Systems — Allocator, Mmap & Panic Internals](../33-systems-allocator-mmap-dan-panic-internals/materi.md) · [📝 Kerjakan Soal Bab 34](./soal.md) · [Bab 35: Verifikasi (`loom`/`kani`), Embedded, Polars & `wgpu` ➡️](../35-verifikasi-loom-kani-embedded-polars-dan-wgpu/materi.md)

</div>
