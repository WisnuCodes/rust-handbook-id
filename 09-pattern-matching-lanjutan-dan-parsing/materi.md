[🏠 Daftar Isi](../README.md) · [⬅️ Bab 08](../08-kompilasi-komentar-literal-operator-dan-format/materi.md) · [📝 Latihan Soal Bab 09](./soal.md)

# 🟡 Bab 09: Pattern Matching Lanjutan, Labeled Loop, dan Parsing (`FromStr`)

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini adalah **lanjutan dari [Bab 08](../08-kompilasi-komentar-literal-operator-dan-format/materi.md)** yang memperdalam `match` dari [Bab 02](../02-ownership-borrowing-dan-struct/materi.md) dan parsing teks dari [Bab 07](../07-string-slice-dan-manipulasi-teks/materi.md). Kamu akan menguasai pola `match` lanjutan (`..=`, guard, `@`, `let ... else`) dan trait `FromStr`, yang akan langsung dipakai saat membaca file/CLI di [Bab 10](../10-file-io-cli-dan-testing/materi.md).
>
> **Target Belajar Bab Ini:**
> - Menguasai seluruh fitur pencocokan pola di `match` (`|`, `..=`, guard `if`, `@` binding, destructuring struct/slice).
> - Menulis alur bersih dengan `while let`, `let ... else`, dan macro `matches!`.
> - Mengontrol loop bersarang menggunakan **Labeled Loop** (`'outer: loop`).
> - Mengubah teks menjadi struct/enum buatan sendiri lewat trait `std::str::FromStr`.

---

## 1. Teknik Pattern Matching Lanjutan di `match`

`match` di Rust bukan sekadar `switch-case` biasa seperti di C atau JavaScript — `match` bisa membongkar isi data (*destructuring*), mencocokkan rentang nilai, memeriksa pola slice/array, dan menambahkan kondisi ekstra sekaligus memastikan semua kemungkinan sudah ditangani.

### A. Multiple Patterns (`|`) dan Range (`..=`)
- Tanda **`|`** artinya **"ATAU"** (mencocokkan beberapa pola dalam 1 cabang).
- Tanda **`..=`** mencocokkan rentang **inklusif** (ujungnya ikut), berlaku untuk angka (`1..=10`) maupun karakter (`'a'..='z'`).
```rust
fn kategori_karakter(c: char) {
    match c {
        'a'..='z' | 'A'..='Z' => println!("{c} adalah huruf"),
        '0'..='9' => println!("{c} adalah angka"),
        ' ' | '\t' | '\n' => println!("Whitespace"),
        _ => println!("Simbol lain: {c}"),
    }
}

fn main() {
    kategori_karakter('R');
    kategori_karakter('7');
    kategori_karakter('!');
}
```

### B. Destructuring Tuple, Struct, dan Slice
Dengan *destructuring*, kita bisa langsung mengambil nilai field tertentu di dalam pola `match`, bahkan mencocokkan panjang dan isi awal/akhir sebuah slice (`&[T]`):
- **`..`** pada struct berarti *"abaikan sisa field lainnya"*.
- **`[pertama, sisa @ ..]`** pada slice berarti *"ambil elemen pertama, dan ikat seluruh sisa elemennya ke variabel `sisa`"*!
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

fn main() {
    cek_posisi(Titik { x: 0, y: 0 });
    cek_posisi(Titik { x: 5, y: 12 });
    cek_perintah(&["sapa", "Wisnu"]);
    cek_perintah(&["jumlah", "1", "2", "3"]);
}
```

### C. Match Guards (`if`) dan `@` Binding
- **Match Guard (`if`):** Menambahkan syarat boolean ekstra setelah pola cocok (misal mencocokkan angka genap saja).
- **`@` Binding:** Saat kamu mencocokkan rentang seperti `200..=299`, nilai angkanya sendiri belum tersimpan ke variabel. Dengan `c @ 200..=299`, nilai tersebut sekaligus **diikat ke variabel `c`** supaya bisa dicetak atau dicek lagi!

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

fn main() {
    evaluasi_kode_http(201);
    evaluasi_kode_http(404);
    evaluasi_kode_http(503);
}
```

---

## 2. `while let`, `let ... else`, dan Macro `matches!`

Selain `match` dan `if let`, ada tiga alat pattern matching lain yang membuat kode jauh lebih ringkas dan tidak menjorok terlalu dalam (*nested*):
1. **`while let`**: terus mengulang selama pola cocok (berhenti otomatis saat `None`/`Err`). Sangat pas untuk `.pop()` atau iterator `.next()`.
2. **`let ... else`**: membongkar pola (`Some(x)` / `Ok(x)`), dan **langsung keluar** (`return` / `break` / `continue` / `panic!`) di blok `else` jika tidak cocok. Kelebihannya: variabel `x` tetap hidup di level fungsi utama sehingga kode bebas *indentation* dalam!
3. **`matches!(nilai, pola)`**: mengembalikan `true` atau `false` tanpa perlu menulis blok `match` lengkap.

```rust
fn proses_angka(input: Option<&str>) -> i32 {
    let Some(teks) = input else {
        return 0;
    };
    let Ok(angka) = teks.parse::<i32>() else {
        return -1;
    };
    angka * 2
}

fn main() {
    // 1. while let — terus mengulang selama pola cocok
    let mut tumpukan = vec![1, 2, 3];
    while let Some(atas) = tumpukan.pop() {
        println!("Ambil: {atas}");
    }

    // 2. let ... else
    println!("Hasil: {}", proses_angka(Some("21"))); // 42

    // 3. Macro matches! — cek pola -> bool
    let status = Some(200);
    let apakah_ok = matches!(status, Some(200..=299)); // true
    println!("OK? {apakah_ok}");
}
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

fn main() {
    let matriks = [[1, 2, 3], [-1, 9, 5], [4, 7, 8]];
    println!("Ketemu 7 di: {:?}", cari_koordinat(&matriks, 7)); // Some((2, 1))
}
```

---

## 4. Parsing di Rust (`.parse()` & Trait `FromStr`)

### A. Parsing Dasar ke Tipe Standar
Di Rust, `.parse()` adalah method serbaguna untuk mengubah `&str` menjadi berbagai tipe (`i32`, `f64`, `bool`, IP address, dll.). Karena satu method `.parse()` bisa menghasilkan banyak tipe berbeda, kamu harus memberi tahu target tipenya lewat:
- **Anotasi tipe variabel:** `let a: i32 = "123".parse().unwrap();`
- **Turbofish `::<T>`:** `"3.14".parse::<f64>()` (berguna saat langsung di rantai method tanpa variabel perantara).
```rust
fn main() {
    let a: i32 = "123".parse().unwrap();
    let b = "3.14".parse::<f64>(); // Menggunakan turbofish ::<T> -> Ok(3.14)
    let c: bool = "true".parse().unwrap();
    println!("{a} | {:?} | {c}", b);
}
```

### B. Membuat Parser Sendiri untuk `struct` / `enum` (`std::str::FromStr`)
Kerennya sistem trait Rust: dengan mengimplementasikan trait **`FromStr`** pada `struct` atau `enum` buatanmu, tipe tersebut otomatis mendapat method **`.parse::<TipeKamu>()`** sama seperti tipe bawaan `i32` atau `f64`!

Perhatikan alur `from_str` di bawah:
1. `type Err = String;` menentukan tipe error jika format teks tidak valid.
2. `.split_once(',')` memastikan ada pemisah koma; `.ok_or_else(...)` mengubah `Option` menjadi `Result` agar bisa memakai `?`.
3. Masing-masing bagian di-`.trim()` lalu di-`.parse::<i32>()`, dan error parsing bawaannya dikonversi ke `String` memakai `.map_err(...)`.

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
