[🏠 Daftar Isi](../README.md) · [⬅️ Bab 43](../43-partial-move-interior-mutability-dan-closure-capture/materi.md) · [📝 Latihan Soal Bab 44](./soal.md)

# 🔢 Bab 44: Combinator `Option`/`Result` & Keamanan Numerik (`as`, Overflow, `f64`)

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 43](../43-partial-move-interior-mutability-dan-closure-capture/materi.md)** sekaligus memperluas `Option`/`Result` dari [Bab 04](../04-error-handling-generics-dan-trait/materi.md) dan operator/casting dari [Bab 08](../08-kompilasi-komentar-literal-operator-dan-format/materi.md) & [Bab 14](../14-trait-standar-dan-operator-overloading/materi.md). Setelah ini, lanjutkan ke 4 jebakan halus `T: 'static` & temporary scope di [Bab 45](../45-jebakan-halus-static-temporary-scope-dan-iterasi/materi.md).
>
> **Fokus Pembahasan:**  
> Bab terakhir penguasaan inti ini membahas dua hal yang membuat kode Rust jauh lebih bersih dan bebas bug tersembunyi: **mengubah `match` bertingkat menjadi combinator `Option`/`Result` yang elegan**, serta **menghindari jebakan konversi angka `as` dan floating-point `f64`**.

---

## 1. Peta Lengkap Combinator `Option` & `Result`

Alih-alih menulis `match` bersarang untuk memeriksa nilai kosong atau error bertahap, gunakan method combinator standar:

| Method | Pada Tipe | Fungsi Utama |
| :--- | :--- | :--- |
| **`.map(f)`** | `Option` & `Result` | Mengubah nilai di dalam `Some`/`Ok` secara sinkron (tidak bisa gagal lagi) |
| **`.and_then(f)`** | `Option` & `Result` | Merangkai langkah berikutnya yang **juga mengembalikan `Option`/`Result`** (*flatmap*) |
| **`.or_else(f)`** | `Option` & `Result` | Menjalankan fallback hanya jika bernilai `None`/`Err` |
| **`.ok_or(e)` / `.ok_or_else(\|\| e)`** | `Option` | Mengubah `Option<T>` menjadi `Result<T, E>` agar bisa diteruskan dengan `?` |
| **`.inspect(f)` / `.inspect_err(f)`** | `Option` & `Result` | Mengintip nilai/error (misal logging) tanpa mengonsumsi nilai aslinya |
| **`.transpose()`** | `Option<Result>` / `Result<Option>` | Membalik **`Option<Result<T, E>>` ⇄ `Result<Option<T>, E>`**! |

### Contoh Praktis: Keajaiban `.transpose()`, `.and_then()`, & `.or_else()`

```rust
fn parse_opsional_port(input: Option<&str>) -> Result<Option<u16>, std::num::ParseIntError> {
    // Jika input `None` -> langsung `Ok(None)`.
    // Jika input `Some("abc")` -> `.map(str::parse)` menghasilkan `Some(Err(...))`,
    // lalu `.transpose()` membaliknya menjadi `Err(...)`!
    input.map(|s| s.trim().parse::<u16>()).transpose()
}

fn ambil_angka_positif(teks: &str) -> Option<u32> {
    teks.parse::<i32>()
        .ok()
        .and_then(|n| if n > 0 { Some(n as u32) } else { None })
        .or_else(|| Some(1)) // Nilai default fallback hanya dipanggil jika gagal!
}

fn main() {
    println!("None      -> {:?}", parse_opsional_port(None));
    println!("Some 8080 -> {:?}", parse_opsional_port(Some(" 8080 ")));
    println!("Some abc  -> {:?}", parse_opsional_port(Some("abc")));
    println!("Positif   -> {:?}", ambil_angka_positif("-5"));
}
```

---

## 2. Jebakan Angka #1: Silent Truncation pada Casting `as`

Di Rust, operator `as` **tidak pernah panic dan tidak mengembalikan `Result`** saat mengecilkan angka! Ia langsung memotong bit atasnya (*silent truncation*):

```rust
fn main() {
    let besar: i32 = 300;
    let terpotong = besar as u8; // ⚠️ BAHAYA: 300 % 256 = 44 diam-diam!
    println!("300 as u8 secara diam-diam menjadi: {}", terpotong);

    // ✅ Solusi idiomatis & aman: gunakan TryFrom!
    match u8::try_from(besar) {
        Ok(v) => println!("Berhasil konversi aman: {}", v),
        Err(_) => println!("Gagal aman: {} di luar rentang u8 (0..=255)", besar),
    }
}
```

> [!WARNING]
> Selalu curigai pemakaian `as` saat mengecilkan tipe (`i64 as i32`, `usize as u16`) atau mengubah tanda (`i32 as u32`, karena `-1_i32 as u32 == 4_294_967_295`!). Gunakan **`TryFrom` / `try_into()`** untuk nilai dari input luar, dan **`From`** jika memperbesar tipe (`u32::from(byte)`).

---

## 3. Jebakan Angka #2: Bahaya `f64` untuk Uang & Perbandingan `NaN`

1. **Jangan pernah memakai `f32`/`f64` untuk menghitung uang, saldo, atau harga!** Floating-point biner IEEE-754 tidak bisa merepresentasikan `0.1` atau `0.2` secara eksak di basis-2.
2. **`f64` tidak mengimplementasikan `Eq` dan `Ord`:** karena `f64::NAN == f64::NAN` bernilai **`false`**!

```rust
fn main() {
    // 1. Kesalahan presisi IEEE-754 pada float:
    let a = 0.1_f64 + 0.2_f64;
    println!("Apakah 0.1 + 0.2 == 0.3 di f64? {} (nilai asli: {:.17})", a == 0.3_f64, a);

    // ✅ Solusi standar untuk uang: simpan dalam satuan integer terkecil (sen / rupiah penuh)!
    let harga_a_sen: i64 = 10; // $0.10
    let harga_b_sen: i64 = 20; // $0.20
    assert_eq!(harga_a_sen + harga_b_sen, 30); // Tepat 100%!

    // 2. Jebakan NaN:
    let nan = f64::NAN;
    println!("Apakah NaN == NaN? {}", nan == nan); // false!

    // Untuk sorting slice float dengan aman, gunakan `.total_cmp(...)`:
    let mut skor = [3.5_f64, 1.2, 9.8];
    skor.sort_by(f64::total_cmp);
    println!("Skor terurut aman: {:?}", skor);
}
```

---

<div align="center">

⬅️ [Bab 43: Partial Move, Interior Mutability & Closure Capture](../43-partial-move-interior-mutability-dan-closure-capture/materi.md) · [📝 Kerjakan Soal Bab 44](./soal.md) · [Bab 45: Jebakan Halus `T: 'static`, Temporary Scope & Iterasi ➡️](../45-jebakan-halus-static-temporary-scope-dan-iterasi/materi.md)

</div>
