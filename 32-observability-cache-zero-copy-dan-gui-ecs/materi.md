[🏠 Daftar Isi](../README.md) · [⬅️ Bab 31](../31-fuzzing-mutation-profiling-dan-cargo-internals/materi.md) · [📝 Latihan Soal Bab 32](./soal.md)

# 🚀 Bab 32: Observability, Cache/Broker, Zero-Copy, SIMD, & GUI/ECS

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 31](../31-fuzzing-mutation-profiling-dan-cargo-internals/materi.md)** sekaligus melengkapi arsitektur web/observability dari [Bab 22](../22-networking-web-api-database-dan-logging/materi.md) dan peta ekosistem dari [Bab 24](../24-proc-macro-build-script-no-std-dan-wasm/materi.md). Setelah mengenal Redis, `rkyv`, SIMD, `egui`, & `bevy`, kita menyelami pemrograman tingkat sistem OS di [Bab 33](../33-systems-allocator-mmap-dan-panic-internals/materi.md).
>
> **Fokus Pembahasan:**  
> Bab penutup ini merangkum pola dan arsitektur ekosistem Rust untuk kebutuhan produksi skala besar dan antarmuka interaktif: metrik **Prometheus & OpenTelemetry**, **Redis & Message Broker**, serialisasi *zero-copy* **`rkyv`** & **`postcard`**, optimasi **SIMD**, serta contoh nyata kode **GUI (`egui`)** dan **Game ECS (`bevy`)**.

---

## 1. Observability Lengkap: Metrics (Prometheus) & OpenTelemetry

Di [Bab 22](../22-networking-web-api-database-dan-logging/materi.md), kita membahas logging terstruktur menggunakan `tracing`. Di produksi, layanan backend juga memancarkan **Metrics** dan **Distributed Traces**:

| Pilar Observability | Crate Populer di Rust | Kegunaan Utama |
| :--- | :--- | :--- |
| **Logging & Span Lokal** | `tracing` + `tracing-subscriber` | Log JSON terstruktur dengan `request_id` |
| **Metrics** | `metrics` + `metrics-exporter-prometheus` | Counter (`http_requests_total`), Gauge (`active_connections`), Histogram (`latency_ms`) di endpoint `/metrics` |
| **Distributed Tracing** | `opentelemetry` + `tracing-opentelemetry` | Mengirim trace antar-microservice ke Jaeger / Grafana Tempo |

```rust,ignore
// Contoh penggunaan fasad `metrics` untuk instrumentasi endpoint API
use metrics::{counter, histogram};
use std::time::Instant;

async fn tangani_request(path: &str) {
    let mulai = Instant::now();
    counter!("http_requests_total", "path" => path.to_string()).increment(1);

    // ... proses bisnis ...

    histogram!("http_request_duration_seconds", "path" => path.to_string())
        .record(mulai.elapsed().as_secs_f64());
}
```

---

## 2. Caching (Redis) & Message Broker (NATS / RabbitMQ)

### A. Redis dengan `redis-rs` (Async + TTL)

```rust,ignore
use redis::AsyncCommands;

async fn ambil_atau_cache_profil(user_id: u64) -> redis::RedisResult<String> {
    let client = redis::Client::open("redis://127.0.0.1/")?;
    let mut con = client.get_multiplexed_async_connection().await?;
    let kunci = format!("profil:{}", user_id);

    if let Some(cache) = con.get::<_, Option<String>>(&kunci).await? {
        return Ok(cache);
    }

    let data_baru = format!("{{\"id\":{},\"nama\":\"Rustacean\"}}", user_id);
    // Simpan dengan TTL 60 detik
    let _: () = con.set_ex(&kunci, &data_baru, 60).await?;
    Ok(data_baru)
}
```

### B. Message Broker (`async-nats` / `lapin` RabbitMQ / `rdkafka`)
Untuk komunikasi asinkron antar-servis (antrean job, event-driven):
- **`async-nats`**: super ringan, cocok untuk pub/sub dan JetStream dengan latency sub-milidetik.
- **`lapin`**: client async resmi populer untuk **RabbitMQ** (AMQP).
- **`rdkafka`**: binding performa tinggi ke `librdkafka` untuk **Apache Kafka**.

---

## 3. Binary Zero-Copy (`rkyv` & `postcard`) & SIMD

### A. Zero-Copy Deserialization dengan `rkyv` & Format Ringkas `postcard`
Berbeda dari `serde_json` yang harus mem-parsing seluruh teks ke objek `String`/`Vec` baru di heap, **`rkyv`** menyimpan representasi biner yang tata letak memorinya langsung bisa di-cast menjadi struct *read-only* (**nol alokasi saat membaca**)! Sementara **`postcard`** adalah format biner super kompak berbasis `serde` untuk `#![no_std]` dan jaringan IoT.

```rust,ignore
use rkyv::{Archive, Deserialize, Serialize};

#[derive(Archive, Serialize, Deserialize, Debug)]
struct PaketSkor {
    id: u32,
    skor: Vec<u16>,
}

fn demo_rkyv() {
    let paket = PaketSkor { id: 7, skor: vec![90, 95, 100] };
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(&paket).unwrap();

    // Akses langsung dari byte buffer tanpa alokasi heap ulang!
    let archived = rkyv::access::<ArchivedPaketSkor, rkyv::rancor::Error>(&bytes).unwrap();
    println!("ID zero-copy: {}, skor pertama: {}", archived.id, archived.skor[0]);
}
```

### B. Vektorisasi CPU dengan SIMD
**SIMD (*Single Instruction, Multiple Data*)** memproses 4, 8, atau 16 angka sekaligus dalam 1 siklus instruksi CPU:
- Compiler `rustc --release` (terutama dengan `target-cpu=native`) sering melakukan **auto-vectorization** pada iterasi slice sederhana.
- Untuk kontrol eksplisit lintas arsitektur yang stabil hari ini, gunakan crate **`wide`** atau intrinsik `std::arch` (`x86_64` AVX2 / `aarch64` NEON).

```rust
// Menulis loop sederhana ramah auto-vectorization pada mode --release:
fn jumlahkan_vektor(a: &[i32], b: &[i32], hasil: &mut [i32]) {
    let n = a.len().min(b.len()).min(hasil.len());
    for ((out, &x), &y) in hasil[..n].iter_mut().zip(&a[..n]).zip(&b[..n]) {
        *out = x + y;
    }
}

fn main() {
    let a = [1, 2, 3, 4];
    let b = [10, 20, 30, 40];
    let mut out = [0; 4];
    jumlahkan_vektor(&a, &b, &mut out);
    println!("Hasil vektor: {:?}", out);
}
```

---

## 4. Hands-On GUI Desktop (`egui`) & Game ECS (`bevy`)

### A. GUI Desktop Immediate-Mode dengan `eframe` / `egui`
`egui` sangat populer di Rust karena sintaksnya ringkas, berjalan di desktop maupun WebAssembly:

```rust,ignore
use eframe::egui;

struct AplikasiPenghitung {
    angka: i32,
}

impl Default for AplikasiPenghitung {
    fn default() -> Self {
        Self { angka: 0 }
    }
}

impl eframe::App for AplikasiPenghitung {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Penghitung Rust egui");
            if ui.button("Tambah +1").clicked() {
                self.angka += 1;
            }
            ui.label(format!("Nilai saat ini: {}", self.angka));
        });
    }
}
```

### B. Arsitektur ECS (*Entity-Component-System*) di `bevy`
Engine game **`bevy`** memakai pola ECS agar data tersimpan rapat di memori (*cache-friendly*) dan sistem otomatis berjalan paralel tanpa konflik:
- **Entity:** ID unik (misal entitas `Pemain #1`).
- **Component:** data murni berupa `struct` yang ditempel ke entity (`Posisi`, `Kecepatan`).
- **System:** fungsi Rust biasa yang meminta `Query<(&mut Posisi, &Kecepatan)>`.
- **Resource:** data global tunggal (misal `Skor`, `Time`).

```rust,ignore
use bevy::prelude::*;

#[derive(Component)]
struct Posisi { x: f32, y: f32 }

#[derive(Component)]
struct Kecepatan { dx: f32, dy: f32 }

fn sistem_gerak(time: Res<Time>, mut query: Query<(&mut Posisi, &Kecepatan)>) {
    let dt = time.delta_secs();
    for (mut pos, kec) in &mut query {
        pos.x += kec.dx * dt;
        pos.y += kec.dy * dt;
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Update, sistem_gerak)
        .run();
}
```

> [!NOTE]
> Jika ingin membuat aplikasi desktop berbasis UI web modern (HTML/CSS/TypeScript + backend Rust yang ringan tanpa menyertakan browser Chromium penuh seperti Electron), pilih **`tauri`**. Jika ingin UI native 100% Rust tanpa JS/HTML, gunakan **`egui`** atau **`iced`**. Untuk grafis 3D/shader tingkat rendah lintas platform, gunakan **`wgpu`**.

---

<div align="center">

⬅️ [Bab 31: Fuzzing, Mutation Testing & Cargo Internals](../31-fuzzing-mutation-profiling-dan-cargo-internals/materi.md) · [📝 Kerjakan Soal Bab 32](./soal.md) · [Bab 33: Systems, Allocator, Mmap & Panic Internals ➡️](../33-systems-allocator-mmap-dan-panic-internals/materi.md)

</div>
