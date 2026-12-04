[🏠 Daftar Isi](../README.md) · [⬅️ Bab 38](../38-fitur-rust-terbaru-provenance-plugin-dan-workspace/materi.md) · [📝 Tantangan Capstone Bab 39](./soal.md)

# 🏆 Bab 39: Proyek Capstone Produksi — URL Shortener API Skala Industri

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Halaman ini adalah **puncak praktik produksi lanjutan setelah [Bab 38](../38-fitur-rust-terbaru-provenance-plugin-dan-workspace/materi.md)** yang memadukan ilmu dari [Bab 16–38](../22-networking-web-api-database-dan-logging/materi.md) (`axum`, `sqlx`, `redis`, DI Mocking, Prometheus, & Docker `musl`). Setelah melihat arsitektur besar ini, [Bab 40](../40-klinik-error-compiler-split-borrowing-dan-struktur-rekursif/materi.md)–[Bab 46](../46-two-phase-borrows-apit-controlflow-dan-algoritma-slice/materi.md) membekali kamu dengan klinik error compiler & penguasaan intuisi inti Rust.
>
> **Fokus Pembahasan:**  
> Sebagai penutup seluruh kurikulum, bab ini menyatukan konsep dari **Bab 16 hingga Bab 38** ke dalam satu arsitektur backend siap produksi: **Layanan URL Shortener** (`POST /links`, `GET /:kode`, `GET /metrics`, `GET /healthz`).

---

## 1. Struktur Arsitektur Proyek (Clean Modular Workspace)

```text
shortlink-rs/
├── Cargo.toml                  # Workspace root ([workspace.package] & [workspace.dependencies])
├── Dockerfile                  # Multi-stage static musl binary (~15MB image)
├── .github/workflows/ci.yml    # fmt + clippy -D warnings + nextest + cargo audit
└── crates/
    ├── domain/                 # Inti bisnis murni (tanpa tokio/axum/sqlx -> super cepat ditest!)
    │   └── src/lib.rs          # Newtype URL/Kode, Error enum, trait LinkRepo, ShortenerService
    └── server/                 # Runtime HTTP, database, cache, observability, & shutdown
        └── src/main.rs         # Axum router, SqlxPostgresRepo, RedisCache, Prometheus, Shutdown
```

> [!TIP]
> Memisahkan **`domain`** dari **`server`** adalah rahasia utama proyek Rust skala besar: logika validasi, error bisnis, dan mocking test berjalan dalam milidetik tanpa harus meng-compile atau menyalakan PostgreSQL/Redis dulu!

---

## 2. Inti Bisnis Murni `std` (Siap Jalan & Diuji Tanpa Database)

Berikut implementasi lengkap lapisan **`domain`** menggunakan prinsip *Newtype Validation*, *Dependency Injection* via Trait, *Let Chains*, dan `#[test]` yang langsung dapat dicoba di komputer lokal:

```rust
use std::collections::HashMap;
use std::fmt;

// 1. Newtype Validation (menjamin domain state selalu valid!)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KodePendek(String);

impl KodePendek {
    pub fn parse(raw: &str) -> Result<Self, DomainError> {
        let trimmed = raw.trim();
        if trimmed.len() >= 3
            && trimmed.len() <= 16
            && trimmed.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            Ok(Self(trimmed.to_string()))
        } else {
            Err(DomainError::KodeTidakValid)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetUrl(String);

impl TargetUrl {
    pub fn parse(raw: &str) -> Result<Self, DomainError> {
        let trimmed = raw.trim();
        if trimmed.starts_with("https://") || trimmed.starts_with("http://") {
            Ok(Self(trimmed.to_string()))
        } else {
            Err(DomainError::UrlTidakValid)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

// 2. Domain Error yang jelas & terstruktur
#[derive(Debug, PartialEq, Eq)]
pub enum DomainError {
    KodeTidakValid,
    UrlTidakValid,
    SudahAda(String),
    TidakDitemukan(String),
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::KodeTidakValid => write!(f, "Kode pendek harus 3-16 karakter alfanumerik/'-'"),
            Self::UrlTidakValid => write!(f, "URL harus diawali http:// atau https://"),
            Self::SudahAda(k) => write!(f, "Kode '{}' sudah terdaftar", k),
            Self::TidakDitemukan(k) => write!(f, "Kode '{}' tidak ditemukan", k),
        }
    }
}

// 3. Abstraksi Repository (DI agar bisa pakai InMemory di unit test & Sqlx di produksi)
pub trait LinkRepo {
    fn simpan(&mut self, kode: KodePendek, url: TargetUrl) -> Result<(), DomainError>;
    fn cari(&self, kode: &KodePendek) -> Option<&TargetUrl>;
    fn catat_klik(&mut self, kode: &KodePendek);
    fn total_klik(&self, kode: &KodePendek) -> u64;
}

pub struct InMemoryRepo {
    penyimpanan: HashMap<KodePendek, (TargetUrl, u64)>,
}

impl InMemoryRepo {
    pub fn new() -> Self {
        Self {
            penyimpanan: HashMap::new(),
        }
    }
}

impl LinkRepo for InMemoryRepo {
    fn simpan(&mut self, kode: KodePendek, url: TargetUrl) -> Result<(), DomainError> {
        if self.penyimpanan.contains_key(&kode) {
            return Err(DomainError::SudahAda(kode.as_str().to_string()));
        }
        self.penyimpanan.insert(kode, (url, 0));
        Ok(())
    }

    fn cari(&self, kode: &KodePendek) -> Option<&TargetUrl> {
        self.penyimpanan.get(kode).map(|(url, _)| url)
    }

    fn catat_klik(&mut self, kode: &KodePendek) {
        if let Some((_, klik)) = self.penyimpanan.get_mut(kode) {
            *klik += 1;
        }
    }

    fn total_klik(&self, kode: &KodePendek) -> u64 {
        self.penyimpanan.get(kode).map(|(_, k)| *k).unwrap_or(0)
    }
}

// 4. Service Layer (mengorkestrasi validasi + repo)
pub struct ShortenerService<R: LinkRepo> {
    repo: R,
}

impl<R: LinkRepo> ShortenerService<R> {
    pub fn new(repo: R) -> Self {
        Self { repo }
    }

    pub fn buat_tautan(&mut self, kode_raw: &str, url_raw: &str) -> Result<(), DomainError> {
        let kode = KodePendek::parse(kode_raw)?;
        let url = TargetUrl::parse(url_raw)?;
        self.repo.simpan(kode, url)
    }

    pub fn buka_tautan(&mut self, kode_raw: &str) -> Result<String, DomainError> {
        let kode = KodePendek::parse(kode_raw)?;
        let url = self
            .repo
            .cari(&kode)
            .ok_or_else(|| DomainError::TidakDitemukan(kode.as_str().to_string()))?
            .as_str()
            .to_string();
        self.repo.catat_klik(&kode);
        Ok(url)
    }

    pub fn statistik_klik(&self, kode_raw: &str) -> Result<u64, DomainError> {
        let kode = KodePendek::parse(kode_raw)?;
        Ok(self.repo.total_klik(&kode))
    }
}

fn main() {
    let mut svc = ShortenerService::new(InMemoryRepo::new());
    svc.buat_tautan("rust-id", "https://www.rust-lang.org/").unwrap();

    let tujuan = svc.buka_tautan("rust-id").unwrap();
    let _ = svc.buka_tautan("rust-id").unwrap();
    let klik = svc.statistik_klik("rust-id").unwrap();

    println!("Redirect ke '{}' | Total klik: {}", tujuan, klik);
    assert_eq!(klik, 2);
}
```

---

## 3. Lapisan Infrastruktur Produksi (`axum` + `redis` + `sqlx` + `CancellationToken`)

Di crate `server`, lapisan HTTP membungkus service dengan fitur produksi:

```rust,ignore
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Redirect},
    routing::{get, post},
    Json, Router,
};
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

// Mapping DomainError -> HTTP Status Code yang bersih
impl IntoResponse for DomainError {
    fn into_response(self) -> axum::response::Response {
        let status = match self {
            DomainError::KodeTidakValid | DomainError::UrlTidakValid => StatusCode::BAD_REQUEST,
            DomainError::SudahAda(_) => StatusCode::CONFLICT,
            DomainError::TidakDitemukan(_) => StatusCode::NOT_FOUND,
        };
        (status, self.to_string()).into_response()
    }
}

// Pola Cache-Aside + Graceful Shutdown di Server:
// 1. Endpoint `GET /:kode`: cek Redis dulu (`SET EX 300`), fallback ke Postgres `sqlx`, catat metrics `counter!`.
// 2. Endpoint `GET /metrics`: render exporter Prometheus.
// 3. `axum::serve(listener, app).with_graceful_shutdown(async move { token.cancelled().await })`.
```

---

## 4. Blueprint Deployment (`Dockerfile` Multi-Stage `musl`)

```dockerfile
# Stage 1: Build static binary tanpa ketergantungan glibc / OpenSSL C (pakai rustls)
FROM rust:1.85-alpine AS builder
RUN apk add --no-cache musl-dev
WORKDIR /app
COPY . .
RUN cargo build --release --bin server

# Stage 2: Runtime image minimal (< 15 MB!)
FROM gcr.io/distroless/static-debian12:nonroot
COPY --from=builder /app/target/release/server /usr/local/bin/server
USER nonroot:nonroot
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/server"]
```

> [!IMPORTANT]
> Memakai **`distroless:nonroot`** memastikan container tidak memiliki shell (`/bin/sh`) dan tidak berjalan sebagai `root`, sehingga mengurangi permukaan serangan (*attack surface*) secara drastis di klaster Kubernetes/cloud!

---

## 5. Checklist Kelulusan Proyek Capstone

Jika kamu membangun proyek ini secara lokal dari nol:
1. Seluruh kode lolos `cargo fmt --check` dan `cargo clippy --all-targets -- -D warnings`.
2. Seluruh unit test di `domain` (validasi, duplikat, klik counter) dan integration test HTTP lulus di `cargo test`.
3. Tidak ada `.unwrap()` / `.expect()` di jalur request HTTP (*request path*).
4. Server merespons `Ctrl+C` / `SIGTERM` dengan menutup koneksi aktif secara halus (*graceful shutdown*).
5. `cargo audit` melaporkan 0 kerentanan CVE.

---

<div align="center">

⬅️ [Bab 38: Fitur Rust Terbaru, Provenance, Plugin, Monorepo & AI/ML](../38-fitur-rust-terbaru-provenance-plugin-dan-workspace/materi.md) · [📝 Kerjakan Tantangan Capstone Bab 39](./soal.md) · [Bab 40: Klinik Error Compiler, Split Borrowing & Tree/Graph ➡️](../40-klinik-error-compiler-split-borrowing-dan-struktur-rekursif/materi.md)

</div>
