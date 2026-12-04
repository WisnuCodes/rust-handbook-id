[🏠 Daftar Isi](../README.md) · [📌 Cheatsheet](../00-cheatsheet-sintaks-dan-fungsi-rust.md) · [📝 Latihan Soal Bab 01](./soal.md)

# 🟢 Bab 01: Dasar dan Sintaks Rust

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Bab ini adalah **langkah pertama kurikulum belajar Rust** (setelah melihat ringkasan sintaks di [Bab 00 Cheatsheet](../00-cheatsheet-sintaks-dan-fungsi-rust.md)). Di sini kita membangun fondasi penulisan kode Rust—variabel, tipe data, fungsi, dan kontrol alur—yang menjadi bekal wajib sebelum memahami sistem memori **Ownership & Borrowing** di [Bab 02](../02-ownership-borrowing-dan-struct/materi.md).
>
> **Target Belajar Bab Ini:**
> - Memahami struktur program Rust (`fn main`) dan penggunaan macro `println!`.
> - Mengerti konsep variabel *immutable* (`let`), *mutable* (`let mut`), `const`, dan *shadowing*.
> - Menguasai tipe data skalar, *tuple*, *array*, fungsi `fn`, ekspresi vs pernyataan, kontrol alur (`if`, `loop`, `while`, `for`), serta perbedaan awal `&str` dan `String`.

---

## 1. Program Pertama & Macro `println!`

Setiap aplikasi Rust yang bisa dijalankan (*executable*) selalu dimulai dari fungsi **`fn main()`**. Jika tidak ada `fn main()`, compiler (`rustc` atau `cargo run`) akan menolak dengan error `main function not found`.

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
> fn main() {
>     let angka = [1, 2, 3];
>     println!("{:?}", angka); // Output: [1, 2, 3]
> }
> ```

---

## 2. Variabel: `let`, `mut`, `const`, dan Shadowing

### A. Immutable by Default (`let` vs `let mut`)
Di bahasa lain (seperti Python, JavaScript, atau C++), variabel biasanya bebas diubah kapan saja. Di Rust, **semua variabel `let` secara bawaan terkunci (*immutable* — tidak bisa diubah)**.

Kenapa dibuat seperti ini? Supaya saat membaca program besar, kamu langsung tahu mana data yang aman (tidak berubah di tengah jalan) dan mana data yang memang sengaja diubah. Jika perlu mengubah nilainya, tambahkan kata kunci **`mut`** (*mutable*):

```rust
fn main() {
    let skor_awal = 100;
    // skor_awal = 200; // ❌ ERROR compile: cannot assign twice to immutable variable

    let mut nyawa = 3;
    println!("Nyawa awal: {nyawa}");
    nyawa = 2;          // ✅ OK! Karena dideklarasikan dengan `let mut`
    println!("Sisa nyawa: {nyawa}, skor awal: {skor_awal}");
}
```

### B. Konstanta (`const`)
Berbeda dengan `let` biasa, `const` adalah nilai tetap mutlak yang **sudah harus bisa dihitung saat kompilasi** (tidak boleh berasal dari input user atau hasil fungsi runtime). Nama konstanta ditulis dengan `HURUF_KAPITAL_SEMUA`, **tipe data wajib ditulis eksplisit**, dan tidak boleh memakai `mut`:
```rust
const PAJAK_PPN: f64 = 0.11;
const BATAS_MAKSIMAL: u32 = 1_000; // Garis bawah `_` membantu membaca angka besar

fn main() {
    println!("PPN: {PAJAK_PPN}, Batas: {BATAS_MAKSIMAL}");
}
```

### C. Shadowing (Mendeklarasikan Ulang Nama yang Sama)
Kamu boleh menulis `let` lagi dengan nama variabel yang sama. Berbeda dengan `mut`, *shadowing* **benar-benar membuat variabel baru** (variabel lama tertutupi) sehingga **tipe datanya pun boleh berubah** dan hasil akhirnya tetap *immutable*:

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

## 3. Semua Tipe Data di Rust (Penjelasan Lengkap & Detail)

Rust bersifat *statically typed* (seluruh tipe data harus diketahui saat kompilasi). Meskipun compiler pintar menebak tipe secara otomatis (*type inference*), memahami seluruh tipe data di Rust sangat penting agar kamu bisa memilih tipe yang tepat dan hemat memori.

```mermaid
flowchart TD
    ROOT["Tipe Data di Rust"] --> SKALAR["1. Skalar (Nilai Tunggal)\nInteger, Float, bool, char, Unit ()"]
    ROOT --> COMP["2. Compound (Gabungan)\nTuple, Array, Slice"]
    ROOT --> TEKS["3. Teks\n&str, String"]
    ROOT --> KUSTOM["4. Tipe Kustom & Koleksi\nstruct, enum, Vec, HashMap, Option, Result"]
    ROOT --> LANJUT["5. Pointer & Khusus\n&T, &mut T, fn(), *const T, Never !"]
```

---

### A. Tipe Skalar (Nilai Tunggal)

#### 1) Integer (Bilangan Bulat)
Rust membedakan bilangan bulat menjadi **Signed (`i`)** (bisa negatif & positif) dan **Unsigned (`u`)** (hanya nol & positif `>= 0`). Angka di belakang huruf menunjukkan ukuran bit di memori:

| Tipe | Ukuran | Rentang Nilai | Kapan Dipakai? |
| :--- | :---: | :--- | :--- |
| **`i8`** | 8-bit (1 byte) | `-128` s/d `127` | Angka kecil yang bisa negatif (suhu, selisih kecil) |
| **`u8`** | 8-bit (1 byte) | `0` s/d `255` | Byte mentah, warna RGB, karakter ASCII (`b'A'`) |
| **`i16`** | 16-bit (2 byte) | `-32_768` s/d `32_767` | Data audio, angka sedang bertanda |
| **`u16`** | 16-bit (2 byte) | `0` s/d `65_535` | Nomor port jaringan (`8080`), tahun |
| **`i32`** | 32-bit (4 byte) | `-2_147_483_648` s/d `2_147_483_647` | **Default** integer di Rust |
| **`u32`** | 32-bit (4 byte) | `0` s/d `4_294_967_295` | ID, jumlah stok, skor positif |
| **`i64`** | 64-bit (8 byte) | $\pm 9.22 \times 10^{18}$ | Timestamp, nominal uang besar |
| **`u64`** | 64-bit (8 byte) | `0` s/d $1.84 \times 10^{19}$ | Ukuran file, ID database besar |
| **`i128`** / **`u128`** | 128-bit (16 byte) | Sangat besar ($\sim 10^{38}$) | Kriptografi, perhitungan presisi tinggi, UUID |
| **`isize`** / **`usize`** | 32-bit / 64-bit (ikut arsitektur CPU) | Bergantung OS (32-bit atau 64-bit) | **`usize`** wajib untuk indeks array/Vec & panjang `.len()` |

```rust
fn main() {
    let suhu: i8 = -12;
    let umur: u8 = 25;
    let populasi: u64 = 8_000_000_000;
    let indeks: usize = 0;

    // Mengecek batas minimum dan maksimum tiap tipe integer:
    println!("Rentang u8: {} s/d {}", u8::MIN, u8::MAX);     // 0 s/d 255
    println!("Rentang i32: {} s/d {}", i32::MIN, i32::MAX);
    println!("{suhu} {umur} {populasi} {indeks}");
}
```

> [!WARNING]
> **Hati-hati Integer Overflow!**
> Di mode Debug (`cargo run`), menyimpan `256` ke `u8` atau melakukan `255u8 + 1` akan menyebabkan **panic** saat runtime. Di mode Release (`cargo build --release`), nilainya akan memutar balik (*wrapping*) ke `0`. Untuk aman di semua mode, gunakan `.checked_add()`, `.saturating_add()`, atau tipe bit yang lebih besar.

#### 2) Floating-Point (Bilangan Desimal)
Menggunakan standar IEEE-754:
| Tipe | Ukuran | Presisi | Default? |
| :--- | :---: | :--- | :---: |
| **`f32`** | 32-bit (4 byte) | Single-precision (~6–7 digit desimal signifikan) | Tidak |
| **`f64`** | 64-bit (8 byte) | Double-precision (~15–17 digit desimal signifikan) | **Ya (Default)** |

```rust
fn main() {
    let pi = 3.1415926535;      // Otomatis f64
    let berat: f32 = 65.5;      // Eksplisit f32
    let tak_hingga = f64::INFINITY;
    let bukan_angka = f64::NAN;
    println!("pi = {pi}, berat = {berat}, inf = {tak_hingga}, nan = {bukan_angka}");
}
```

#### 3) Boolean (`bool`)
Berukuran 1 byte, hanya punya dua nilai: `true` atau `false`.
```rust
fn main() {
    let sudah_login = true;
    let adalah_admin: bool = false;
    println!("Login: {sudah_login}, Admin: {adalah_admin}");
    // Catatan: Di Rust angka 1 atau 0 TIDAK otomatis dianggap bool (`if 1` akan ERROR!)
}
```

#### 4) Character (`char`)
Berukuran **4 byte** dan merepresentasikan **Unicode Scalar Value**, ditulis dengan **petik tunggal `' '`**:
```rust
fn main() {
    let huruf: char = 'A';
    let aksen: char = 'é';
    let kanji: char = '日';
    let emoji: char = '🦀';

    println!("{huruf} {aksen} {kanji} {emoji}");
    // Method bawaan yang berguna pada `char`:
    println!("Huruf? {}, Angka? {}, Kapital: {}", huruf.is_alphabetic(), '9'.is_numeric(), 'a'.to_ascii_uppercase());
}
```

#### 5) Unit Type (`()`)
Tipe khusus yang hanya memiliki satu nilai yaitu `()` (ukuran 0 byte). Digunakan saat fungsi atau ekspresi tidak mengembalikan data apa pun (mirip *void*).
```rust
fn cetak_garis() -> () { // Biasanya `-> ()` cukup tidak ditulis
    println!("----------");
}

fn main() {
    cetak_garis();
}
```

---

### B. Tipe Compound (Gabungan Beberapa Nilai)

#### 1) Tuple `(T1, T2, ...)`
Mengelompokkan beberapa nilai yang **tipenya boleh berbeda**. Panjangnya tetap setelah dideklarasikan.
```rust
fn main() {
    let user: (&str, u8, bool) = ("Ani", 22, true);

    // Cara 1: Membongkar isi tuple (Destructuring)
    let (nama, umur, aktif) = user;

    // Cara 2: Mengakses dengan titik + indeks (mulai dari 0)
    println!("Nama: {}, Umur: {}, Aktif: {}", user.0, user.1, aktif);
    println!("Destructured: {nama} ({umur})");
}
```

#### 2) Array `[T; N]`
Semua elemen **harus bertipe sama** (`T`), panjangnya **tetap** (`N`), dan disimpan bersebelahan di Stack:
```rust
fn main() {
    let nilai: [i32; 4] = [80, 90, 85, 95];
    let nol_lima_kali = [0; 5]; // Membuat [0, 0, 0, 0, 0]
    println!("Elemen pertama: {}, panjang: {}, nol: {:?}", nilai[0], nilai.len(), nol_lima_kali);
}
```
*(Jika membutuhkan daftar yang panjangnya bisa bertambah/berkurang secara dinamis saat runtime, gunakan `Vec<T>` yang dibahas di [Bab 03](../03-koleksi-closure-dan-iterator/materi.md).)*

#### 3) Slice (`&[T]` dan `&str`)
Referensi ke sebagian (atau seluruh) elemen dari Array, Vector, atau String tanpa menyalin data:
```rust
fn main() {
    let angka = [10, 20, 30, 40, 50];
    let irisan: &[i32] = &angka[1..4]; // [20, 30, 40]
    println!("Irisan: {:?}", irisan);
}
```

---

### C. Konversi Tipe Data (Type Casting dengan `as`)

Rust **tidak pernah melakukan konversi tipe angka secara otomatis** (implisit). Menjumlahkan `i32 + f64` atau `u8 + u32` akan ditolak compiler. Kamu harus melakukan konversi secara eksplisit memakai kata kunci **`as`** (atau `.into()` / `TryFrom` untuk konversi aman):

```rust
fn main() {
    let bulat: i32 = 10;
    let desimal: f64 = 2.5;

    let jumlah = (bulat as f64) + desimal; // 12.5
    let dibulatkan = 3.99_f64 as i32;      // 3 (bagian desimal dipotong!)
    println!("{jumlah}, {dibulatkan}");
}
```

---

### D. Peta Ringkas Tipe Data Lainnya di Rust

Selain tipe dasar di atas, berikut seluruh kelompok tipe data lain yang akan kamu pelajari di bab-bab berikutnya:

| Kelompok Tipe | Contoh Tipe | Penjelasan Singkat | Lokasi Materi |
| :--- | :--- | :--- | :---: |
| **Teks** | `&str`, `String` | Teks pinjaman UTF-8 vs teks pemilik di Heap | [Bagian 6](#6-mengenal-string-vs-str) & [Bab 07](../07-string-slice-dan-manipulasi-teks/materi.md) |
| **Koleksi Dinamis** | `Vec<T>`, `VecDeque<T>`, `HashMap<K, V>`, `BTreeMap<K, V>`, `HashSet<T>`, `BTreeSet<T>`, `BinaryHeap<T>` | Struktur data dinamis di Heap (`std::collections`) | [Bab 03](../03-koleksi-closure-dan-iterator/materi.md) & [Bab 13](../13-semua-method-koleksi-dan-struktur-data/materi.md) |
| **Tipe Kustom** | `struct`, `enum`, `union` | Mengelompokkan data/varian buatan sendiri | [Bab 02](../02-ownership-borrowing-dan-struct/materi.md) |
| **Error & Opsional** | `Option<T>`, `Result<T, E>` | Menggantikan nilai kosong & penanganan error aman | [Bab 04](../04-error-handling-generics-dan-trait/materi.md) |
| **Referensi & Smart Pointer** | `&T`, `&mut T`, `Box<T>`, `Rc<T>`, `Arc<T>`, `RefCell<T>`, `Mutex<T>`, `Cow<'a, B>` | Peminjaman memori & manajemen kepemilikan lanjutan | [Bab 02](../02-ownership-borrowing-dan-struct/materi.md), [Bab 05](../05-lanjutan-lifetime-smart-pointer-async/materi.md), [Bab 15](../15-fitur-lanjutan-type-system-dan-unsafe/materi.md) |
| **Fungsi & Pointer** | `fn(i32) -> i32`, `*const T`, `*mut T` | Function pointer & raw pointer (`unsafe`) | [Bab 15](../15-fitur-lanjutan-type-system-dan-unsafe/materi.md) |
| **Never Type** | `!` | Tipe untuk ekspresi yang tidak pernah selesai (`panic!`, `loop`) | [Bab 15](../15-fitur-lanjutan-type-system-dan-unsafe/materi.md) |

---

## 4. Fungsi (`fn`) & Konsep Expression vs Statement

Fungsi membantu memecah program menjadi bagian kecil yang bisa dipakai ulang. Di Rust, tipe **setiap parameter wajib ditulis** (`a: i32`), dan tipe **nilai kembalian** ditulis setelah panah `->` (`-> i32`).

- **Statement (Pernyataan):** perintah yang melakukan aksi dan diakhiri `;`, **tidak menghasilkan nilai** (misal `let x = 5;`).
- **Expression (Ekspresi):** potongan kode yang mengevaluasi dan **menghasilkan nilai** serta **tidak diakhiri `;`** (misal `a + b` di baris terakhir fungsi).

```rust
fn tambah(a: i32, b: i32) -> i32 {
    a + b // Tanpa titik koma `;` -> otomatis menjadi nilai kembalian!
}

fn sapa(nama: &str) {
    println!("Halo, {nama}!"); // Tidak punya `->`, berarti mengembalikan `()` (unit/kosong)
}

fn main() {
    sapa("Budi");
    println!("Hasil 5 + 3 = {}", tambah(5, 3));
}
```

```mermaid
flowchart LR
    B["Baris Terakhir Blok"] -->|"Tanpa titik koma ; (Expression)"| R1["Menghasilkan Nilai (Auto-Return)"]
    B -->|"Pakai titik koma ; (Statement)"| R2["Tidak Menghasilkan Nilai - unit ()"]
```

> [!IMPORTANT]
> **Penyebab Error Paling Sering di Fungsi:**
> Jika kamu menulis `a + b;` (memakai titik koma `;`) di baris terakhir fungsi `-> i32`, Rust akan protes *"mismatched types: expected `i32`, found `()`"*. Hapus titik komanya atau gunakan `return a + b;`.

---

## 5. Kontrol Alur (`if/else`, `loop`, `while`, `for`)

### A. `if` adalah Ekspresi!
Kondisi `if` tidak perlu tanda kurung `(...)` dan **wajib** bertipe `bool` (menulis `if 1` atau `if angka` akan ditolak compiler). Karena `if` adalah *expression*, hasilnya bisa langsung disimpan ke variabel — asalkan tipe cabang `if` dan `else` sama:
```rust
fn main() {
    let nilai = 85;
    let status = if nilai >= 75 { "Lulus" } else { "Mengulang" };
    println!("Status: {status}");
}
```

### B. Tiga Jenis Perulangan
Perhatikan dua bentuk rentang (*range*) pada `for`: `1..5` (**eksklusif**: `1, 2, 3, 4`) vs `1..=5` (**inklusif**: `1, 2, 3, 4, 5`).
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
fn main() {
    let teks = "  Belajar Rust itu Asik  ";
    println!("Trim: '{}'", teks.trim());
    println!("Kapital: {}", teks.to_uppercase());
    println!("Ada 'Rust'? {}", teks.contains("Rust"));
    println!("Ganti: {}", teks.replace("Asik", "Keren"));
    println!("Jumlah karakter asli: {}", teks.chars().count());
}
```

> [!WARNING]
> **Jangan pernah mengindeks string seperti `teks[0]`!**
> String Rust berformat UTF-8 di mana 1 karakter (misal emoji `'🦀'`) bisa memakan 4 byte. Gunakan `teks.chars().nth(0)` yang aman dan mengembalikan `Option<char>`.

---

<div align="center">

⬅️ [Bab 00: Cheatsheet](../00-cheatsheet-sintaks-dan-fungsi-rust.md) · [📝 Kerjakan Soal Bab 01](./soal.md) · ➡️ [Bab 02: Ownership & Struct](../02-ownership-borrowing-dan-struct/materi.md)

</div>
