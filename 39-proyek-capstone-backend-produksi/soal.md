[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Capstone Bab 39](./materi.md)

# 🏆 Soal Tantangan Capstone Bab 39: Proyek Backend Produksi

Kerjakan 5 milestone berurutan di bawah ini untuk menguji penguasaanmu membangun inti layanan produksi Rust yang bersih, aman, dan mudah ditest!

**Daftar Progres:**
- [ ] Tantangan 1 — Validator Domain Newtype dengan `Duration` Kedaluwarsa (`🟡 Menengah`)
- [ ] Tantangan 2 — Integrasi Rate Limiter *Token Bucket* Sederhana (`🟡 Menengah–Susah`)
- [ ] Tantangan 3 — Repository Thread-Safe dengan `Arc<RwLock<...>>` (`🟡 Menengah`)
- [ ] Tantangan 4 — Mapping Error Bisnis ke Kode Status HTTP (`🟢 Mudah`)
- [ ] Tantangan 5 — Audit Keamanan & Checklist Deployment Produksi (`🟢 Mudah`)

---

## Tantangan 1 (`🟡 Menengah`) — Newtype `KodePendek` Anti Kata Terlarang

Kembangkan `struct KodePendek(String)` dari materi Bab 39 agar menolak daftar kata sistem terlarang (`"metrics"`, `"healthz"`, `"admin"`) dengan varian error baru `DomainError::KataTerlarang`. Uji di `main()`.

<details><summary>💡 Petunjuk</summary>

Cek `const KATA_TERLARANG: [&str; 3] = ["metrics", "healthz", "admin"];` menggunakan `.eq_ignore_ascii_case(...)` agar `"ADMIN"` juga ikut tertolak.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Tantangan 1</summary>

```rust
#[derive(Debug, PartialEq, Eq)]
enum DomainError {
    PanjangSalah,
    KataTerlarang,
}

#[derive(Debug, PartialEq, Eq)]
struct KodePendek(String);

impl KodePendek {
    fn parse(raw: &str) -> Result<Self, DomainError> {
        let s = raw.trim();
        if s.len() < 3 || s.len() > 16 {
            return Err(DomainError::PanjangSalah);
        }
        const TERLARANG: [&str; 3] = ["metrics", "healthz", "admin"];
        if TERLARANG.iter().any(|k| k.eq_ignore_ascii_case(s)) {
            return Err(DomainError::KataTerlarang);
        }
        Ok(Self(s.to_string()))
    }
}

fn main() {
    assert_eq!(KodePendek::parse("ADMIN"), Err(DomainError::KataTerlarang));
    assert_eq!(KodePendek::parse("ab"), Err(DomainError::PanjangSalah));
    assert!(KodePendek::parse("promo-2026").is_ok());
    println!("Validator KodePendek aman dari bentrok route sistem!");
}
```
</details>

---

## Tantangan 2 (`🟡 Menengah–Susah`) — Rate Limiter *Fixed Window* Per IP

Tambahkan mekanisme rate limit sederhana untuk endpoint pembuatan link: buat `struct RateLimiter { batas: u32, jendela: Duration, catatan: HashMap<String, (u32, Instant)> }` dengan method `fn izinkan(&mut self, ip: &str) -> bool` yang mengizinkan maksimal `batas` request per `jendela` waktu untuk setiap IP.

<details><summary>💡 Petunjuk</summary>

Jika entri IP belum ada atau `sekarang.duration_since(awal) >= self.jendela`, reset hitungan ke `(1, sekarang)` dan kembalikan `true`. Jika hitungan masih `< self.batas`, tambah `1` dan kembalikan `true`; jika tidak, kembalikan `false`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Tantangan 2</summary>

```rust
use std::collections::HashMap;
use std::time::{Duration, Instant};

struct RateLimiter {
    batas: u32,
    jendela: Duration,
    catatan: HashMap<String, (u32, Instant)>,
}

impl RateLimiter {
    fn new(batas: u32, jendela: Duration) -> Self {
        Self {
            batas,
            jendela,
            catatan: HashMap::new(),
        }
    }

    fn izinkan(&mut self, ip: &str) -> bool {
        let sekarang = Instant::now();
        match self.catatan.get_mut(ip) {
            Some((hitung, mulai)) if sekarang.duration_since(*mulai) < self.jendela => {
                if *hitung < self.batas {
                    *hitung += 1;
                    true
                } else {
                    false
                }
            }
            _ => {
                self.catatan.insert(ip.to_string(), (1, sekarang));
                true
            }
        }
    }
}

fn main() {
    let mut rl = RateLimiter::new(2, Duration::from_secs(60));
    assert!(rl.izinkan("127.0.0.1"));
    assert!(rl.izinkan("127.0.0.1"));
    assert!(!rl.izinkan("127.0.0.1")); // Request ke-3 ditolak!
    assert!(rl.izinkan("10.0.0.2"));   // IP berbeda tetap diizinkan!
    println!("Rate limiter bekerja sesuai ekspektasi!");
}
```
</details>

---

## Tantangan 3 (`🟡 Menengah`) — Repository Thread-Safe dengan `Arc<RwLock<...>>`

Di server multi-thread/async, `ShortenerState` diakses bersamaan oleh banyak request handler (`GET` paralel untuk membaca URL dan `POST` sesekali untuk menyimpan).
Bungkus `HashMap<String, String>` di dalam `Arc<RwLock<HashMap<String, String>>>` lalu uji akses baca paralel dan penulisan dari 2 thread `std::thread::scope`.

<details><summary>💡 Petunjuk</summary>

`RwLock::read()` membolehkan banyak thread membaca bersamaan saat redirect `GET /:kode`, sedangkan `RwLock::write()` mengunci eksklusif hanya saat `POST /links`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Tantangan 3</summary>

```rust
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::thread;

#[derive(Clone)]
struct AppState {
    links: Arc<RwLock<HashMap<String, String>>>,
}

impl AppState {
    fn new() -> Self {
        Self {
            links: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    fn tambah(&self, kode: &str, url: &str) {
        let mut guard = self.links.write().unwrap();
        guard.insert(kode.to_string(), url.to_string());
    }

    fn ambil(&self, kode: &str) -> Option<String> {
        let guard = self.links.read().unwrap();
        guard.get(kode).cloned()
    }
}

fn main() {
    let state = AppState::new();
    state.tambah("docs", "https://docs.rs/");

    thread::scope(|s| {
        s.spawn(|| println!("Reader 1: {:?}", state.ambil("docs")));
        s.spawn(|| println!("Reader 2: {:?}", state.ambil("docs")));
    });
}
```
</details>

---

## Tantangan 4 (`🟢 Mudah`) — Pemetaan `DomainError` ke HTTP Status Code

Buat fungsi murni `fn status_http(err: &ApiError) -> (u16, &'static str)` yang memetakan enum error:
- `InputTidakValid` ➔ `(400, "Bad Request")`
- `TerlaluBanyakRequest` ➔ `(429, "Too Many Requests")`
- `KodeDuplikat` ➔ `(409, "Conflict")`
- `TidakDitemukan` ➔ `(404, "Not Found")`

<details><summary>💡 Petunjuk</summary>

Gunakan `match err { ... }` lengkap tanpa wildcard `_` agar compiler memperingatkan jika ada varian error baru yang belum dipetakan.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Tantangan 4</summary>

```rust
enum ApiError {
    InputTidakValid,
    TerlaluBanyakRequest,
    KodeDuplikat,
    TidakDitemukan,
}

fn status_http(err: &ApiError) -> (u16, &'static str) {
    match err {
        ApiError::InputTidakValid => (400, "Bad Request"),
        ApiError::TerlaluBanyakRequest => (429, "Too Many Requests"),
        ApiError::KodeDuplikat => (409, "Conflict"),
        ApiError::TidakDitemukan => (404, "Not Found"),
    }
}

fn main() {
    let daftar = [
        ApiError::InputTidakValid,
        ApiError::TerlaluBanyakRequest,
        ApiError::KodeDuplikat,
        ApiError::TidakDitemukan,
    ];
    for e in &daftar {
        let (kode, teks) = status_http(e);
        println!("HTTP {} {}", kode, teks);
    }
}
```
</details>

---

## Tantangan 5 (`🟢 Mudah`) — Pertanyaan Desain Arsitektur Produksi

Jawab 3 pertanyaan arsitektur berikut berdasarkan Bab 39:
1. Mengapa memisahkan crate `domain` dari crate `server` (`axum`/`sqlx`) sangat disarankan?
2. Mengapa image Docker final sebaiknya memakai `gcr.io/distroless/static-debian12:nonroot` daripada `ubuntu:latest` dengan user `root`?
3. Mengapa `reqwest`/`sqlx` di proyek binary `musl` lebih nyaman memakai `rustls` daripada OpenSSL C?

<details><summary>💡 Petunjuk</summary>

Ingat kecepatan compile/unit test, prinsip *least privilege* keamanan container, dan portabilitas linking statis tanpa ketergantungan `.so` OpenSSL.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Tantangan 5</summary>

1. **Testability & kecepatan iterasi:** logika bisnis di `domain` bisa diuji dengan `cargo test` dalam hitungan milidetik tanpa dependensi jaringan, database, atau runtime async.
2. **Keamanan & ukuran minimal:** image `distroless:nonroot` berukuran sangat kecil (~15 MB bersama binary statis), tidak menyertakan shell/package manager bagi penyerang yang mencoba RCE, dan berjalan sebagai user non-root.
3. **Zero C system dependency:** `rustls` adalah implementasi TLS 100% Rust, sehingga kompilasi statis `musl` dan Docker build tidak gagal mencari `libssl-dev` / `openssl` header atau mengalami konflik versi `.so`.

</details>

---

<div align="center">

⬅️ [Kembali ke Materi Capstone Bab 39](./materi.md) · [🏠 Daftar Isi](../README.md)

</div>
