[🏠 Daftar Isi](../README.md) · [⬅️ Bab 26](../26-unsafe-lanjutan-maybeuninit-unsafecell-dan-miri/materi.md) · [📝 Latihan Soal Bab 27](./soal.md)

# 🟡 Bab 27: Regex, Parsing Format (`csv`/`toml`/`nom`), Kriptografi & Real-Time (`WebSocket`/`gRPC`)

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 26](../26-unsafe-lanjutan-maybeuninit-unsafecell-dan-miri/materi.md)** sekaligus memperluas kemampuan parsing `FromStr` di [Bab 09](../09-pattern-matching-lanjutan-dan-parsing/materi.md) serta layanan web `axum` di [Bab 22](../22-networking-web-api-database-dan-logging/materi.md). Kamu akan mempelajari Parser Combinator (`nom`/`winnow`), `regex`/`csv`/`toml`, kriptografi (`argon2`, JWT, `zeroize`), & komunikasi real-time (WebSocket, SSE, gRPC) sebelum men-deploy lintas bahasa & Docker di [Bab 28](../28-binding-lintas-bahasa-docker-dan-security/materi.md).
>
> **Target Belajar Bab Ini:**
> - Memahami pola **Parser Combinator** (murni stdlib maupun **`nom`** / **`winnow`**) serta crate **`regex`**, **`csv`**, dan **`toml`**.
> - Menerapkan standar keamanan nyata: **hashing password (`argon2`)**, **JWT (`jsonwebtoken`)**, **random kriptografis (`rand`)**, dan **`zeroize`**.
> - Mengenal komunikasi *real-time* dan antar-mikroservis: **WebSocket**, **Server-Sent Events (SSE)**, dan **gRPC (`tonic`)**.

---

## 1. Memahami Pola *Parser Combinator* (Tanpa Crate Eksternal!)

Saat mem-parsing teks terstruktur (seperti ekspresi matematika, config DSL, atau protokol biner) yang terlalu rumit untuk `.split()`, ekosistem Rust memakai **Parser Combinator** seperti **`nom`** atau **`winnow`**.

Ide intinya sangat sederhana: setiap fungsi parser kecil menerima `input: &str` dan mengembalikan **`Option<(&str, Hasil)>`** — yaitu `(sisa_teks_belum_diparse, nilai_yang_berhasil_diambil)`. Lalu parser-parser kecil itu dirangkai menjadi parser besar!

```rust
// Contoh Mini Parser Combinator murni standard library (tanpa crate luar!)
fn parse_awalan<'a>(input: &'a str, target: &str) -> Option<(&'a str, &'a str)> {
    input
        .strip_prefix(target)
        .map(|sisa| (sisa, &input[..target.len()]))
}

fn parse_angka<'a>(input: &'a str) -> Option<(&'a str, u32)> {
    let akhir_digit = input
        .char_indices()
        .find(|&(_, c)| !c.is_ascii_digit())
        .map(|(idx, _)| idx)
        .unwrap_or(input.len());

    if akhir_digit == 0 {
        return None;
    }
    let angka = input[..akhir_digit].parse::<u32>().ok()?;
    Some((&input[akhir_digit..], angka))
}

// Menggabungkan 2 parser kecil untuk mem-parse pola "ID-123"
fn parse_kode_id(input: &str) -> Option<(&str, u32)> {
    let (sisa, _) = parse_awalan(input, "ID-")?;
    parse_angka(sisa)
}

fn main() {
    println!("{:?}", parse_kode_id("ID-404:NotFound")); // Some((":NotFound", 404))
    println!("{:?}", parse_kode_id("NO-123"));           // None
}
```

---

## 2. Ekosistem Regex, CSV, & TOML

> [!NOTE]
> Contoh di bagian 2, 3, dan 4 menggunakan crate eksternal (`regex`, `csv`, `toml`, `argon2`, `jsonwebtoken`, `zeroize`, `axum`, `tonic`) sehingga diberi penanda `rust,ignore`.

- **`regex`:** selalu kompilasi `Regex::new(...)` **satu kali** (misalnya dengan `LazyLock`, jangan di dalam loop!) karena kompilasi regex relatif mahal.
- **`csv` & `toml`:** bekerja langsung dengan `#[derive(Serialize, Deserialize)]` dari `serde`!

```rust,ignore
use regex::Regex;
use std::sync::LazyLock;

static RE_TANGGAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?P<thn>\d{4})-(?P<bln>\d{2})-(?P<tgl>\d{2})").unwrap());

fn main() {
    if let Some(cap) = RE_TANGGAL.captures("Jadwal: 2026-12-05") {
        println!("Tahun: {}, Bulan: {}, Tanggal: {}", &cap["thn"], &cap["bln"], &cap["tgl"]);
    }
}
```

---

## 3. Kriptografi & Keamanan Aplikasi (`rand`, `argon2`, `jsonwebtoken`, `zeroize`)

| Kebutuhan | Crate Rekomendasi | Aturan Keamanan Penting |
| :--- | :--- | :--- |
| **Random Aman** | `rand` (`OsRng`) | Pakai `OsRng` / `thread_rng()`, jangan pakai seed tetap untuk token/kunci! |
| **Hash Password** | **`argon2`** | **JANGAN** pakai SHA-256 mentah untuk password — gunakan Argon2id (tahan *brute-force* GPU) |
| **SHA-256 / Hash File** | `sha2` | Untuk integritas file, checksum, atau HMAC |
| **Token Autentikasi** | `jsonwebtoken` | Selalu validasi `exp` (kedaluwarsa) dan algoritma tanda tangan |
| **Hapus Kunci dari RAM** | **`zeroize`** | Menimpa memori variabel rahasia dengan `0` saat `Drop` agar tidak tersisa di *core dump* |

```rust,ignore
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use zeroize::Zeroizing;

fn contoh_auth() -> Result<(), Box<dyn std::error::Error>> {
    // Zeroizing<String> otomatis menimpa RAM dengan nol saat keluar scope!
    let password = Zeroizing::new(String::from("RahasiaKuat123!"));
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    // 1. Hash password saat registrasi
    let hash = argon2.hash_password(password.as_bytes(), &salt)?.to_string();

    // 2. Verifikasi saat login
    let parsed_hash = PasswordHash::new(&hash)?;
    let cocok = argon2.verify_password(password.as_bytes(), &parsed_hash).is_ok();
    println!("Password valid? {cocok}");
    Ok(())
}
```

---

## 4. Komunikasi Real-Time: WebSocket, SSE, & gRPC (`tonic`)

- **SSE (*Server-Sent Events*):** aliran data 1 arah (*server -> browser*) di atas HTTP biasa (ringan untuk *live feed* / streaming AI response).
- **WebSocket:** koneksi 2 arah penuh (*full-duplex*) untuk chat, game multiplayer, atau harga saham real-time (`axum::extract::ws::WebSocketUpgrade`).
- **gRPC (`tonic` + `prost`):** komunikasi *binary* super cepat antar-mikroservis memakai skema **Protobuf (`.proto`)** dan HTTP/2 — kode struct & client/server di-generate otomatis lewat `build.rs` (`tonic_build`)!

```rust,ignore
// Contoh ringkas WebSocket Echo Handler di Axum:
use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::IntoResponse,
};

async fn ws_handler(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(|mut socket: WebSocket| async move {
        while let Some(Ok(msg)) = socket.recv().await {
            if let Message::Text(teks) = msg {
                let _ = socket.send(Message::Text(format!("Echo: {teks}").into())).await;
            }
        }
    })
}
```

---

<div align="center">

⬅️ [Bab 26: `unsafe` Lanjutan & Miri](../26-unsafe-lanjutan-maybeuninit-unsafecell-dan-miri/materi.md) · [📝 Kerjakan Soal Bab 27](./soal.md) · ➡️ [Bab 28: Binding Python/Node.js, Docker Mini & Security Audit](../28-binding-lintas-bahasa-docker-dan-security/materi.md)

</div>
