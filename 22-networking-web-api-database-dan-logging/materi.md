[🏠 Daftar Isi](../README.md) · [⬅️ Bab 21](../21-lifetime-lanjutan-dan-trait-eq-ord-hash-borrow/materi.md) · [📝 Latihan Soal Bab 22](./soal.md)

# 🟡 Bab 22: Networking (`std::net`), Web API (`axum`), Database SQL & Logging (`tracing`)

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 21](../21-lifetime-lanjutan-dan-trait-eq-ord-hash-borrow/materi.md)** sekaligus menerapkan ilmu async `tokio` dari [Bab 18](../18-concurrency-lanjutan-dan-async-praktis/materi.md) dan serialisasi `serde` dari [Bab 19](../19-type-state-const-generics-serde-dan-cli/materi.md). Kamu akan mempraktikkan `std::net` TCP, REST API (`axum`), HTTP client (`reqwest`), database SQL (`sqlx`/`rusqlite`), & logging `tracing`—yang akan diuji & diperkuat di [Bab 23](../23-testing-lanjutan-dan-async-ekosistem/materi.md).
>
> **Target Belajar Bab Ini:**
> - Memahami dasar jaringan TCP di *standard library* menggunakan `std::net::{TcpListener, TcpStream}`.
> - Membangun REST API & HTTP Client modern dengan **`axum`** dan **`reqwest`**.
> - Berinteraksi dengan database SQL secara aman (*parameterized query*) memakai **`sqlx`** / **`rusqlite`**.
> - Menerapkan *structured logging* dan observabilitas memakai **`tracing`** & **`RUST_LOG`**.

---

## 1. Networking Dasar di Standard Library (`std::net`)

Sebelum memakai framework web besar, pahami dulu bahwa seluruh server HTTP di balik layar berkomunikasi lewat soket TCP! Di *standard library*, Rust menyediakan:
- **`TcpListener::bind("127.0.0.1:8080")`**: membuka port dan menunggu koneksi masuk. (Memakai port `:0` meminta OS memilihkan port kosong acak — sangat berguna untuk testing!)
- **`TcpStream`**: saluran baca/tulis dua arah (`std::io::Read` dan `std::io::Write`) antara client dan server.

Contoh lengkap server + client lokal dalam 1 program siap jalan (100% stdlib):

```rust
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

fn main() -> std::io::Result<()> {
    // Port 0 = minta OS memilih port kosong otomatis
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let alamat = listener.local_addr()?;
    println!("Server TCP mendengarkan di {alamat}");

    // Jalankan server untuk melayani 1 koneksi di thread terpisah
    let server = thread::spawn(move || -> std::io::Result<()> {
        if let Ok((mut stream, peer)) = listener.accept() {
            println!("Koneksi masuk dari {peer}");
            let mut buf = [0u8; 64];
            let n = stream.read(&mut buf)?;
            let pesan = String::from_utf8_lossy(&buf[..n]);
            stream.write_all(format!("BALAS: {pesan}").as_bytes())?;
        }
        Ok(())
    });

    // Client terhubung ke server lokal
    let mut client = TcpStream::connect(alamat)?;
    client.write_all(b"Halo TCP Rust!")?;

    let mut balasan = String::new();
    client.read_to_string(&mut balasan)?;
    println!("Client menerima -> {balasan}");

    server.join().unwrap()?;
    Ok(())
}
```

---

## 2. Membangun REST API dengan `axum` & Konsumsi HTTP (`reqwest`)

> [!NOTE]
> Contoh di bagian 2, 3, dan 4 menggunakan crate eksternal (`axum`, `tokio`, `serde`, `reqwest`, `sqlx`, `tracing`, `tracing-subscriber`) sehingga memakai blok `rust,ignore`. Untuk menjalankannya di proyek nyata, tambahkan via `cargo add`.

Untuk REST API produksi, **`axum`** adalah salah satu framework web paling populer karena *type-safe*, ringan, dan dibangun di atas `tokio` + `hyper`:
- **Extractor otomatis:** parameter fungsi handler (`Path<u64>`, `Json<Payload>`, `State<AppState>`) otomatis di-parse oleh `axum` sebelum masuk ke fungsi handler!
- **Shared State:** bungkus data bersama dengan `Arc<RwLock<...>>` (atau pool database) dan kirim via `.with_state(...)`.

```rust,ignore
use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, RwLock};

#[derive(Clone, Serialize, Deserialize)]
struct Item {
    id: u64,
    nama: String,
}

type SharedDb = Arc<RwLock<Vec<Item>>>;

async fn ambil_semua(State(db): State<SharedDb>) -> Json<Vec<Item>> {
    let data = db.read().unwrap().clone();
    Json(data)
}

async fn tambah_item(
    State(db): State<SharedDb>,
    Json(item): Json<Item>,
) -> (StatusCode, Json<Item>) {
    db.write().unwrap().push(item.clone());
    (StatusCode::CREATED, Json(item))
}

async fn cari_item(
    State(db): State<SharedDb>,
    Path(id): Path<u64>,
) -> Result<Json<Item>, StatusCode> {
    let data = db.read().unwrap();
    data.iter()
        .find(|i| i.id == id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

#[tokio::main]
async fn main() {
    let db: SharedDb = Arc::new(RwLock::new(vec![]));
    let app = Router::new()
        .route("/items", get(ambil_semua).post(tambah_item))
        .route("/items/{id}", get(cari_item))
        .with_state(db);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

Untuk memanggil API eksternal sebagai *HTTP Client*, gunakan **`reqwest`**:
```rust,ignore
#[derive(serde::Deserialize, Debug)]
struct ResponApi { origin: String }

async fn cek_ip() -> Result<(), reqwest::Error> {
    let res: ResponApi = reqwest::get("https://httpbin.org/ip").await?.json().await?;
    println!("IP publik: {}", res.origin);
    Ok(())
}
```

---

## 3. Database SQL di Rust (`sqlx` & `rusqlite`)

Dua pilihan utama untuk database SQL di Rust:
- **`rusqlite`**: sinkron, langsung tertanam SQLite, sangat pas untuk aplikasi CLI/desktop lokal.
- **`sqlx`**: asinkron (`tokio`), mendukung **PostgreSQL, MySQL, dan SQLite**, memiliki *connection pool* (`PgPool`/`SqlitePool`), dan bahkan bisa **mengecek query SQL saat kompilasi** (`sqlx::query!`)!

> [!CAUTION]
> **Selalu pakai Parameter Binding (`$1`, `?`), JANGAN `format!("SELECT ... {}", input)`!**
> Menggabungkan input user langsung ke string SQL membuka celah fatal **SQL Injection**. Parameter binding otomatis memisahkan perintah SQL dari nilai datanya.

```rust,ignore
use sqlx::{FromRow, SqlitePool};

#[derive(Debug, FromRow)]
struct Tugas {
    id: i64,
    judul: String,
    selesai: bool,
}

async fn contoh_db() -> Result<(), sqlx::Error> {
    // Membuka database SQLite di RAM untuk contoh cepat
    let pool = SqlitePool::connect("sqlite::memory:").await?;

    sqlx::query("CREATE TABLE tugas (id INTEGER PRIMARY KEY, judul TEXT NOT NULL, selesai BOOLEAN NOT NULL)")
        .execute(&pool)
        .await?;

    // Parameter binding (`?`): aman dari SQL Injection!
    sqlx::query("INSERT INTO tugas (judul, selesai) VALUES (?, ?)")
        .bind("Belajar sqlx")
        .bind(false)
        .execute(&pool)
        .await?;

    let daftar: Vec<Tugas> = sqlx::query_as::<_, Tugas>("SELECT id, judul, selesai FROM tugas")
        .fetch_all(&pool)
        .await?;
    println!("Isi DB: {:?}", daftar);
    Ok(())
}
```

---

## 4. Structured Logging & Observability (`tracing`)

Mengapa aplikasi produksi tidak memakai `println!`?
1. `println!` tidak punya level keparahan (`INFO`, `WARN`, `ERROR`, `DEBUG`), tidak punya timestamp, dan sulit dimatikan tanpa menghapus kode.
2. Pada aplikasi async (`tokio`), ratusan request berjalan bersamaan — **`tracing`** memberi **Span** (konteks request ID/user ID) dan mendukung filter dinamis lewat environment variable `RUST_LOG=info,aplikasi_saya=debug`.

```rust,ignore
use tracing::{error, info, instrument, warn};

#[instrument] // Otomatis mencatat parameter `user_id` & durasi eksekusi fungsi!
fn proses_pembayaran(user_id: u64, nominal: u64) {
    info!("Memulai transaksi");
    if nominal == 0 {
        warn!(nominal, "Nominal nol diabaikan");
        return;
    }
    if nominal > 100_000_000 {
        error!(user_id, nominal, "Melebihi batas harian");
        return;
    }
    info!("Pembayaran berhasil");
}

fn main() {
    // Inisialisasi subscriber (membaca env RUST_LOG, default level INFO)
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    proses_pembayaran(42, 50_000);
}
```

---

<div align="center">

⬅️ [Bab 21: Lifetime Lanjutan & `Eq`/`Ord`/`Hash`/`Borrow`](../21-lifetime-lanjutan-dan-trait-eq-ord-hash-borrow/materi.md) · [📝 Kerjakan Soal Bab 22](./soal.md) · ➡️ [Bab 23: Testing Lanjutan & Async Ekosistem](../23-testing-lanjutan-dan-async-ekosistem/materi.md)

</div>
