[🏠 Daftar Isi](../README.md) · [⬅️ Bab 16](../16-trait-lanjutan-deref-dan-arsitektur-modul/materi.md) · [📝 Latihan Soal Bab 17](./soal.md)

# 🟡 Bab 17: Error Handling Industri, Waktu (`std::time`), Env & OS Command

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 16 (Trait Lanjutan & Arsitektur Modul)](../16-trait-lanjutan-deref-dan-arsitektur-modul/materi.md)** dan memperdalam `Result` / `From` dari [Bab 04](../04-error-handling-generics-dan-trait/materi.md) & [Bab 14](../14-trait-standar-dan-operator-overloading/materi.md). Kita membahas error handling berstandar industri (`std::error::Error`, `thiserror`, `anyhow`) beserta utilitas sistem (`std::time`, `env`, `process::Command`) sebelum mendalami concurrency di [Bab 18](../18-concurrency-lanjutan-dan-async-praktis/materi.md).
>
> **Target Belajar Bab Ini:**
> - Mengimplementasikan trait standar `std::error::Error` beserta konversi `From` agar operator `?` bisa menggabungkan banyak jenis error.
> - Memahami kapan memakai `Box<dyn Error>`, `thiserror` (*library*), dan `anyhow` (*aplikasi*).
> - Mengukur durasi & jeda waktu secara aman dengan `std::time::{Duration, Instant, SystemTime}`.
> - Membaca *environment variable* (`std::env`) dan menjalankan perintah terminal eksternal (`std::process::Command`).

---

## 1. Menggabungkan Berbagai Error dengan `std::error::Error` & `From`

Di proyek nyata, satu fungsi sering memanggil beberapa operasi yang **jenis error-nya berbeda**, misalnya:
- `fs::read_to_string(...)` menghasilkan `std::io::Error`
- `teks.parse::<u16>()` menghasilkan `std::num::ParseIntError`

Jika fungsi kita mengembalikan `Result<T, std::io::Error>`, kita **tidak bisa** langsung memakai `?` pada `parse::<u16>()` kecuali kedua error dikonversi ke satu tipe error yang sama!

Ada 2 cara standar di Rust:

### Cara A: Praktis dengan `Box<dyn std::error::Error>` (Cocok untuk Aplikasi/Skrip Cepat)
Setiap error standar mengimplementasikan trait `std::error::Error`. Jadi tipe `Box<dyn std::error::Error>` bisa menampung error jenis apa saja via `?`!

```rust
use std::error::Error;
use std::fs;

fn baca_port_dari_file(path: &str) -> Result<u16, Box<dyn Error>> {
    let isi = fs::read_to_string(path)?;   // io::Error otomatis masuk ke Box<dyn Error>
    let port: u16 = isi.trim().parse()?;   // ParseIntError otomatis masuk ke Box<dyn Error>
    Ok(port)
}

fn main() {
    // Contoh uji: tulis file sementara lalu baca kembali
    let _ = fs::write("port_tmp.txt", "8080\n");
    match baca_port_dari_file("port_tmp.txt") {
        Ok(p) => println!("Port terbaca: {p}"),
        Err(e) => eprintln!("Terjadi error: {e}"),
    }
    let _ = fs::remove_file("port_tmp.txt");
}
```

### Cara B: Custom Error Enum + `Display` + `Error` + `From` (Cocok untuk Library & Kode Terstruktur)
Jika pemanggil perlu membedakan penyebab error (misal error I/O vs format angka salah) dengan `match`, buat `enum` error sendiri lalu implementasikan:
1. `fmt::Display` (pesan error ramah pengguna)
2. `std::error::Error` (mengaitkan error asal via `.source()`)
3. `From<ErrorAsal>` agar operator `?` otomatis mengonversi error tanpa `.map_err(...)` berulang-ulang!

```rust
use std::error::Error;
use std::fmt;
use std::io;
use std::num::ParseIntError;

#[derive(Debug)]
enum KonfigError {
    BacaFile(io::Error),
    FormatAngka(ParseIntError),
}

impl fmt::Display for KonfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KonfigError::BacaFile(e) => write!(f, "Gagal membaca file konfigurasi: {e}"),
            KonfigError::FormatAngka(e) => write!(f, "Port bukan angka valid: {e}"),
        }
    }
}

impl Error for KonfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            KonfigError::BacaFile(e) => Some(e),
            KonfigError::FormatAngka(e) => Some(e),
        }
    }
}

impl From<io::Error> for KonfigError {
    fn from(err: io::Error) -> Self { KonfigError::BacaFile(err) }
}

impl From<ParseIntError> for KonfigError {
    fn from(err: ParseIntError) -> Self { KonfigError::FormatAngka(err) }
}

fn parse_port(teks: &str) -> Result<u16, KonfigError> {
    let port: u16 = teks.trim().parse()?; // Otomatis memanggil From<ParseIntError>!
    Ok(port)
}

fn main() {
    println!("Valid : {:?}", parse_port("3000"));
    if let Err(e) = parse_port("abc") {
        println!("Error : {e}");
        if let Some(asal) = e.source() {
            println!("Asal  : {asal}");
        }
    }
}
```

---

## 2. Ekosistem Produksi: `thiserror` vs `anyhow`

Menulis `Display`, `Error`, dan `From` secara manual seperti di atas cukup panjang jika varian error-nya banyak. Karena itulah ekosistem Rust hampir selalu memakai dua crate berikut:

| Crate | Dipakai Untuk | Kelebihan Utama |
| :--- | :--- | :--- |
| **`thiserror`** | **Library / Domain Error** | Menghasilkan `Display`, `Error`, dan `From` otomatis lewat `#[derive(Error)]` tanpa boilerplate |
| **`anyhow`** | **Aplikasi (CLI, Web Server)** | `anyhow::Result<T>` menerima error apa saja + `.context("pesan jelas")` untuk jejak debugging |

> [!NOTE]
> Contoh di bawah memerlukan `thiserror = "2"` dan `anyhow = "1"` di `Cargo.toml` sehingga diberi label `ignore` agar tidak dijalankan mentah tanpa proyek Cargo.

```rust,ignore
// 1. Gaya `thiserror` (untuk error terstruktur yang bisa di-match)
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Gagal baca file: {0}")]
    Io(#[from] std::io::Error),

    #[error("Angka tidak valid: {0}")]
    Parse(#[from] std::num::ParseIntError),
}

// 2. Gaya `anyhow` (untuk aplikasi akhir yang butuh konteks jelas)
use anyhow::{Context, Result};

fn baca_konfig() -> Result<u16> {
    let isi = std::fs::read_to_string("config.txt")
        .context("Pastikan file config.txt ada di folder kerja")?;
    let port: u16 = isi.trim().parse()
        .context("Isi config.txt harus berupa nomor port (0-65535)")?;
    Ok(port)
}
```

---

## 3. Waktu & Pengukuran Performa (`std::time`)

Rust memisahkan tipe waktu dengan sangat jelas agar kamu tidak tertukar antara **mengukur durasi** vs **waktu kalender**:
- **`Duration`**: rentang waktu (misal `500 ms`, `2 detik`). Dibuat dengan `Duration::from_secs(2)` atau `Duration::from_millis(50)`.
- **`Instant`**: jam monotonik (*stopwatch*) — **selalu maju**, tidak pernah mundur walau jam sistem OS diubah user atau *NTP sync*. Ideal untuk mengukur lama eksekusi kode (`.elapsed()`).
- **`SystemTime`**: waktu jam dinding (*wall-clock*) sejak *Unix Epoch* (`1970-01-01`), dipakai untuk *timestamp* (untuk tanggal/zona waktu lengkap seperti `2026-12-05 08:00 WIB`, ekosistem Rust biasanya memakai crate `chrono` atau `jiff`).

```rust
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn main() {
    // 1. Mengukur lama eksekusi dengan Instant
    let mulai = Instant::now();
    thread::sleep(Duration::from_millis(30));
    let durasi = mulai.elapsed();
    println!("Selesai dalam: {:.2?}", durasi);

    // 2. Operasi aritmatika Duration yang aman
    let batas = Duration::from_secs(5);
    let sisa = batas.saturating_sub(durasi);
    println!("Sisa waktu dari 5 detik: {:?}", sisa);

    // 3. Unix timestamp saat ini
    let epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    println!("Unix timestamp (detik): {}", epoch.as_secs());
}
```

---

## 4. Environment Variable (`std::env`) & Eksekusi Perintah OS (`std::process::Command`)

### A. Membaca Environment Variable (`std::env::var`)
Sangat umum dipakai untuk membaca konfigurasi sensitif seperti `PORT`, `DATABASE_URL`, atau `RUST_LOG` tanpa menaruhnya di kode sumber:
- `env::var("NAMA")` mengembalikan `Result<String, VarError>` (`Err` jika tidak diset atau bukan UTF-8 valid).
- Kombinasikan dengan `.unwrap_or_else(|_| "nilai_default".to_string())` untuk fallback aman.

### B. Menjalankan Perintah Terminal dari Rust (`std::process::Command`)
`Command` memungkinkan aplikasi Rust menjalankan program lain (misal `git`, `rustc`, `cargo`, atau skrip CLI) dan membaca `stdout`, `stderr`, serta kode keluarnya (`status.success()`).

```rust
use std::env;
use std::process::Command;

fn main() {
    // 1. Membaca env var dengan nilai cadangan
    let mode = env::var("APP_MODE").unwrap_or_else(|_| String::from("development"));
    println!("Mode aplikasi: {mode}");

    // 2. Menjalankan perintah eksternal (contoh: cek versi rustc)
    let hasil = Command::new("rustc")
        .arg("--version")
        .output();

    match hasil {
        Ok(out) if out.status.success() => {
            let teks = String::from_utf8_lossy(&out.stdout);
            println!("Output command: {}", teks.trim());
        }
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr);
            eprintln!("Command gagal (kode {:?}): {}", out.status.code(), err.trim());
        }
        Err(e) => eprintln!("Gagal menjalankan program: {e}"),
    }
}
```

> [!TIP]
> **Kenapa pakai `Command::new("program").arg("arg1")` alih-alih string shell tunggal?**
> Mengirim argumen satu per satu lewat `.arg(...)` atau `.args([...])` jauh lebih aman karena **mencegah *shell injection*** dan otomatis menangani spasi pada nama file/path di Windows maupun Linux!

---

<div align="center">

⬅️ [Bab 16: Trait Lanjutan & Arsitektur Modul](../16-trait-lanjutan-deref-dan-arsitektur-modul/materi.md) · [📝 Kerjakan Soal Bab 17](./soal.md) · ➡️ [Bab 18: Concurrency Lanjutan & Async Praktis](../18-concurrency-lanjutan-dan-async-praktis/materi.md)

</div>
