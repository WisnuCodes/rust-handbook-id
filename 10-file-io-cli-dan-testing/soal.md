[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 10](./materi.md) · [➡️ Materi Bab 11](../11-cargo-crates-macro-dan-ekosistem/materi.md)

# 📝 Soal Latihan Bab 10: File I/O, CLI, & Unit Testing

**Daftar Progres:**
- [ ] Soal 1 — Penulis & Pembaca Catatan Harian (`🟢 Mudah`)
- [ ] Soal 2 — Mini `grep` Pencari Baris dengan `BufReader` (`🟡 Menengah`)
- [ ] Soal 3 — Menulis Modul Unit Test Lengkap (`🟡 Menengah`)
- [ ] Soal 4 — Program CLI Filter File (`BufReader` + `BufWriter`) (`🔴 Susah`)

---

## Soal 1 (`🟢 Mudah`) — Penulis & Pembaca Catatan Harian (`std::fs`)

Buat dua fungsi:
1. `simpan_catatan(path: &str, judul: &str, isi: &str) -> std::io::Result<()>` yang menyimpan teks ke file dengan format:
   ```text
   === JUDUL ===
   isi catatan...
   ```
2. `baca_catatan(path: &str) -> std::io::Result<String>` untuk membaca isi file tersebut.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Gunakan `fs::write(path, konten)` dan `fs::read_to_string(path)`. Keduanya langsung mengembalikan `io::Result<...>`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
use std::fs;
use std::io;

fn simpan_catatan(path: &str, judul: &str, isi: &str) -> io::Result<()> {
    let konten = format!("=== {} ===\n{}", judul.to_uppercase(), isi);
    fs::write(path, konten)
}

fn baca_catatan(path: &str) -> io::Result<String> {
    fs::read_to_string(path)
}

fn main() -> io::Result<()> {
    let file = "catatan_tes.txt";
    simpan_catatan(file, "Belajar File IO", "Hari ini belajar std::fs di Rust.")?;
    println!("{}", baca_catatan(file)?);
    fs::remove_file(file)?;
    Ok(())
}
```

</details>

---

## Soal 2 (`🟡 Menengah`) — Mini `grep` Pencari Baris dengan `BufReader`

Buat fungsi `cari_di_file(path: &str, kata_kunci: &str) -> std::io::Result<Vec<(usize, String)>>` yang membuka file memakai `BufReader` dan mengembalikan daftar `(nomor_baris_mulai_1, isi_baris)` untuk setiap baris yang mengandung `kata_kunci` (*case-insensitive*).

<details>
<summary>💡 Petunjuk (Hint)</summary>

Ubah `kata_kunci.to_lowercase()` sekali saja di luar loop, lalu di dalam loop `for (idx, baris_res) in reader.lines().enumerate()`, cek `baris.to_lowercase().contains(&target)`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn cari_di_file(path: &str, kata_kunci: &str) -> io::Result<Vec<(usize, String)>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let target = kata_kunci.to_lowercase();

    let mut cocok = Vec::new();
    for (idx, baris_res) in reader.lines().enumerate() {
        let baris = baris_res?;
        if baris.to_lowercase().contains(&target) {
            cocok.push((idx + 1, baris));
        }
    }

    Ok(cocok)
}

fn main() -> io::Result<()> {
    std::fs::write("sample.log", "INFO start\nERROR db fail\nwarn disk\nerror timeout\n")?;
    for (no, teks) in cari_di_file("sample.log", "error")? {
        println!("Baris {no}: {teks}");
    }
    std::fs::remove_file("sample.log")?;
    Ok(())
}
```

</details>

---

## Soal 3 (`🟡 Menengah`) — Menulis Modul Unit Test Lengkap

Diberikan fungsi:
```rust
pub fn hitung_bmi(berat_kg: f64, tinggi_m: f64) -> Result<f64, &'static str> {
    if berat_kg <= 0.0 || tinggi_m <= 0.0 {
        return Err("Berat dan tinggi harus lebih dari nol");
    }
    Ok(berat_kg / (tinggi_m * tinggi_m))
}
```
Tuliskan modul `#[cfg(test)] mod tests` dengan minimal 3 unit test:
1. Input valid (`70.0`, `1.75` -> mendekati `22.857`, cek selisih `< 0.01`).
2. Input nol atau negatif menghasilkan `Err`.
3. Input kecil tapi positif (`0.1`, `0.1`) menghasilkan `Ok`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Untuk membandingkan bilangan desimal `f64`, hindari `assert_eq!` persis dan gunakan `assert!((bmi - 22.857).abs() < 0.01);`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
pub fn hitung_bmi(berat_kg: f64, tinggi_m: f64) -> Result<f64, &'static str> {
    if berat_kg <= 0.0 || tinggi_m <= 0.0 {
        return Err("Berat dan tinggi harus lebih dari nol");
    }
    Ok(berat_kg / (tinggi_m * tinggi_m))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tes_bmi_normal() {
        let bmi = hitung_bmi(70.0, 1.75).unwrap();
        assert!((bmi - 22.857).abs() < 0.01);
    }

    #[test]
    fn tes_bmi_input_invalid() {
        assert!(hitung_bmi(0.0, 1.75).is_err());
        assert_eq!(
            hitung_bmi(-5.0, 1.70),
            Err("Berat dan tinggi harus lebih dari nol")
        );
    }

    #[test]
    fn tes_bmi_nilai_kecil_positif() {
        assert!(hitung_bmi(0.1, 0.1).is_ok());
    }
}
```

</details>

---

## Soal 4 (`🔴 Susah`) — Parser Argumen CLI + Salin File dengan Filter

Buat program CLI yang menerima argumen `<program> <file_sumber> <file_tujuan> <kata_terlarang>`:
1. Baca `file_sumber` baris demi baris dengan `BufReader`.
2. Tulis ke `file_tujuan` memakai `BufWriter` **hanya baris yang TIDAK mengandung `kata_terlarang`**.
3. Cetak jumlah baris yang disimpan dan disaring.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Gunakan `writeln!(writer, "{baris}")?` dan jangan lupa memanggil `writer.flush()?;` di akhir agar seluruh buffer benar-benar tertulis ke disk.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};

fn saring_file(sumber: &str, tujuan: &str, terlarang: &str) -> io::Result<(usize, usize)> {
    let reader = BufReader::new(File::open(sumber)?);
    let mut writer = BufWriter::new(File::create(tujuan)?);

    let (mut disimpan, mut dibuang) = (0usize, 0usize);

    for baris_res in reader.lines() {
        let baris = baris_res?;
        if baris.contains(terlarang) {
            dibuang += 1;
        } else {
            writeln!(writer, "{baris}")?;
            disimpan += 1;
        }
    }
    writer.flush()?;
    Ok((disimpan, dibuang))
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 4 {
        eprintln!("Pemakaian: {} <sumber> <tujuan> <kata_terlarang>", args[0]);
        return;
    }

    match saring_file(&args[1], &args[2], &args[3]) {
        Ok((ok, skip)) => println!("Selesai! Disimpan: {ok} baris, Disaring: {skip} baris."),
        Err(e) => eprintln!("Terjadi kesalahan I/O: {e}"),
    }
}
```

</details>

---

<div align="center">

⬅️ [Materi Bab 10](./materi.md) · ➡️ [Bab 11: Cargo, Macro & Ekosistem](../11-cargo-crates-macro-dan-ekosistem/materi.md)

</div>
