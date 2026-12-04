[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 08](./materi.md) · [➡️ Materi Bab 09](../09-pattern-matching-lanjutan-dan-parsing/materi.md)

# 📝 Soal Latihan Bab 08: Kompilasi, Literal, Operator Bitwise, & Format Specifier

**Daftar Progres:**
- [ ] Soal 1 — Tabel Struk Format Specifier (`🟢 Mudah`)
- [ ] Soal 2 — Konversi Warna RGB ke Kode Hex (`🟢 Mudah`)
- [ ] Soal 3 — Raw String & Literal Biner/Hex (`🟡 Menengah`)
- [ ] Soal 4 — Sistem Hak Akses Bitmask Bitwise (`🟡 Menengah`)
- [ ] Soal 5 — Operasi Aman Overflow (`🟡 Menengah–Susah`)

---

## Soal 1 (`🟢 Mudah`) — Tabel Struk Format Specifier

Buat fungsi `cetak_struk(items: &[(&str, u32, f64)])` yang mencetak tabel rapi menggunakan alignment `{:<12}`, `{:>5}`, `{:>12.2}`:
```text
Item           Qty        Total
-------------------------------
Kopi             2     30000.00
Roti             1     15500.50
```

<details>
<summary>💡 Petunjuk (Hint)</summary>

Gunakan `println!("{:<12} {:>5} {:>12.2}", nama, qty, total);` untuk setiap baris item dan `"-".repeat(31)` untuk garis pemisah.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
fn cetak_struk(items: &[(&str, u32, f64)]) {
    println!("{:<12} {:>5} {:>12}", "Item", "Qty", "Total");
    println!("{}", "-".repeat(31));
    for &(nama, qty, harga) in items {
        let total = qty as f64 * harga;
        println!("{:<12} {:>5} {:>12.2}", nama, qty, total);
    }
}

fn main() {
    let belanja = [("Kopi", 2, 15_000.0), ("Roti", 1, 15_500.5)];
    cetak_struk(&belanja);
}
```

</details>

---

## Soal 2 (`🟢 Mudah`) — Konversi Warna RGB ke Hex String

Buat fungsi `rgb_ke_hex(r: u8, g: u8, b: u8) -> String` yang menghasilkan kode hex warna (misal `rgb_ke_hex(255, 10, 123)` -> `"#FF0A7B"`).

<details>
<summary>💡 Petunjuk (Hint)</summary>

Pakai `{r:02X}` agar angka `< 16` tetap dicetak 2 digit hex dengan nol di depan (misal `10` -> `0A`).

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
fn rgb_ke_hex(r: u8, g: u8, b: u8) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

fn main() {
    println!("{}", rgb_ke_hex(255, 10, 123)); // #FF0A7B
    println!("{}", rgb_ke_hex(0, 255, 0));    // #00FF00
}
```

</details>

---

## Soal 3 (`🟡 Menengah`) — Raw String & Literal Angka

1. Simpan string JSON `{"bahasa": "Rust", "path": "C:\belajar-rust\src"}` tanpa memakai escape backslash `\"` (gunakan raw string).
2. Buat variabel biner `0b1010_1010u8`, jumlahkan dengan hex `0x05`, lalu cetak hasilnya dalam format desimal dan hex huruf besar dengan awalan `0x`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Gunakan `r#"..."#` agar tanda `"` dan `\` di dalam JSON tidak perlu di-escape, dan `{hasil:#X}` untuk hex huruf besar dengan awalan `0x`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
fn main() {
    let json = r#"{"bahasa": "Rust", "path": "C:\belajar-rust\src"}"#;
    println!("{json}");

    let warna_biner: u8 = 0b1010_1010; // 170
    let hasil = warna_biner + 0x05;    // 175
    println!("Desimal: {hasil}, Hex: {hasil:#X}"); // 175, 0xAF
}
```

</details>

---

## Soal 4 (`🟡 Menengah`) — Sistem Hak Akses Bitwise (`Bitmask`)

Definisikan `IZIN_BACA = 0b0001`, `IZIN_TULIS = 0b0010`, `IZIN_HAPUS = 0b0100`, `IZIN_ADMIN = 0b1000`, lalu buat 4 fungsi:
1. `tambah_izin(sekarang: u8, izin: u8) -> u8`
2. `cabut_izin(sekarang: u8, izin: u8) -> u8`
3. `toggle_izin(sekarang: u8, izin: u8) -> u8`
4. `punya_izin(sekarang: u8, izin: u8) -> bool`

<details>
<summary>💡 Petunjuk (Hint)</summary>

Gunakan `|` untuk menambah bit, `& !izin` untuk mencabut bit, `^` untuk toggle bit, dan `(sekarang & izin) == izin` untuk mengecek apakah semua bit `izin` aktif.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
const IZIN_BACA: u8  = 0b0001;
const IZIN_TULIS: u8 = 0b0010;
const IZIN_HAPUS: u8 = 0b0100;
const IZIN_ADMIN: u8 = 0b1000;

fn tambah_izin(sekarang: u8, izin: u8) -> u8 { sekarang | izin }
fn cabut_izin(sekarang: u8, izin: u8) -> u8 { sekarang & !izin }
fn toggle_izin(sekarang: u8, izin: u8) -> u8 { sekarang ^ izin }
fn punya_izin(sekarang: u8, izin: u8) -> bool { (sekarang & izin) == izin }

fn main() {
    let mut role = 0;
    role = tambah_izin(role, IZIN_BACA | IZIN_TULIS);
    println!("Izin awal: {:04b}", role);
    println!("Punya BACA & TULIS? {}", punya_izin(role, IZIN_BACA | IZIN_TULIS));

    role = cabut_izin(role, IZIN_TULIS);
    println!("Setelah cabut TULIS: {:04b}", role);

    role = toggle_izin(role, IZIN_ADMIN);
    println!("Setelah toggle ADMIN: {:04b}", role);
}
```

</details>

---

## Soal 5 (`🟡 Menengah–Susah`) — Operasi Aman Overflow (`checked_*` & `saturating_*`)

Buat fungsi:
1. `kurangi_hp(hp_sekarang: u16, damage: u16) -> u16` agar mentok di `0` (tidak panic saat underflow).
2. `tambah_xp(xp_sekarang: u32, tambahan: u32) -> Result<u32, &'static str>` yang mengembalikan `Err("XP melampaui batas u32")` jika terjadi overflow.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Gunakan `.saturating_sub(damage)` untuk HP dan `.checked_add(tambahan).ok_or(...)` untuk XP.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

```rust
fn kurangi_hp(hp_sekarang: u16, damage: u16) -> u16 {
    hp_sekarang.saturating_sub(damage)
}

fn tambah_xp(xp_sekarang: u32, tambahan: u32) -> Result<u32, &'static str> {
    xp_sekarang
        .checked_add(tambahan)
        .ok_or("XP melampaui batas u32")
}

fn main() {
    println!("HP tersisa: {}", kurangi_hp(50, 120));           // 0
    println!("XP baru: {:?}", tambah_xp(u32::MAX - 10, 50));   // Err(...)
}
```

</details>

---

<div align="center">

⬅️ [Materi Bab 08](./materi.md) · ➡️ [Bab 09: Pattern Matching Lanjutan & Parsing](../09-pattern-matching-lanjutan-dan-parsing/materi.md)

</div>
