[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 09](./materi.md) · [➡️ Materi Bab 10](../10-file-io-cli-dan-testing/materi.md)

# 📝 Soal Latihan Bab 09: Pattern Matching Lanjutan & Parsing

**Daftar Progres:**
- [ ] Soal 1 — Klasifikasi Tiket dengan Range & `@` Binding (`🟢 Mudah`)
- [ ] Soal 2 — Router Perintah CLI dengan Slice Pattern (`🟡 Menengah`)
- [ ] Soal 3 — Implementasi `FromStr` untuk `Durasi` (`🟡 Menengah–Susah`)
- [ ] Soal 4 — Labeled Loop dengan Nilai Kembalian `break` (`🔴 Susah`)

---

## Soal 1 (`🟢 Mudah`) — Klasifikasi Usia dengan Range Pattern & `@` Binding

Buat fungsi `kategori_tiket(umur: u8) -> String`:
- `0..=5` -> `"Gratis (Balita)"`
- `u @ 6..=17` -> `format!("Tiket Pelajar (umur {u})")`
- `u @ 18..=59` -> `format!("Tiket Dewasa (umur {u})")`
- `60..` -> `"Tiket Lansia (Diskon 50%)"`

<details>
<summary>💡 Petunjuk (Hint)</summary>

Gunakan pola `nama_var @ awal..=akhir` agar kamu bisa menangkap angka umurnya sekaligus mencocokkan rentangnya.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
fn kategori_tiket(umur: u8) -> String {
    match umur {
        0..=5 => String::from("Gratis (Balita)"),
        u @ 6..=17 => format!("Tiket Pelajar (umur {u})"),
        u @ 18..=59 => format!("Tiket Dewasa (umur {u})"),
        60.. => String::from("Tiket Lansia (Diskon 50%)"),
    }
}

fn main() {
    for u in [3, 12, 25, 65] {
        println!("{}", kategori_tiket(u));
    }
}
```

</details>

---

## Soal 2 (`🟡 Menengah`) — Router Perintah CLI dengan Slice Pattern

Buat fungsi `jalankan_cmd(input: &str) -> String` yang memecah `input` berdasarkan spasi dan mencocokkannya memakai **slice pattern** `&[&str]`:
- `["help"]` | `["?"]` -> daftar bantuan
- `["echo", kata @ ..]` jika `kata` tidak kosong -> gabungkan `kata` dengan spasi
- `["add", a, b]` -> jumlahkan kedua angka (atau pesan error jika bukan angka)
- Selain itu -> `"Perintah tidak dikenali"`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Kumpulkan `input.split_whitespace().collect::<Vec<_>>()`, lalu match pada `bagian.as_slice()`. Gunakan match guard `if !kata.is_empty()` pada cabang `echo`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
fn jalankan_cmd(input: &str) -> String {
    let bagian: Vec<&str> = input.split_whitespace().collect();
    match bagian.as_slice() {
        ["help"] | ["?"] => String::from("Daftar perintah: help, echo <teks...>, add <a> <b>"),
        ["echo", kata @ ..] if !kata.is_empty() => kata.join(" "),
        ["add", a, b] => match (a.parse::<i32>(), b.parse::<i32>()) {
            (Ok(x), Ok(y)) => format!("Hasil: {}", x + y),
            _ => String::from("Error: argumen add harus berupa angka"),
        },
        _ => String::from("Perintah tidak dikenali"),
    }
}

fn main() {
    println!("{}", jalankan_cmd("help"));
    println!("{}", jalankan_cmd("echo Halo dunia Rust"));
    println!("{}", jalankan_cmd("add 15 27"));
    println!("{}", jalankan_cmd("add 15 abc"));
}
```

</details>

---

## Soal 3 (`🟡 Menengah–Susah`) — Implementasi `FromStr` untuk `Durasi`

Buat `enum Satuan { Detik, Menit, Jam }` dan `struct Durasi { nilai: u64, satuan: Satuan }`.
Implementasikan `std::str::FromStr` agar bisa mem-parse `"30s"`, `"15m"`, `"2h"`, dan mengembalikan `Err` jika formatnya salah. Tambahkan method `ke_detik(&self) -> u64`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Setelah `.trim()`, pastikan `s.len() >= 2`, lalu belah di karakter terakhir memakai `s.split_at(s.len() - 1)`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
use std::str::FromStr;

#[derive(Debug, PartialEq)]
enum Satuan { Detik, Menit, Jam }

#[derive(Debug, PartialEq)]
struct Durasi {
    nilai: u64,
    satuan: Satuan,
}

impl Durasi {
    fn ke_detik(&self) -> u64 {
        match self.satuan {
            Satuan::Detik => self.nilai,
            Satuan::Menit => self.nilai * 60,
            Satuan::Jam => self.nilai * 3_600,
        }
    }
}

impl FromStr for Durasi {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if s.len() < 2 {
            return Err(String::from("Input terlalu pendek"));
        }

        let (angka_str, unit_str) = s.split_at(s.len() - 1);
        let nilai: u64 = angka_str
            .parse()
            .map_err(|_| format!("Angka tidak valid: '{angka_str}'"))?;

        let satuan = match unit_str {
            "s" => Satuan::Detik,
            "m" => Satuan::Menit,
            "h" => Satuan::Jam,
            _ => return Err(format!("Satuan tidak dikenal: '{unit_str}'")),
        };

        Ok(Durasi { nilai, satuan })
    }
}

fn main() {
    for teks in ["30s", "15m", "2h", "10x"] {
        match teks.parse::<Durasi>() {
            Ok(d) => println!("{teks} = {} detik ({:?})", d.ke_detik(), d),
            Err(e) => println!("{teks} -> Error: {e}"),
        }
    }
}
```

</details>

---

## Soal 4 (`🔴 Susah`) — Labeled Loop dengan Nilai Kembalian `break`

Diberikan matriks `3x3`: `[[2, 4, 6], [8, 15, 10], [12, 14, 16]]`.
Gunakan `'cari: loop` untuk mencari **angka ganjil pertama** beserta koordinatnya `Some((baris, kolom, nilai))` menggunakan `break 'cari ...`, atau `None` jika tidak ada.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Di dalam loop dalam (`while c < grid[r].len()`), saat menemukan `grid[r][c] % 2 != 0`, panggil `break 'cari Some((r, c, grid[r][c]));`. Jika loop luar selesai tanpa ketemu, panggil `break None;`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
fn cari_ganjil_pertama(grid: &[[i32; 3]; 3]) -> Option<(usize, usize, i32)> {
    let mut r = 0;
    'cari: loop {
        if r >= grid.len() {
            break None;
        }
        let mut c = 0;
        while c < grid[r].len() {
            if grid[r][c] % 2 != 0 {
                break 'cari Some((r, c, grid[r][c]));
            }
            c += 1;
        }
        r += 1;
    }
}

fn main() {
    let grid = [[2, 4, 6], [8, 15, 10], [12, 14, 16]];
    println!("Ganjil pertama: {:?}", cari_ganjil_pertama(&grid)); // Some((1, 1, 15))
}
```

</details>

---

<div align="center">

⬅️ [Materi Bab 09](./materi.md) · ➡️ [Bab 10: File I/O, CLI & Unit Testing](../10-file-io-cli-dan-testing/materi.md)

</div>
