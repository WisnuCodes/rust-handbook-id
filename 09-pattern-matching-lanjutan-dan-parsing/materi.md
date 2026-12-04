[🏠 Daftar Isi](../README.md) · [⬅️ Bab 08](../08-kompilasi-komentar-literal-operator-dan-format/materi.md) · [📝 Latihan Soal Bab 09](./soal.md)

# 🟡 Bab 09: Pattern Matching Lanjutan, Labeled Loop, dan Parsing (`FromStr`)

> [!NOTE]
> **Target Belajar Bab Ini:**
> - Menguasai seluruh fitur pencocokan pola di `match` (`|`, `..=`, guard `if`, `@` binding, destructuring struct/slice).
> - Menulis alur bersih dengan `while let`, `let ... else`, dan macro `matches!`.
> - Mengontrol loop bersarang menggunakan **Labeled Loop** (`'outer: loop`).
> - Mengubah teks menjadi struct/enum buatan sendiri lewat trait `std::str::FromStr`.

---

## 1. Teknik Pattern Matching Lanjutan di `match`

### A. Multiple Patterns (`|`) dan Range (`..=`)
```rust
fn kategori_karakter(c: char) {
    match c {
        'a'..='z' | 'A'..='Z' => println!("{c} adalah huruf"),
        '0'..='9' => println!("{c} adalah angka"),
        ' ' | '\t' | '\n' => println!("Whitespace"),
        _ => println!("Simbol lain: {c}"),
    }
}
```

### B. Destructuring Tuple, Struct, dan Slice
```rust
struct Titik { x: i32, y: i32 }

fn cek_posisi(t: Titik) {
    match t {
        Titik { x: 0, y: 0 } => println!("Di pusat (0, 0)"),
        Titik { x, y: 0 } => println!("Di sumbu X pada x={x}"),
        Titik { x: 0, y } => println!("Di sumbu Y pada y={y}"),
        Titik { x, .. } => println!("Titik bebas dengan x={x}"), // Abaikan sisa field dengan `..`
    }
}

// Slice pattern — sangat rapi untuk parsing perintah CLI atau token!
fn cek_perintah(kata: &[&str]) {
    match kata {
        [] => println!("Perintah kosong"),
        ["keluar"] | ["exit"] => println!("Keluar program"),
        ["sapa", nama] => println!("Halo, {nama}!"),
        ["jumlah", sisa @ ..] => println!("Menjumlahkan {} item: {:?}", sisa.len(), sisa),
        _ => println!("Perintah tidak dikenal"),
    }
}
```

### C. Match Guards (`if`) dan `@` Binding
- **Match Guard (`if`):** Menambahkan syarat boolean ekstra setelah pola.
- **`@` Binding:** Menangkap nilai sekaligus mencocokkannya dengan pola atau range.

```rust
fn evaluasi_kode_http(kode: u16) {
    match kode {
        c @ 200..=299 => println!("Sukses ({c})"),
        c @ 400..=499 if c == 404 => println!("Not Found (404)!"),
        c @ 400..=499 => println!("Client Error ({c})"),
        500..=599 => println!("Server Error"),
        _ => println!("Kode lain: {kode}"),
    }
}
```

---

## 2. `while let`, `let ... else`, dan Macro `matches!`

```rust
// 1. while let — terus mengulang selama pola cocok (ideal untuk pop() atau next())
let mut tumpukan = vec![1, 2, 3];
while let Some(atas) = tumpukan.pop() {
    println!("Ambil: {atas}");
}

// 2. let ... else — mencegah nested if/match yang terlalu dalam!
fn proses_angka(input: Option<&str>) -> i32 {
    let Some(teks) = input else {
        return 0;
    };
    let Ok(angka) = teks.parse::<i32>() else {
        return -1;
    };
    angka * 2
}

// 3. Macro matches! — cek apakah suatu nilai cocok dengan pola -> mengembalikan bool
let status = Some(200);
let apakah_ok = matches!(status, Some(200..=299)); // true
```

---

## 3. Labeled Loop (`'outer: loop`)

Saat memiliki loop bersarang, `break` biasa hanya keluar dari loop terdalam. Beri label `'nama_label:` agar `break` atau `continue` bisa melompat langsung ke loop terluar (bahkan mengembalikan nilai dari `break 'outer nilai;`!).

```rust
fn cari_koordinat(matriks: &[[i32; 3]; 3], target: i32) -> Option<(usize, usize)> {
    'baris_loop: for (i, baris) in matriks.iter().enumerate() {
        for (j, &nilai) in baris.iter().enumerate() {
            if nilai == target {
                return Some((i, j));
            }
            if nilai < 0 {
                continue 'baris_loop; // Langsung lompat ke baris berikutnya
            }
        }
    }
    None
}
```

---

## 4. Parsing di Rust (`.parse()` & Trait `FromStr`)

### A. Parsing Dasar ke Tipe Standar
```rust
let a: i32 = "123".parse().unwrap();
let b = "3.14".parse::<f64>(); // Menggunakan turbofish ::<T> -> Ok(3.14)
let c: bool = "true".parse().unwrap();
```

### B. Membuat Parser Sendiri untuk `struct` / `enum` (`std::str::FromStr`)
Dengan mengimplementasikan `FromStr`, tipe buatanmu otomatis mendukung `.parse::<TipeKamu>()`:

```rust
use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Koordinat {
    x: i32,
    y: i32,
}

impl FromStr for Koordinat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (x_str, y_str) = s
            .trim()
            .split_once(',')
            .ok_or_else(|| String::from("Format harus 'x,y'"))?;

        let x = x_str.trim().parse::<i32>().map_err(|_| String::from("x bukan angka"))?;
        let y = y_str.trim().parse::<i32>().map_err(|_| String::from("y bukan angka"))?;

        Ok(Koordinat { x, y })
    }
}

fn main() {
    let k: Koordinat = " 10 , -25 ".parse().unwrap();
    println!("{:?}", k); // Koordinat { x: 10, y: -25 }
}
```

---

<div align="center">

⬅️ [Bab 08: Kompilasi & Format Specifier](../08-kompilasi-komentar-literal-operator-dan-format/materi.md) · [📝 Kerjakan Soal Bab 09](./soal.md) · ➡️ [Bab 10: File I/O, CLI & Unit Testing](../10-file-io-cli-dan-testing/materi.md)

</div>
