[🏠 Daftar Isi](../README.md) · [⬅️ Bab 09](../09-pattern-matching-lanjutan-dan-parsing/materi.md) · [📝 Latihan Soal Bab 10](./soal.md)

# 🟡 Bab 10: File I/O, Argumen CLI, dan Unit Testing

> [!NOTE]
> **Target Belajar Bab Ini:**
> - Membaca dan menulis file secara aman & hemat memori (`std::fs`, `OpenOptions`, `BufReader`, `BufWriter`).
> - Mengelola path file lintas sistem operasi memakai `Path` & `PathBuf`.
> - Membaca argumen terminal (`env::args`) dan input keyboard (`io::stdin`).
> - Menulis unit test & integration test otomatis bawaan Rust (`cargo test`).

---

## 1. File I/O (`std::fs` dan `std::io`)

### A. Membaca & Menulis Seluruh File (`std::fs`)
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
```

### D. `Path` dan `PathBuf` (Aman Lintas OS Windows `\` vs Linux `/`)
```rust
use std::path::PathBuf;

let mut path = PathBuf::from("data");
path.push("laporan");
path.push("2026.csv");
println!("Ekstensi: {:?}", path.extension()); // Some("csv")
println!("Nama file: {:?}", path.file_name()); // Some("2026.csv")
```

---

## 2. Input Terminal: `env::args` & `io::stdin`

### A. Argumen Command Line (`std::env::args`)
Elemen pertama `args[0]` selalu berisi path/nama program yang dijalankan:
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
```rust
use std::io::{self, Write};

fn tanya(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().unwrap(); // Penting agar prompt langsung tampil sebelum Enter!

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Gagal membaca input");
    input.trim().to_string()
}
```

---

## 3. Unit Testing Bawaan Rust (`cargo test`)

Rust memiliki sistem pengujian terintegrasi langsung tanpa perlu menginstall library test eksternal.

```rust
pub fn bagi(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("Tidak bisa membagi dengan nol!");
    }
    a / b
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
