[🏠 Daftar Isi](../README.md) · [⬅️ Bab 11](../11-cargo-crates-macro-dan-ekosistem/materi.md) · [🟡 Level 2: Menengah](./level-2-menengah.md) · [🔴 Level 3: Susah](./level-3-susah.md)

# 🟢 Bank Soal Komprehensif — Level 1: Mudah

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Halaman ini adalah **pos evaluasi komprehensif setelah menyelesaikan [Bab 01](../01-dasar-dan-sintaks/materi.md)–[Bab 11](../11-cargo-crates-macro-dan-ekosistem/materi.md)**. Level 1 memfokuskan latihan campuran materi dasar (variabel, operator, kontrol alur, format specifier) sebelum naik ke [Level 2: Menengah](./level-2-menengah.md).
>
> Kumpulan **10 soal dasar** untuk memantapkan variabel, tuple, array, operator (termasuk bitwise), percabangan, perulangan, string dasar, dan format specifier.

**Daftar Progres:**
- [ ] #1 Penukar Nilai Tuple
- [ ] #2 Cek Tahun Kabisat
- [ ] #3 Faktorial dengan `for`
- [ ] #4 Konversi Detik ke `JJ:MM:DD`
- [ ] #5 Nilai Maksimum Array Manual
- [ ] #6 Hitung Huruf Vokal
- [ ] #7 Penentu Grade Nilai (`match` Range)
- [ ] #8 Generator Fibonacci dengan `loop`
- [ ] #9 Cek Ganjil/Genap dengan Bitwise `&`
- [ ] #10 Balik Urutan `Vec` di Tempat

---

### 1. Penukar Nilai Tuple
Buat fungsi `tukar(pasangan: (i32, i32)) -> (i32, i32)` yang membalik posisi dua angka.

<details><summary>💡 Petunjuk</summary>

Lakukan *destructuring* pada parameter: `fn tukar((a, b): (i32, i32))` lalu kembalikan `(b, a)`.

</details>
<details><summary>✅ Kunci Jawaban #1</summary>

```rust
fn tukar((a, b): (i32, i32)) -> (i32, i32) {
    (b, a)
}

fn main() {
    println!("{:?}", tukar((10, 20))); // (20, 10)
}
```
</details>

---

### 2. Cek Tahun Kabisat (Operator Logika & Relasional)
Buat fungsi `adalah_kabisat(tahun: u32) -> bool` dengan aturan: habis dibagi `400`, ATAU (habis dibagi `4` DAN tidak habis dibagi `100`).

<details><summary>💡 Petunjuk</summary>

Gabungkan kondisi menggunakan `||` dan `&&`: `(tahun % 400 == 0) || (tahun % 4 == 0 && tahun % 100 != 0)`.

</details>
<details><summary>✅ Kunci Jawaban #2</summary>

```rust
fn adalah_kabisat(tahun: u32) -> bool {
    (tahun % 400 == 0) || (tahun % 4 == 0 && tahun % 100 != 0)
}

fn main() {
    println!("2000: {}, 1900: {}, 2024: {}", adalah_kabisat(2000), adalah_kabisat(1900), adalah_kabisat(2024));
}
```
</details>

---

### 3. Faktorial dengan `for`
Buat fungsi `faktorial(n: u64) -> u64` (`faktorial(5) == 120`, `faktorial(0) == 1`).

<details><summary>💡 Petunjuk</summary>

Mulai `let mut hasil = 1;` dan loop `for i in 1..=n` (jika `n == 0`, loop tidak berjalan dan mengembalikan `1`).

</details>
<details><summary>✅ Kunci Jawaban #3</summary>

```rust
fn faktorial(n: u64) -> u64 {
    let mut hasil = 1;
    for i in 1..=n {
        hasil *= i;
    }
    hasil
}

fn main() {
    println!("5! = {}, 0! = {}", faktorial(5), faktorial(0));
}
```
</details>

---

### 4. Konversi Detik ke `JJ:MM:DD` dengan Format Specifier
Buat fungsi `format_waktu(total_detik: u32) -> String` yang mengubah `3665` detik menjadi `"01:01:05"`.

<details><summary>💡 Petunjuk</summary>

`jam = total_detik / 3600`, `menit = (total_detik % 3600) / 60`, `detik = total_detik % 60`. Cetak dengan `{jam:02}`.

</details>
<details><summary>✅ Kunci Jawaban #4</summary>

```rust
fn format_waktu(total_detik: u32) -> String {
    let jam = total_detik / 3600;
    let menit = (total_detik % 3600) / 60;
    let detik = total_detik % 60;
    format!("{jam:02}:{menit:02}:{detik:02}")
}

fn main() {
    println!("{}", format_waktu(3665)); // 01:01:05
}
```
</details>

---

### 5. Pencarian Nilai Maksimum di Array Tanpa `.max()`
Buat fungsi `nilai_tertinggi(arr: &[i32]) -> Option<i32>` secara manual. Kembalikan `None` jika array kosong.

<details><summary>💡 Petunjuk</summary>

Cek `if arr.is_empty() { return None; }` dulu, lalu set `let mut maks = arr[0];` dan loop `&arr[1..]`.

</details>
<details><summary>✅ Kunci Jawaban #5</summary>

```rust
fn nilai_tertinggi(arr: &[i32]) -> Option<i32> {
    if arr.is_empty() {
        return None;
    }
    let mut maks = arr[0];
    for &x in &arr[1..] {
        if x > maks {
            maks = x;
        }
    }
    Some(maks)
}

fn main() {
    println!("{:?}", nilai_tertinggi(&[4, 19, 2, 33, 8])); // Some(33)
    println!("{:?}", nilai_tertinggi(&[]));                 // None
}
```
</details>

---

### 6. Hitung Huruf Vokal
Buat fungsi `hitung_vokal(teks: &str) -> usize` yang menghitung jumlah huruf `a, i, u, e, o` (abaikan huruf besar/kecil).

<details><summary>💡 Petunjuk</summary>

Gunakan `teks.chars().filter(|c| matches!(c.to_ascii_lowercase(), 'a' | 'i' | 'u' | 'e' | 'o')).count()`.

</details>
<details><summary>✅ Kunci Jawaban #6</summary>

```rust
fn hitung_vokal(teks: &str) -> usize {
    teks.chars()
        .filter(|c| matches!(c.to_ascii_lowercase(), 'a' | 'i' | 'u' | 'e' | 'o'))
        .count()
}

fn main() {
    println!("{}", hitung_vokal("Belajar Rust Itu Seru")); // 8
}
```
</details>

---

### 7. Tebak Grade Nilai dengan `match` Range
Buat fungsi `grade(skor: u8) -> &'static str` (`90..=100` -> `"A"`, `80..=89` -> `"B"`, `70..=79` -> `"C"`, `60..=69` -> `"D"`, `0..=59` -> `"E"`, selain itu -> `"Tidak Valid"`).

<details><summary>💡 Petunjuk</summary>

Susun lengan `match skor` dengan rentang inklusif `..=` dan akhiri dengan `_ => "Tidak Valid"`.

</details>
<details><summary>✅ Kunci Jawaban #7</summary>

```rust
fn grade(skor: u8) -> &'static str {
    match skor {
        90..=100 => "A",
        80..=89 => "B",
        70..=79 => "C",
        60..=69 => "D",
        0..=59 => "E",
        _ => "Tidak Valid",
    }
}

fn main() {
    println!("85 -> {}, 105 -> {}", grade(85), grade(105));
}
```
</details>

---

### 8. Generator Deret Fibonacci Hingga Batas N dengan `loop`
Buat fungsi `fibonacci_dibawah(batas: u32) -> Vec<u32>` yang menghasilkan seluruh bilangan Fibonacci `< batas` menggunakan `loop`.

<details><summary>💡 Petunjuk</summary>

Simpan `(mut a, mut b) = (0, 1)`. Di tiap putaran `loop`, jika `a >= batas` langsung `break;`, jika belum masukkan `a` lalu geser `a = b; b = berikut;`.

</details>
<details><summary>✅ Kunci Jawaban #8</summary>

```rust
fn fibonacci_dibawah(batas: u32) -> Vec<u32> {
    let mut hasil = Vec::new();
    let (mut a, mut b) = (0u32, 1u32);
    loop {
        if a >= batas {
            break;
        }
        hasil.push(a);
        let berikut = a + b;
        a = b;
        b = berikut;
    }
    hasil
}

fn main() {
    println!("{:?}", fibonacci_dibawah(50)); // [0, 1, 1, 2, 3, 5, 8, 13, 21, 34]
}
```
</details>

---

### 9. Cek Ganjil / Genap Menggunakan Bitwise AND
Tanpa memakai `% 2`, buat fungsi `apakah_genap(n: i32) -> bool` menggunakan operator bitwise `&`.

<details><summary>💡 Petunjuk</summary>

Bit paling kanan suatu angka bernilai `0` jika genap dan `1` jika ganjil, jadi periksa `(n & 1) == 0`.

</details>
<details><summary>✅ Kunci Jawaban #9</summary>

```rust
fn apakah_genap(n: i32) -> bool {
    (n & 1) == 0
}

fn main() {
    println!("4: {}, 7: {}", apakah_genap(4), apakah_genap(7));
}
```
</details>

---

### 10. Balik Urutan Elemen `Vec` di Tempat (*In-Place*)
Buat fungsi `balik_vec(data: &mut Vec<i32>)` tanpa `.reverse()` bawaan, menggunakan teknik dua pointer (`kiri`, `kanan`) + `.swap()`.

<details><summary>💡 Petunjuk</summary>

Gunakan `let mut kanan = data.len().saturating_sub(1);` agar aman saat `data` kosong, lalu `while kiri < kanan { data.swap(kiri, kanan); kiri += 1; kanan -= 1; }`.

</details>
<details><summary>✅ Kunci Jawaban #10</summary>

```rust
fn balik_vec(data: &mut Vec<i32>) {
    let mut kiri = 0;
    let mut kanan = data.len().saturating_sub(1);
    while kiri < kanan {
        data.swap(kiri, kanan);
        kiri += 1;
        kanan -= 1;
    }
}

fn main() {
    let mut v = vec![1, 2, 3, 4, 5];
    balik_vec(&mut v);
    println!("{:?}", v); // [5, 4, 3, 2, 1]
}
```
</details>

---

<div align="center">

⬅️ [Bab 11: Cargo & Macro](../11-cargo-crates-macro-dan-ekosistem/materi.md) · ➡️ [🟡 Bank Soal Level 2: Menengah](./level-2-menengah.md)

</div>
