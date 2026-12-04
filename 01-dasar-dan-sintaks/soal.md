[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 01](./materi.md) · [➡️ Materi Bab 02](../02-ownership-borrowing-dan-struct/materi.md)

# 📝 Soal Latihan Bab 01: Dasar dan Sintaks

> [!TIP]
> Coba tulis dan jalankan solusi kamu di `src/main.rs` (atau `src/bin/bab01_soal1.rs`) sebelum membuka kunci jawaban!

**Daftar Progres:**
- [ ] Soal 1 — Kalkulator Diskon Toko (`🟢 Sangat Mudah`)
- [ ] Soal 2 — Konversi Suhu dengan Tuple (`🟢 Mudah`)
- [ ] Soal 3 — FizzBuzz Klasik (`🟢 Mudah`)
- [ ] Soal 4 — Statistik Array Sederhana (`🟢 Mudah+`)
- [ ] Soal 5 — Pembersih & Pembentuk Slug URL (`🟡 Mudah–Menengah`)

---

## Soal 1 (`🟢 Sangat Mudah`) — Kalkulator Diskon Toko

Buat fungsi `hitung_harga_akhir(harga: f64, diskon_persen: f64) -> f64` yang menghitung harga setelah diskon.
- **Aturan:** Jika `diskon_persen < 0.0` atau `diskon_persen > 100.0`, anggap tidak ada diskon (kembalikan `harga` apa adanya).
- **Contoh Uji:**
  - `hitung_harga_akhir(100_000.0, 20.0)` -> `80000.0`
  - `hitung_harga_akhir(50_000.0, 150.0)` -> `50000.0`

<details>
<summary>💡 Petunjuk (Hint)</summary>

Gunakan `if diskon_persen < 0.0 || diskon_persen > 100.0 { return harga; }` di awal fungsi untuk *early return*, lalu hitung `harga - (harga * diskon_persen / 100.0)` tanpa tanda `;`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
fn hitung_harga_akhir(harga: f64, diskon_persen: f64) -> f64 {
    if diskon_persen < 0.0 || diskon_persen > 100.0 {
        return harga; // Early return jika diskon tidak masuk akal
    }
    harga - (harga * (diskon_persen / 100.0)) // Expression (tanpa ;)
}

fn main() {
    println!("Harga akhir: {}", hitung_harga_akhir(100_000.0, 20.0));   // 80000
    println!("Diskon invalid: {}", hitung_harga_akhir(50_000.0, 150.0)); // 50000
}
```
**Bedah Kode:** Operator `||` berarti ATAU. Di Rust, kedua sisi perbandingan dengan `f64` harus sama-sama bertipe float (pakai `0.0` dan `100.0`, bukan `0` dan `100`).

</details>

---

## Soal 2 (`🟢 Mudah`) — Konversi Suhu dengan Tuple

Buat fungsi `konversi_suhu(celcius: f64) -> (f64, f64)` yang mengembalikan tuple `(fahrenheit, kelvin)`.
- Rumus Fahrenheit: `(celcius * 9.0 / 5.0) + 32.0`
- Rumus Kelvin: `celcius + 273.15`
- Di `main()`, lakukan *destructuring* hasil tuple (`let (f, k) = ...`) lalu cetak dengan 2 angka di belakang koma (`{f:.2}`).

<details>
<summary>💡 Petunjuk (Hint)</summary>

Di baris terakhir fungsi, cukup kembalikan `(fahrenheit, kelvin)` tanpa titik koma `;`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
fn konversi_suhu(celcius: f64) -> (f64, f64) {
    let fahrenheit = (celcius * 9.0 / 5.0) + 32.0;
    let kelvin = celcius + 273.15;
    (fahrenheit, kelvin)
}

fn main() {
    let (f, k) = konversi_suhu(25.0);
    println!("25.00°C = {f:.2}°F = {k:.2}K");
}
```
**Bedah Kode:** Tuple memudahkan sebuah fungsi mengembalikan lebih dari 1 nilai sekaligus tanpa perlu membuat `struct` terlebih dahulu.

</details>

---

## Soal 3 (`🟢 Mudah`) — FizzBuzz Klasik

Cetak angka dari `1` sampai `30` (**inklusif**):
- Jika habis dibagi `3` dan `5` -> cetak `"FizzBuzz"`
- Jika hanya habis dibagi `3` -> cetak `"Fizz"`
- Jika hanya habis dibagi `5` -> cetak `"Buzz"`
- Selain itu -> cetak angkanya sendiri.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Gunakan `for n in 1..=30` (bukan `1..30`!) dan cek kondisi `n % 15 == 0` (atau `n % 3 == 0 && n % 5 == 0`) **paling pertama** sebelum cek `n % 3` atau `n % 5`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
fn main() {
    for n in 1..=30 {
        if n % 15 == 0 {
            println!("FizzBuzz");
        } else if n % 3 == 0 {
            println!("Fizz");
        } else if n % 5 == 0 {
            println!("Buzz");
        } else {
            println!("{n}");
        }
    }
}
```
**Bedah Kode:** Urutan pengecekan sangat penting. Jika `n % 3 == 0` diletakkan di atas, angka `15` hanya akan mencetak `"Fizz"` dan tidak pernah masuk ke `"FizzBuzz"`.

</details>

---

## Soal 4 (`🟢 Mudah+`) — Statistik Array Sederhana

Diberikan array tetap: `let nilai = [78, 92, 65, 88, 100, 70];`
Buat fungsi `ringkasan_nilai(data: &[i32]) -> (i32, i32, f64)` yang mengembalikan `(nilai_terendah, nilai_tertinggi, rata_rata)`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Inisialisasi `min` dan `max` dengan `data[0]`. Saat menghitung rata-rata, Rust tidak mengizinkan pembagian langsung `i32 / usize`, jadi ubah keduanya dengan `as f64`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
fn ringkasan_nilai(data: &[i32]) -> (i32, i32, f64) {
    let mut min = data[0];
    let mut max = data[0];
    let mut total = 0;

    for &x in data {
        if x < min {
            min = x;
        }
        if x > max {
            max = x;
        }
        total += x;
    }

    let rata_rata = total as f64 / data.len() as f64;
    (min, max, rata_rata)
}

fn main() {
    let nilai = [78, 92, 65, 88, 100, 70];
    let (min, max, rata) = ringkasan_nilai(&nilai);
    println!("Min: {min}, Max: {max}, Rata-rata: {rata:.2}");
}
```
**Bedah Kode:** Parameter `data: &[i32]` (*slice*) lebih fleksibel daripada `&[i32; 6]` karena bisa menerima array dengan panjang berapa pun maupun `Vec<i32>`.

</details>

---

## Soal 5 (`🟡 Mudah–Menengah`) — Pembersih & Pembentuk Slug URL

Buat fungsi `buat_slug(judul: &str) -> String` yang mengubah judul artikel menjadi format URL slug:
1. Hapus spasi di awal dan akhir.
2. Ubah semua huruf menjadi huruf kecil.
3. Ganti spasi menjadi tanda hubung `-`.
4. **Tantangan Ekstra:** Jika di tengah kalimat ada spasi ganda (misal `"  Belajar   Rust   Dasar  "`), hasilnya harus tetap rapi `"belajar-rust-dasar"`, bukan `"belajar---rust---dasar"`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Daripada `.trim().replace(' ', "-")`, coba gunakan `.split_whitespace()` yang otomatis memecah teks berdasarkan spasi berlebih menjadi potongan kata-kata bersih, lalu gabungkan lagi dengan `.join("-")`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

```rust
fn buat_slug(judul: &str) -> String {
    let kata: Vec<String> = judul
        .split_whitespace()           // Membuang spasi berlebih di awal, tengah, & akhir
        .map(|k| k.to_lowercase())    // Ubah tiap kata jadi huruf kecil
        .collect();
    kata.join("-")
}

fn main() {
    println!("{}", buat_slug("  Belajar Rust Dari Nol  "));       // belajar-rust-dari-nol
    println!("{}", buat_slug("  Belajar   Rust   Dari   Nol  ")); // belajar-rust-dari-nol
}
```
**Bedah Kode:** `.split_whitespace()` menghasilkan iterator potongan `&str` tanpa spasi kosong sama sekali, lalu `.map(...).collect()` mengumpulkannya menjadi `Vec<String>` sebelum digabung dengan `-`.

</details>

---

<div align="center">

⬅️ [Materi Bab 01](./materi.md) · ➡️ [Bab 02: Ownership, Borrowing & Struct](../02-ownership-borrowing-dan-struct/materi.md)

</div>
