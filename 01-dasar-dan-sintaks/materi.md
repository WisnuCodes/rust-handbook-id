[🏠 Daftar Isi](../README.md) · [📌 Cheatsheet](../00-cheatsheet-sintaks-dan-fungsi-rust.md) · [📝 Latihan Soal Bab 01](./soal.md)

# 🟢 Bab 01: Dasar dan Sintaks Rust

> [!NOTE]
> **Target Belajar Bab Ini:**
> - Memahami struktur program Rust (`fn main`) dan penggunaan macro `println!`.
> - Mengerti konsep variabel *immutable* (`let`), *mutable* (`let mut`), `const`, dan *shadowing*.
> - Menguasai tipe data skalar, *tuple*, *array*, fungsi `fn`, ekspresi vs pernyataan, kontrol alur (`if`, `loop`, `while`, `for`), serta perbedaan awal `&str` dan `String`.

---

## 1. Program Pertama & Macro `println!`

Setiap aplikasi Rust yang bisa dijalankan selalu dimulai dari fungsi `main()`:

```rust
fn main() {
    println!("Halo, Rust!");

    let nama = "Budi";
    let umur = 25;

    // Cara modern: langsung masukkan nama variabel di dalam kurung kurawal
    println!("Nama saya {nama}, umur {umur} tahun.");

    // Cara klasik (berguna saat mencetak ekspresi seperti a + b):
    println!("Tahun depan umur {} tahun.", umur + 1);
}
```

> [!TIP]
> **Kenapa ada tanda `!` pada `println!`?**
> Tanda seru `!` menandakan bahwa `println!` adalah sebuah **macro**, bukan fungsi biasa. Macro memungkinkan jumlah argumen yang fleksibel dan dicek formatnya saat kompilasi!
> Untuk mencetak struktur data (array, tuple, vector) saat debugging, gunakan `{:?}` atau `{:#?}`:
> ```rust
> let angka = [1, 2, 3];
> println!("{:?}", angka); // Output: [1, 2, 3]
> ```

---

## 2. Variabel: `let`, `mut`, `const`, dan Shadowing

### A. Immutable by Default (`let` vs `let mut`)
Di Rust, **semua variabel `let` secara bawaan tidak dapat diubah** (*immutable*). Pendekatan ini membuat program lebih aman karena nilai variabel tidak akan berubah secara tidak sengaja. Jika kamu memang perlu mengubah nilainya, tambahkan kata kunci `mut`:

```rust
fn main() {
    let skor_awal = 100;
    // skor_awal = 200; // ❌ ERROR compile: cannot assign twice to immutable variable

    let mut nyawa = 3;
    nyawa = 2;          // ✅ OK! Karena dideklarasikan dengan `let mut`
    println!("Sisa nyawa: {nyawa}, skor awal: {skor_awal}");
}
```

### B. Konstanta (`const`)
Konstanta nilainya tetap selamanya dan harus sudah diketahui saat kompilasi. **Tipe data wajib ditulis eksplisit**:
```rust
const PAJAK_PPN: f64 = 0.11;
const BATAS_MAKSIMAL: u32 = 1_000; // Garis bawah `_` membantu membaca angka besar
```

### C. Shadowing (Mendeklarasikan Ulang Nama yang Sama)
Kamu boleh menulis `let` lagi dengan nama variabel yang sama. Berbeda dengan `mut`, *shadowing* **membuat variabel baru** sehingga **tipe datanya pun boleh berubah**:

```rust
fn main() {
    let input = "   ";       // Bertipe &str (teks)
    let input = input.len(); // Sekarang bertipe usize (angka: 3)!
    println!("Jumlah spasi: {input}");
}
```

> [!WARNING]
> **Kesalahan Umum Pemula (`mut` vs `shadowing`):**
> `let mut x = "5"; x = 5;` akan **ERROR**, karena `mut` hanya boleh mengubah **nilai**, bukan **tipe data**. Jika ingin mengubah tipe data dengan nama yang sama, gunakan `let x = 5;` (*shadowing*).

---

## 3. Tipe Data Dasar

Rust bersifat *statically typed* (semua tipe dicek sebelum program dijalankan), namun compiler pintar menebak tipe secara otomatis (*type inference*).

### A. Tipe Skalar (Nilai Tunggal)
| Kelompok | Tipe yang Tersedia | Default | Contoh & Catatan |
| :--- | :--- | :---: | :--- |
| **Integer Bertanda** (bisa negatif) | `i8`, `i16`, `i32`, `i64`, `i128`, `isize` | `i32` | `let suhu: i32 = -15;` |
| **Integer Tak Bertanda** (`>= 0`) | `u8`, `u16`, `u32`, `u64`, `u128`, `usize` | — | `usize` dipakai untuk ukuran & indeks koleksi |
| **Bilangan Desimal** | `f32`, `f64` | `f64` | `let harga: f64 = 19.99;` |
| **Boolean** | `bool` | — | Hanya `true` atau `false` |
| **Karakter Unicode** | `char` | — | Pakai **petik tunggal** `'A'`, `'🦀'` (4 byte) |

### B. Tipe Compound (Gabungan Beberapa Nilai)

1. **Tuple:** Mengelompokkan beberapa nilai yang **tipenya boleh berbeda**. Panjangnya tetap.
   ```rust
   let user: (&str, u8, bool) = ("Ani", 22, true);

   // 1) Membongkar isi tuple (Destructuring):
   let (nama, umur, aktif) = user;

   // 2) Mengakses lewat titik + indeks:
   println!("Nama: {}, Umur: {}, Aktif: {}", user.0, user.1, aktif);
   ```

2. **Array:** Semua elemen **harus bertipe sama**, panjangnya **tetap** (disimpan di Stack).
   ```rust
   let nilai: [i32; 4] = [80, 90, 85, 95];
   let nol_lima_kali = [0; 5]; // [0, 0, 0, 0, 0]
   println!("Elemen pertama: {}, panjang: {}", nilai[0], nilai.len());
   ```
   *(Jika membutuhkan daftar yang panjangnya bisa bertambah/berkurang saat runtime, gunakan `Vec<T>` yang dibahas di [Bab 03](../03-koleksi-closure-dan-iterator/materi.md).)*

---

## 4. Fungsi (`fn`) & Konsep Expression vs Statement

Di Rust, tipe setiap parameter **wajib** ditulis, sedangkan tipe nilai kembalian ditulis setelah panah `->`:

```rust
fn tambah(a: i32, b: i32) -> i32 {
    a + b // Tanpa titik koma `;` -> otomatis menjadi nilai kembalian!
}

fn sapa(nama: &str) {
    println!("Halo, {nama}!"); // Tidak punya `->`, berarti mengembalikan `()` (unit/kosong)
}
```

```mermaid
flowchart LR
    B["Baris Terakhir Blok `{ ... }`"] -->|"Tanpa `;` (Expression)"| R1["Menghasilkan Nilai (Auto-Return)"]
    B -->|"Pakai `;` (Statement)"| R2["Tidak Menghasilkan Nilai (`()`)"]
```

> [!IMPORTANT]
> **Penyebab Error Paling Sering di Fungsi:**
> Jika kamu menulis `a + b;` (memakai titik koma `;`) di baris terakhir fungsi `-> i32`, Rust akan protes *"mismatched types: expected `i32`, found `()`"*. Hapus titik komanya atau gunakan `return a + b;`.

---

## 5. Kontrol Alur (`if/else`, `loop`, `while`, `for`)

### A. `if` adalah Ekspresi!
Kondisi `if` tidak perlu tanda kurung `(...)` dan **harus** bertipe `bool`. Karena `if` menghasilkan nilai, ia bisa langsung disimpan ke dalam variabel:
```rust
let nilai = 85;
let status = if nilai >= 75 { "Lulus" } else { "Mengulang" };
println!("Status: {status}");
```

### B. Tiga Jenis Perulangan
| Jenis Loop | Kapan Dipakai? | Contoh |
| :--- | :--- | :--- |
| **`loop`** | Loop tanpa batas hingga `break` (bisa mengembalikan nilai dari `break`!) | `let x = loop { break 42; };` |
| **`while`** | Berulang selama kondisi bernilai `true` | `while n > 0 { n -= 1; }` |
| **`for`** | Paling aman & sering dipakai untuk range atau koleksi | `for i in 1..=5 { ... }` |

```rust
fn main() {
    // 1. loop dengan nilai kembalian
    let mut hitung = 0;
    let hasil = loop {
        hitung += 1;
        if hitung == 5 {
            break hitung * 10; // Mengembalikan 50 ke `hasil`
        }
    };
    println!("Hasil loop: {hasil}");

    // 2. for dengan range eksklusif (1..5 -> 1,2,3,4) vs inklusif (1..=5 -> 1,2,3,4,5)
    for i in 1..=3 {
        println!("Putaran ke-{i}");
    }

    // 3. for iterasi array beserta indeksnya
    let buah = ["apel", "jeruk", "mangga"];
    for (idx, item) in buah.iter().enumerate() {
        println!("[{idx}] {item}");
    }
}
```

---

## 6. Mengenal `String` vs `&str`

| Tipe | Sifat Memori | Kapan Dipakai? | Contoh |
| :--- | :--- | :--- | :--- |
| **`&str`** (*string slice*) | Teks pinjaman, ukuran tetap, cepat | String literal `"halo"` dan parameter fungsi yang hanya membaca teks | `let s: &str = "Halo";` |
| **`String`** (*owned string*) | Disimpan di Heap, bisa ditambah/diubah | Data input user, field di `struct`, teks yang dibangun dinamis | `let mut s = String::from("Halo"); s.push('!');` |

**Method String yang Paling Sering Dipakai:**
```rust
let teks = "  Belajar Rust itu Asik  ";
println!("Trim: '{}'", teks.trim());
println!("Kapital: {}", teks.to_uppercase());
println!("Ada 'Rust'? {}", teks.contains("Rust"));
println!("Ganti: {}", teks.replace("Asik", "Keren"));
println!("Jumlah karakter asli: {}", teks.chars().count());
```

> [!WARNING]
> **Jangan pernah mengindeks string seperti `teks[0]`!**
> String Rust berformat UTF-8 di mana 1 karakter (misal emoji `'🦀'`) bisa memakan 4 byte. Gunakan `teks.chars().nth(0)` yang aman dan mengembalikan `Option<char>`.

---

<div align="center">

⬅️ [Bab 00: Cheatsheet](../00-cheatsheet-sintaks-dan-fungsi-rust.md) · [📝 Kerjakan Soal Bab 01](./soal.md) · ➡️ [Bab 02: Ownership & Struct](../02-ownership-borrowing-dan-struct/materi.md)

</div>
