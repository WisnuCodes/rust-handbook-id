[🏠 Daftar Isi](../README.md) · [⬅️ Bab 09](../09-pattern-matching-lanjutan-dan-parsing/materi.md) · [📝 Latihan Soal Bab 10](./soal.md)

# 🟡 Bab 10: File I/O, Argumen CLI, dan Unit Testing

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 09 (Pattern Matching & Parsing `FromStr`)](../09-pattern-matching-lanjutan-dan-parsing/materi.md)**. Setelah mampu mem-parsing teks menjadi struct/enum, sekarang kita belajar membaca/menulis file nyata (`std::fs`, `BufReader`), mengambil argumen CLI, dan memverifikasi logika program lewat unit test `#[test]`—sebelum mengenal manajemen proyek Cargo & macro di [Bab 11](../11-cargo-crates-macro-dan-ekosistem/materi.md).
>
> **Target Belajar Bab Ini:**
> - Membaca dan menulis file secara aman & hemat memori (`std::fs`, `OpenOptions`, `BufReader`, `BufWriter`).
> - Mengelola path file lintas sistem operasi memakai `Path` & `PathBuf`.
> - Membaca argumen terminal (`env::args`) dan input keyboard (`io::stdin`).
> - Menulis unit test & integration test otomatis bawaan Rust (`cargo test`).

---

## 1. File I/O (`std::fs` dan `std::io`)

### A. Membaca & Menulis Seluruh File (`std::fs`)
Semua operasi file berpotensi gagal (misalnya file tidak ada atau tidak punya izin tulis), sehingga semuanya mengembalikan `std::io::Result<T>`. Memakai `fn main() -> io::Result<()>` membuat kita bisa memakai operator `?` langsung di `main()` agar kode tetap ringkas.

Cocok untuk file konfigurasi atau teks berukuran kecil hingga menengah:

```rust
use std::fs;
use std::io;

fn main() -> io::Result<()> {
    // 1. Menulis teks ke file (membuat file baru atau menimpa isi lama)
    fs::write("catatan.txt", "Halo dari Rust!\nBaris kedua.")?;

    // 2. Membaca seluruh isi file menjadi String
    let isi = fs::read_to_string("catatan.txt")?;
    println!("Isi file:\n{isi}");

    // 3. Mengecek keberadaan file & menghapus file
    if std::path::Path::new("catatan.txt").exists() {
        fs::remove_file("catatan.txt")?;
    }

    Ok(())
}
```

### B. Menambah Baris di Akhir File (*Append*) dengan `OpenOptions`
Karena `fs::write` menimpa isi lama, gunakan `OpenOptions` saat ingin menambahkan baris (misalnya file log):
```rust
use std::fs::OpenOptions;
use std::io::Write;

fn tulis_log(pesan: &str) -> std::io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true) // Buat file jika belum ada
        .append(true) // Tulis di akhir file, jangan timpa isi lama
        .open("app.log")?;

    writeln!(file, "{pesan}")?;
    Ok(())
}

fn main() -> std::io::Result<()> {
    tulis_log("Aplikasi dijalankan")?;
    std::fs::remove_file("app.log")?;
    Ok(())
}
```

### C. Membaca File Besar Baris per Baris (`BufReader`)
> [!WARNING]
> Jangan memakai `fs::read_to_string` pada file berukuran ratusan MB atau GB karena seluruh isinya langsung dimuat ke RAM sekaligus! Gunakan `BufReader` agar file dibaca bertahap (*streaming*) baris demi baris.

```rust
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn hitung_baris_error(path: &str) -> io::Result<usize> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut jumlah = 0;
    for baris_res in reader.lines() {
        let baris = baris_res?;
        if baris.contains("ERROR") {
            jumlah += 1;
        }
    }
    Ok(jumlah)
}

fn main() -> io::Result<()> {
    std::fs::write("tes.log", "INFO ok\nERROR gagal\n")?;
    println!("Jumlah ERROR: {}", hitung_baris_error("tes.log")?);
    std::fs::remove_file("tes.log")?;
    Ok(())
}
```

### D. `Path` dan `PathBuf` (Aman Lintas OS Windows `\` vs Linux `/`)
Jangan menggabungkan path folder secara manual dengan string seperti `format!("{dir}\\{file}")` karena pemisah folder di Windows (`\`) berbeda dengan Linux/macOS (`/`).
- **`PathBuf`** (mirip `String` — bisa diubah dengan `.push(...)`).
- **`&Path`** (mirip `&str` — pinjaman untuk membaca ekstensi/nama file).
```rust
use std::path::PathBuf;

fn main() {
    let mut path = PathBuf::from("data");
    path.push("laporan");
    path.push("2026.csv");
    println!("Ekstensi: {:?}", path.extension()); // Some("csv")
    println!("Nama file: {:?}", path.file_name()); // Some("2026.csv")
}
```

---

## 2. Input Terminal: `env::args` & `io::stdin`

### A. Argumen Command Line (`std::env::args`)
Saat menjalankan `cargo run -- Budi`, argumen dari terminal bisa dibaca lewat `std::env::args()`.
- Elemen pertama `args[0]` selalu berisi path/nama program yang dijalankan.
- Argumen dari user dimulai dari **`args[1]`**, sehingga kita wajib mengecek `args.len() < 2` dulu agar tidak *panic* (*index out of bounds*)!
- Gunakan **`eprintln!`** untuk mencetak pesan error ke `stderr` agar tidak tercampur dengan output utama (`stdout`).
```rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Pemakaian: {} <nama>", args[0]);
        return;
    }
    println!("Halo, {}!", args[1]);
}
```

### B. Input Interaktif dari Keyboard (`stdin`)
Kenapa di bawah ada `io::stdout().flush().unwrap()`? Karena `print!` (tanpa `ln`) biasanya menahan teks di *buffer* sampai muncul baris baru `\n`. Tanpa `.flush()`, prompt `"Masukkan nama Anda: "` bisa tidak muncul sebelum user menekan Enter!
Dan karena `read_line(&mut input)` ikut menyertakan karakter Enter (`\n` / `\r\n`) di akhir string, kita membersihkannya dengan **`.trim()`**.
```rust
use std::io::{self, Write};

fn tanya(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().unwrap(); // Penting agar prompt langsung tampil sebelum Enter!

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Gagal membaca input");
    input.trim().to_string()
}

fn main() {
    let nama = tanya("Masukkan nama Anda: ");
    println!("Halo, {nama}!");
}
```

---

## 3. Unit Testing Bawaan Rust (`cargo test`)

Rust memiliki sistem pengujian terintegrasi langsung tanpa perlu menginstall library test eksternal.
- **`#[cfg(test)]`** memberi tahu compiler agar modul `tests` **hanya dikompilasi saat menjalankan `cargo test`** (tidak membesarkan ukuran file build produksi).
- **`use super::*;`** mengimpor semua fungsi dari modul induk (termasuk fungsi private!) agar bisa diuji.
- Macro assertion utama:
  - `assert!(kondisi)` → lulus jika `true`
  - `assert_eq!(kiri, kanan)` → lulus jika sama (dan mencetak keduanya jika gagal)
  - `assert_ne!(kiri, kanan)` → lulus jika berbeda
  - `#[should_panic(expected = "...")]` → test justru dianggap lulus jika fungsi memicu `panic!` yang pesannya sesuai.

```rust
pub fn bagi(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("Tidak bisa membagi dengan nol!");
    }
    a / b
}

fn main() {
    println!("10 / 2 = {}", bagi(10, 2));
}

// Modul test hanya dikompilasi saat menjalankan `cargo test`
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tes_bagi_normal() {
        assert_eq!(bagi(10, 2), 5);
        assert_ne!(bagi(10, 2), 4);
    }

    #[test]
    #[should_panic(expected = "nol")]
    fn tes_bagi_nol_harus_panic() {
        bagi(10, 0);
    }

    #[test]
    fn tes_menggunakan_result() -> Result<(), String> {
        let angka: i32 = "42".parse().map_err(|_| "Gagal parse".to_string())?;
        assert!(angka > 0);
        Ok(())
    }
}
```

| Perintah Test | Kegunaan |
| :--- | :--- |
| `cargo test` | Menjalankan semua unit test, integration test, & doc test |
| `cargo test tes_bagi` | Menjalankan hanya test yang namanya mengandung `tes_bagi` |
| `cargo test -- --nocapture` | Menampilkan output `println!` di dalam fungsi test |

---

<div align="center">

⬅️ [Bab 09: Pattern Matching & Parsing](../09-pattern-matching-lanjutan-dan-parsing/materi.md) · [📝 Kerjakan Soal Bab 10](./soal.md) · ➡️ [Bab 11: Cargo, Macro & Ekosistem](../11-cargo-crates-macro-dan-ekosistem/materi.md)

</div>
