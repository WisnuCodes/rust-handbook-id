[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 11](./materi.md) · [➡️ Bank Soal Bab 12](../12-bank-soal-komprehensif/level-1-mudah.md)

# 📝 Soal Latihan Bab 11: Cargo & Macro (`macro_rules!`)

> [!TIP]
> Semua soal `macro_rules!` di bawah ini menggunakan fitur standar Rust sehingga dapat langsung dijalankan tanpa library tambahan.

**Daftar Progres:**
- [ ] Soal 1 — Macro `cetak_semua!` dengan Repetition (`🟢 Mudah`)
- [ ] Soal 2 — Macro `set!` untuk `HashSet` (`🟡 Menengah`)
- [ ] Soal 3 — Macro Rekursif `cari_maks!` (`🟡 Menengah–Susah`)
- [ ] Soal 4 — Macro `buat_model!` Code Generator (`🔴 Susah`)
- [ ] Soal 5 — Merancang `Cargo.toml` (`🟢 Konseptual`)

---

## Soal 1 (`🟢 Mudah`) — Macro `cetak_semua!` dengan Repetition

Buat `macro_rules! cetak_semua` yang menerima sejumlah argumen `$x:expr` dipisahkan koma (minimal 1 argumen) dan mencetak tiap argumen di baris baru.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Gunakan pola `( $( $x:expr ),+ $(,)? ) => { $( println!("{}", $x); )+ };`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
macro_rules! cetak_semua {
    ( $( $x:expr ),+ $(,)? ) => {
        $(
            println!("{}", $x);
        )+
    };
}

fn main() {
    cetak_semua!("Halo", 42, 3.14, true);
}
```

</details>

---

## Soal 2 (`🟡 Menengah`) — Macro `set!` (Membuat `HashSet` Sekejap)

Buat `macro_rules! set` yang mendukung `set![]` (kosong) maupun `set![1, 2, 2, 3]`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Buat 2 lengan di dalam `macro_rules!`: lengan kosong `() => { HashSet::new() };` dan lengan berulang `( $( $item:expr ),+ $(,)? ) => {{ ... }};`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::collections::HashSet;

macro_rules! set {
    () => {
        HashSet::new()
    };
    ( $( $item:expr ),+ $(,)? ) => {{
        let mut s = HashSet::new();
        $(
            s.insert($item);
        )+
        s
    }};
}

fn main() {
    let kosong: HashSet<i32> = set![];
    let angka = set![1, 2, 2, 3, 4, 4];
    println!("Kosong: {:?}, Angka: {:?}", kosong, angka);
}
```

</details>

---

## Soal 3 (`🟡 Menengah–Susah`) — Macro `cari_maks!` (Variadic Max Rekursif)

Buat `macro_rules! cari_maks` yang dapat menerima 1 atau lebih angka dan mengembalikan nilai terbesarnya (`cari_maks!(10, 3, 42, 7)` -> `42`).

<details>
<summary>💡 Petunjuk (Hint)</summary>

Base case: `($x:expr) => ($x);`. Recursive case: `($x:expr, $($sisa:expr),+ $(,)?) => (std::cmp::max($x, cari_maks!($($sisa),+)));`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
macro_rules! cari_maks {
    ($x:expr) => ($x);
    ($x:expr, $($sisa:expr),+ $(,)?) => (
        std::cmp::max($x, cari_maks!($($sisa),+))
    );
}

fn main() {
    println!("Maks 1: {}", cari_maks!(5));
    println!("Maks 2: {}", cari_maks!(10, 3, 42, 7));
}
```

</details>

---

## Soal 4 (`🔴 Susah`) — Macro `buat_model!` (Code Generation)

Buat `macro_rules! buat_model` yang menerima nama struct dan daftar `field: Tipe`, lalu otomatis menghasilkan `struct` tersebut beserta method getter `&self -> &Tipe` untuk setiap field.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Tangkap dengan `( $nama:ident { $( $field:ident : $tipe:ty ),* $(,)? } )`, lalu generate `struct $nama { ... }` dan `impl $nama { $( fn $field(&self) -> &$tipe { &self.$field } )* }`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
macro_rules! buat_model {
    ( $nama:ident { $( $field:ident : $tipe:ty ),* $(,)? } ) => {
        #[derive(Debug)]
        struct $nama {
            $( $field: $tipe, )*
        }

        impl $nama {
            $(
                fn $field(&self) -> &$tipe {
                    &self.$field
                }
            )*
        }
    };
}

buat_model!(Pengguna {
    nama: String,
    email: String,
});

fn main() {
    let u = Pengguna {
        nama: String::from("Rina"),
        email: String::from("rina@mail.com"),
    };
    println!("Nama: {}, Email: {}", u.nama(), u.email());
}
```

</details>

---

## Soal 5 (`🟢 Konseptual`) — Merancang `Cargo.toml`

Tuliskan `Cargo.toml` untuk proyek `api_kasir` (`0.1.0`, edition `2021`) yang memakai `tokio` (`1`, fitur `"full"`), `serde` (`1.0`, fitur `"derive"`), `serde_json` (`1.0`), serta `rand` (`0.8`) khusus untuk unit test (`dev-dependencies`).

<details>
<summary>💡 Petunjuk (Hint)</summary>

Gunakan bagian `[package]`, `[dependencies]`, dan `[dev-dependencies]`. Fitur ditulis sebagai `features = ["..."]`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

```toml
[package]
name = "api_kasir"
version = "0.1.0"
edition = "2021"

[dependencies]
tokio = { version = "1", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

[dev-dependencies]
rand = "0.8"
```
**Perintah verifikasi & build produksi:**
```bash
cargo check
cargo test
cargo build --release
```

</details>

---

<div align="center">

⬅️ [Materi Bab 11](./materi.md) · ➡️ [Bab 12: Bank Soal Komprehensif](../12-bank-soal-komprehensif/level-1-mudah.md)

</div>
