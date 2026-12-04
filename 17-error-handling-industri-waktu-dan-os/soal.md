[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 17](./materi.md) · [➡️ Materi Bab 18](../18-concurrency-lanjutan-dan-async-praktis/materi.md)

# 📝 Soal Latihan Bab 17: Error Handling Industri, Waktu & OS Command

**Daftar Progres:**
- [ ] Soal 1 — Menggabungkan Error dengan `Box<dyn Error>` (`🟢 Mudah`)
- [ ] Soal 2 — Custom Error dengan `Display`, `Error`, dan `From` (`🟡 Menengah`)
- [ ] Soal 3 — Stopwatch Sederhana dengan `Instant` & `Duration` (`🟢 Mudah`)
- [ ] Soal 4 — Pembaca Environment & Runner Perintah `cargo --version` (`🟡 Menengah`)

---

## Soal 1 (`🟢 Mudah`) — Fungsi Pembaca Konfigurasi dengan `Box<dyn Error>`

Buat fungsi `baca_jumlah_worker(teks: &str) -> Result<usize, Box<dyn std::error::Error>>` yang mem-parse `teks` menjadi `usize`, lalu pastikan nilainya `>= 1` (jika `0`, kembalikan error string `"Minimal harus 1 worker".into()`).

<details><summary>💡 Petunjuk</summary>

String literal `&str` maupun `String` bisa langsung diubah menjadi `Box<dyn std::error::Error>` menggunakan `.into()`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
use std::error::Error;

fn baca_jumlah_worker(teks: &str) -> Result<usize, Box<dyn Error>> {
    let n: usize = teks.trim().parse()?;
    if n == 0 {
        return Err("Minimal harus 1 worker".into());
    }
    Ok(n)
}

fn main() {
    println!("{:?}", baca_jumlah_worker("4"));
    println!("{:?}", baca_jumlah_worker("0"));
    println!("{:?}", baca_jumlah_worker("abc"));
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Custom Error Enum dengan `From`

Buat `enum UmurError` dengan dua varian:
- `BukanAngka(std::num::ParseIntError)`
- `DiLuarRentang(i32)` (jika umur `< 0` atau `> 150`)

Implementasikan `Display`, `std::error::Error`, dan `From<ParseIntError>` agar fungsi `validasi_umur(s: &str) -> Result<u8, UmurError>` bisa langsung memakai `s.trim().parse::<i32>()?`.

<details><summary>💡 Petunjuk</summary>

Setelah parse ke `i32`, cek `if !(0..=150).contains(&umur) { return Err(UmurError::DiLuarRentang(umur)); }`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum UmurError {
    BukanAngka(ParseIntError),
    DiLuarRentang(i32),
}

impl fmt::Display for UmurError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UmurError::BukanAngka(e) => write!(f, "Input bukan angka valid: {e}"),
            UmurError::DiLuarRentang(u) => write!(f, "Umur {u} di luar rentang 0..=150"),
        }
    }
}

impl Error for UmurError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            UmurError::BukanAngka(e) => Some(e),
            UmurError::DiLuarRentang(_) => None,
        }
    }
}

impl From<ParseIntError> for UmurError {
    fn from(e: ParseIntError) -> Self {
        UmurError::BukanAngka(e)
    }
}

fn validasi_umur(s: &str) -> Result<u8, UmurError> {
    let angka: i32 = s.trim().parse()?;
    if !(0..=150).contains(&angka) {
        return Err(UmurError::DiLuarRentang(angka));
    }
    Ok(angka as u8)
}

fn main() {
    for input in ["25", "200", "dua puluh"] {
        match validasi_umur(input) {
            Ok(u) => println!("'{input}' -> Valid: {u} tahun"),
            Err(e) => println!("'{input}' -> Error: {e}"),
        }
    }
}
```
</details>

---

## Soal 3 (`🟢 Mudah`) — Mengukur Waktu Proses dengan `Instant`

Buat fungsi `ukur_waktu<F: FnOnce()>(label: &str, tugas: F)` yang mengukur berapa milidetik fungsi/closure `tugas` berjalan menggunakan `Instant::now()` dan `.elapsed()`, lalu mencetak hasilnya.

<details><summary>💡 Petunjuk</summary>

Gunakan `let awal = Instant::now(); tugas(); println!("{label}: {} ms", awal.elapsed().as_millis());`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
use std::thread;
use std::time::{Duration, Instant};

fn ukur_waktu<F: FnOnce()>(label: &str, tugas: F) {
    let awal = Instant::now();
    tugas();
    let durasi = awal.elapsed();
    println!("[{label}] selesai dalam {} ms ({:.2?})", durasi.as_millis(), durasi);
}

fn main() {
    ukur_waktu("Hitung cepat", || {
        let total: u64 = (1..=100_000).sum();
        println!("Total = {total}");
    });
    ukur_waktu("Simulasi I/O", || {
        thread::sleep(Duration::from_millis(25));
    });
}
```
</details>

---

## Soal 4 (`🟡 Menengah`) — Membaca Env & Menjalankan `cargo --version`

Buat program yang:
1. Membaca env var `TARGET_TOOL` (default `"cargo"` jika tidak diset).
2. Menjalankan `<tool> --version` memakai `std::process::Command` dan mencetak output-nya jika sukses.

<details><summary>💡 Petunjuk</summary>

Gunakan `env::var("TARGET_TOOL").unwrap_or_else(|_| String::from("cargo"))` lalu teruskan ke `Command::new(&tool).arg("--version").output()`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
use std::env;
use std::process::Command;

fn main() {
    let tool = env::var("TARGET_TOOL").unwrap_or_else(|_| String::from("cargo"));
    match Command::new(&tool).arg("--version").output() {
        Ok(out) if out.status.success() => {
            println!("Versi {tool}: {}", String::from_utf8_lossy(&out.stdout).trim());
        }
        Ok(out) => {
            eprintln!("Gagal ({:?}): {}", out.status.code(), String::from_utf8_lossy(&out.stderr));
        }
        Err(e) => eprintln!("Tidak bisa menjalankan '{tool}': {e}"),
    }
}
```
</details>
