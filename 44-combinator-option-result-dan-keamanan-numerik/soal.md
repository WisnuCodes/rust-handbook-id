[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 44](./materi.md)

# 📝 Soal Latihan Bab 44: Combinator `Option`/`Result` & Keamanan Numerik

**Daftar Progres:**
- [ ] Soal 1 — Memvalidasi Input Opsional Menggunakan `.transpose()` (`🟡 Menengah`)
- [ ] Soal 2 — Merangkai `.and_then()`, `.inspect_err()`, & `.unwrap_or_else()` (`🟡 Menengah`)
- [ ] Soal 3 — Mengganti Casting `as` Berbahaya dengan `u8::try_from` (`🟢 Mudah`)
- [ ] Soal 4 — Perhitungan Saldo Keuangan Eksak Berbasis Integer Sen (`🟢 Mudah`)
- [ ] Soal 5 — Mengurutkan Array `f64` dengan `f64::total_cmp` & Deteksi `is_nan` (`🟢 Mudah–Menengah`)

---

## Soal 1 (`🟡 Menengah`) — Validasi Input Opsional dengan `.transpose()`

Buat fungsi `fn parse_usia_opsional(raw: Option<&str>) -> Result<Option<u8>, String>` yang:
- Jika `raw == None`, mengembalikan `Ok(None)`.
- Jika `raw == Some(teks)`, mem-parse menjadi `u8`; bila gagal atau `== 0`, mengembalikan `Err("Usia tidak valid".into())`.
Gunakan kombinasi `.map(...)` dan `.transpose()` tanpa `match` bersarang!

<details><summary>💡 Petunjuk</summary>

Di dalam `raw.map(|s| { ... })`, kembalikan `Result<u8, String>`, lalu tutup dengan `.transpose()`!

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
fn parse_usia_opsional(raw: Option<&str>) -> Result<Option<u8>, String> {
    raw.map(|s| {
        let u = s
            .trim()
            .parse::<u8>()
            .map_err(|_| String::from("Usia harus angka 0..=255"))?;
        if u == 0 {
            Err(String::from("Usia tidak boleh 0"))
        } else {
            Ok(u)
        }
    })
    .transpose()
}

fn main() {
    assert_eq!(parse_usia_opsional(None), Ok(None));
    assert_eq!(parse_usia_opsional(Some("21")), Ok(Some(21)));
    assert!(parse_usia_opsional(Some("0")).is_err());
    assert!(parse_usia_opsional(Some("abc")).is_err());
    println!("Semua kasus transpose() valid!");
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Pipeline Error dengan `.and_then()` & `.inspect_err()`

Buat fungsi `fn hitung_diskon_persen(teks: &str) -> u32` yang:
1. Mem-parse `teks` ke `i32`.
2. Memakai `.and_then(|n| if (1..=90).contains(&n) { Ok(n as u32) } else { Err("Di luar rentang 1..=90") })` (setelah mengubah error parse dengan `.map_err(|_| "Bukan angka")`).
3. Memakai `.inspect_err(|e| println!("[WARN] Diskon tidak valid: {}", e))` lalu `.unwrap_or(0)`.

<details><summary>💡 Petunjuk</summary>

`.inspect_err(|e| ...)` tidak mengubah nilai `Result` sehingga bisa langsung disambung ke `.unwrap_or(0)`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
fn hitung_diskon_persen(teks: &str) -> u32 {
    teks.trim()
        .parse::<i32>()
        .map_err(|_| "Bukan angka")
        .and_then(|n| {
            if (1..=90).contains(&n) {
                Ok(n as u32)
            } else {
                Err("Di luar rentang 1..=90")
            }
        })
        .inspect_err(|e| println!("[WARN] Input '{}': {}", teks, e))
        .unwrap_or(0)
}

fn main() {
    assert_eq!(hitung_diskon_persen("25"), 25);
    assert_eq!(hitung_diskon_persen("120"), 0);
    assert_eq!(hitung_diskon_persen("xyz"), 0);
}
```
</details>

---

## Soal 3 (`🟢 Mudah`) — Konversi Aman `i32` ➔ `u8` dengan `try_from`

Buat fungsi `fn ke_persentase(nilai: i32) -> Result<u8, &'static str>` yang menolak angka `< 0` atau `> 100` dan mengonversinya memakai `u8::try_from(nilai)` tanpa memakai operator `as`.

<details><summary>💡 Petunjuk</summary>

Cek dulu `u8::try_from(nilai).map_err(|_| "Angka di luar rentang 0..=255")?`, lalu validasi `<= 100`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
fn ke_persentase(nilai: i32) -> Result<u8, &'static str> {
    let byte = u8::try_from(nilai).map_err(|_| "Di luar rentang u8")?;
    if byte > 100 {
        return Err("Persentase maksimal 100");
    }
    Ok(byte)
}

fn main() {
    assert_eq!(ke_persentase(75), Ok(75));
    assert!(ke_persentase(300).is_err());
    assert!(ke_persentase(-5).is_err());
    println!("Konversi aman bebas silent truncation!");
}
```
</details>

---

## Soal 4 (`🟢 Mudah`) — Kalkulator Transaksi Tanpa Error Presisi `f64`

Buat `struct DompetSen(i64);` (100 sen = \$1.00) dengan method `fn tambah(&mut self, sen: i64)` dan `fn format_dolar(&self) -> String` yang menampilkan nilai seperti `"$12.05"` secara presisi menggunakan pembagian integer (`/ 100`) dan modulo (`% 100`).

<details><summary>💡 Petunjuk</summary>

Gunakan `format!("${}.{:02}", self.0 / 100, (self.0 % 100).abs())`!

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
struct DompetSen(i64);

impl DompetSen {
    fn tambah(&mut self, sen: i64) {
        self.0 = self.0.saturating_add(sen);
    }

    fn format_dolar(&self) -> String {
        format!("${}.{:02}", self.0 / 100, (self.0 % 100).abs())
    }
}

fn main() {
    let mut dompet = DompetSen(0);
    dompet.tambah(10); // $0.10
    dompet.tambah(20); // $0.20
    assert_eq!(dompet.0, 30);
    println!("Saldo tepat tanpa drift float: {}", dompet.format_dolar());
}
```
</details>

---

## Soal 5 (`🟢 Mudah–Menengah`) — Filtering `NaN` & Sorting `f64` Aman

Diberikan `let mut data = vec![4.2_f64, f64::NAN, -1.5, 2.0];`.
1. Buang nilai `NaN` menggunakan `.retain(|x| !x.is_nan())`.
2. Urutkan sisanya secara menaik menggunakan `.sort_by(f64::total_cmp)`.

<details><summary>💡 Petunjuk</summary>

`!x.is_nan()` adalah cara resmi dan akurat mengecek apakah sebuah float bukan `NaN` (karena `x != f64::NAN` selalu `true`!).

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

```rust
fn main() {
    let mut data = vec![4.2_f64, f64::NAN, -1.5, 2.0];
    data.retain(|x| !x.is_nan());
    data.sort_by(f64::total_cmp);

    println!("Data terurut bebas NaN: {:?}", data);
    assert_eq!(data, vec![-1.5, 2.0, 4.2]);
}
```
</details>

---

<div align="center">

⬅️ [Kembali ke Materi Bab 44](./materi.md) · [🏠 Daftar Isi](../README.md)

</div>
