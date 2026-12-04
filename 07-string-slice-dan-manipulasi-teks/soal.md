[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 07](./materi.md) · [➡️ Materi Bab 08](../08-kompilasi-komentar-literal-operator-dan-format/materi.md)

# 📝 Soal Latihan Bab 07: Manipulasi String & Parsing Teks

**Daftar Progres:**
- [ ] Soal 1 — Format Nomor ID dengan Zero-Padding (`🟢 Mudah`)
- [ ] Soal 2 — Cek Palindrom Unicode-Safe (`🟢 Mudah`)
- [ ] Soal 3 — Parser File `.env` dengan `split_once` (`🟡 Menengah`)
- [ ] Soal 4 — Masking Data Email Sensitif (`🟡 Menengah`)
- [ ] Soal 5 — Kompresi & Dekompresi Run-Length Encoding (`🔴 Susah`)

---

## Soal 1 (`🟢 Mudah`) — Format Nomor ID dengan Zero-Padding

Buat fungsi `format_id(prefix: &str, nomor: u32) -> String` yang menghasilkan `"USR-0007"` untuk `("USR", 7)` dan `"INV-0125"` untuk `("INV", 125)`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Gunakan format specifier `{nomor:04}` di dalam `format!`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
fn format_id(prefix: &str, nomor: u32) -> String {
    format!("{prefix}-{nomor:04}")
}

fn main() {
    println!("{}", format_id("USR", 7));   // USR-0007
    println!("{}", format_id("INV", 125)); // INV-0125
}
```

</details>

---

## Soal 2 (`🟢 Mudah`) — Cek Palindrom (Abaikan Spasi & Case)

Buat fungsi `apakah_palindrom(teks: &str) -> bool`:
- `"Kasur ini rusak"` -> `true`
- `"Katak"` -> `true`
- `"Belajar Rust"` -> `false`

<details>
<summary>💡 Petunjuk (Hint)</summary>

Ubah `teks.chars()` menjadi `Vec<char>` yang hanya berisi `.is_alphanumeric()` dan `.to_lowercase()`, lalu bandingkan `bersih.iter().eq(bersih.iter().rev())`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
fn apakah_palindrom(teks: &str) -> bool {
    let bersih: Vec<char> = teks
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect();

    bersih.iter().eq(bersih.iter().rev())
}

fn main() {
    println!("{}", apakah_palindrom("Kasur ini rusak")); // true
    println!("{}", apakah_palindrom("Katak"));           // true
    println!("{}", apakah_palindrom("Belajar Rust"));    // false
}
```

</details>

---

## Soal 3 (`🟡 Menengah`) — Parser File `.env` dengan `split_once`

Buat fungsi `parse_env(isi: &str) -> HashMap<String, String>` yang mengabaikan baris kosong & komentar `#`, serta memisahkan `KEY` dan `VALUE` tepat pada `=` pertama (aman bila value mengandung tanda `=`).

<details>
<summary>💡 Petunjuk (Hint)</summary>

Loop per baris dengan `isi.lines()`, panggil `baris.trim()`, lewati jika `is_empty() || starts_with('#')`, lalu pecah dengan `baris.split_once('=')`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
use std::collections::HashMap;

fn parse_env(isi: &str) -> HashMap<String, String> {
    let mut hasil = HashMap::new();

    for baris in isi.lines() {
        let baris = baris.trim();
        if baris.is_empty() || baris.starts_with('#') {
            continue;
        }
        if let Some((key, val)) = baris.split_once('=') {
            hasil.insert(key.trim().to_string(), val.trim().to_string());
        }
    }

    hasil
}

fn main() {
    let contoh = "# Konfigurasi\nPORT=8080\nDB_URL=postgres://admin:rahasia=123@localhost/toko\n\nDEBUG=true";
    println!("{:#?}", parse_env(contoh));
}
```

</details>

---

## Soal 4 (`🟡 Menengah`) — Masking Data Sensitif (Email)

Buat fungsi `sensor_email(email: &str) -> String`:
- Pertahankan huruf pertama dan terakhir sebelum `@` (jika panjang username `<= 2`, sensor semua dengan `*`), ganti tengahnya dengan `*`, lalu pertahankan `@domain`.
- Contoh: `"budi.santoso@gmail.com"` -> `"b**********o@gmail.com"`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Pisahkan username dan domain memakai `let Some((user, domain)) = email.split_once('@') else { return email.to_string(); };`, lalu konversi `user.chars().collect::<Vec<char>>()` agar aman untuk karakter UTF-8.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
fn sensor_email(email: &str) -> String {
    let Some((user, domain)) = email.split_once('@') else {
        return email.to_string();
    };

    let chars: Vec<char> = user.chars().collect();
    let len = chars.len();

    let user_tersensor = if len <= 2 {
        "*".repeat(len)
    } else {
        format!("{}{}{}", chars[0], "*".repeat(len - 2), chars[len - 1])
    };

    format!("{user_tersensor}@{domain}")
}

fn main() {
    println!("{}", sensor_email("budi.santoso@gmail.com")); // b**********o@gmail.com
    println!("{}", sensor_email("ab@mail.com"));            // **@mail.com
}
```

</details>

---

## Soal 5 (`🔴 Susah`) — Run-Length Encoding (Kompresi String)

Buat dua fungsi:
1. `kompres(teks: &str) -> String` (`"AAABBBCCDAA"` -> `"3A3B2C1D2A"`)
2. `dekompres(kode: &str) -> Result<String, String>` (mendukung angka multi-digit seperti `"12A2B"`, mengembalikan `Err` jika format salah).

<details>
<summary>💡 Petunjuk (Hint)</summary>

Untuk `dekompres`, kumpulkan digit angka ke dalam `angka_buf: String`. Begitu bertemu karakter non-digit, parse `angka_buf` ke `usize`, ulangi karakter tersebut, lalu panggil `angka_buf.clear()`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

```rust
fn kompres(teks: &str) -> String {
    let mut chars = teks.chars();
    let Some(mut saat_ini) = chars.next() else {
        return String::new();
    };

    let mut hitung = 1usize;
    let mut hasil = String::new();

    for c in chars {
        if c == saat_ini {
            hitung += 1;
        } else {
            hasil.push_str(&format!("{hitung}{saat_ini}"));
            saat_ini = c;
            hitung = 1;
        }
    }
    hasil.push_str(&format!("{hitung}{saat_ini}"));
    hasil
}

fn dekompres(kode: &str) -> Result<String, String> {
    let mut hasil = String::new();
    let mut angka_buf = String::new();

    for c in kode.chars() {
        if c.is_ascii_digit() {
            angka_buf.push(c);
        } else {
            if angka_buf.is_empty() {
                return Err(format!("Karakter '{c}' tidak diawali jumlah angka"));
            }
            let jumlah: usize = angka_buf.parse().map_err(|_| "Angka terlalu besar")?;
            for _ in 0..jumlah {
                hasil.push(c);
            }
            angka_buf.clear();
        }
    }

    if !angka_buf.is_empty() {
        return Err(String::from("Kode berakhir dengan angka tanpa karakter"));
    }

    Ok(hasil)
}

fn main() {
    let k = kompres("AAABBBCCDAA");
    println!("Kompres: {k}");
    println!("Dekompres: {:?}", dekompres(&k));
    println!("Multi-digit: {:?}", dekompres("12A2B"));
    println!("Invalid: {:?}", dekompres("3A5"));
}
```

</details>

---

<div align="center">

⬅️ [Materi Bab 07](./materi.md) · ➡️ [Bab 08: Kompilasi, Literal & Operator](../08-kompilasi-komentar-literal-operator-dan-format/materi.md)

</div>
