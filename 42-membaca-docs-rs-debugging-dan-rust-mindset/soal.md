[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 42](./materi.md)

# 📝 Soal Latihan Bab 42: Membaca `docs.rs`, Debugging Harian, & *Rust Mindset*

**Daftar Progres:**
- [ ] Soal 1 — Mengubah Struct Flag Boolean Rawan Bug Menjadi *Enum State Machine* (`🟢 Mudah–Menengah`)
- [ ] Soal 2 — Memakai `dbg!()` di Tengah Ekspresi Tanpa Memindahkan Ownership Permanen (`🟢 Mudah`)
- [ ] Soal 3 — Mengganti Pewarisan OOP dengan *Composition + Trait* (`🟡 Menengah`)
- [ ] Soal 4 — Memahami Signature `docs.rs` & *Blanket Implementation* (`🟢 Mudah`)
- [ ] Soal 5 — Menjalankan Debugging Backtrace di Windows PowerShell & Linux (`🟢 Mudah`)

---

## Soal 1 (`🟢 Mudah–Menengah`) — *Make Illegal States Unrepresentable*

Di kode bergaya OOP berikut:
```rust,ignore
struct KoneksiLama {
    terhubung: bool,
    sedang_error: bool,
    pesan_error: Option<String>,
    session_id: Option<u64>,
}
```
Ubahlah menjadi `enum StatusKoneksi` dengan 3 varian yang sah saja (`Terputus`, `Terhubung { session_id: u64 }`, dan `Gagal { pesan: String }`), lalu buat method `fn ringkasan(&self) -> String` untuk mencetak status masing-masing varian di `main()`.

<details><summary>💡 Petunjuk</summary>

Dengan `enum`, tidak mungkin terjadi keadaan invalid seperti `terhubung == true` sekaligus `session_id == None`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
enum StatusKoneksi {
    Terputus,
    Terhubung { session_id: u64 },
    Gagal { pesan: String },
}

impl StatusKoneksi {
    fn ringkasan(&self) -> String {
        match self {
            Self::Terputus => String::from("Belum terhubung"),
            Self::Terhubung { session_id } => format!("Aktif (session #{})", session_id),
            Self::Gagal { pesan } => format!("Error koneksi: {}", pesan),
        }
    }
}

fn main() {
    let s0 = StatusKoneksi::Terputus;
    let s1 = StatusKoneksi::Terhubung { session_id: 901 };
    let s2 = StatusKoneksi::Gagal {
        pesan: String::from("Timeout 5s"),
    };
    println!("{}", s0.ringkasan());
    println!("{}", s1.ringkasan());
    println!("{}", s2.ringkasan());
}
```
</details>

---

## Soal 2 (`🟢 Mudah`) — Debugging dengan `dbg!` dan Tetap Memakai Nilainya

Diberikan `let nama = String::from("Rust");`. Gunakan `dbg!(&nama)` (meminjam agar tidak memindahkan ownership `nama`) dan `let panjang = dbg!(nama.len());` lalu cetak `nama` dan `panjang` dengan `println!`.

<details><summary>💡 Petunjuk</summary>

`dbg!(nama)` akan memakan ownership `nama` (meski mengembalikannya ke variabel baru), sedangkan `dbg!(&nama)` cukup meminjam!

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
fn main() {
    let nama = String::from("Rust");
    dbg!(&nama);
    let panjang = dbg!(nama.len());
    println!("String '{}' punya panjang {} byte", nama, panjang);
}
```
</details>

---

## Soal 3 (`🟡 Menengah`) — Mengganti OOP Inheritance dengan *Composition + Trait*

Buat:
1. `struct InfoUmum { nama: String, hp: u32 }` (data bersama via *composition*).
2. `trait DapatBertarung { fn serang(&self) -> u32; }` (perilaku bersama via *trait*).
3. Dua struct terpisah: `struct Ksatria { info: InfoUmum, pedang: u32 }` dan `struct Penyihir { info: InfoUmum, mana: u32 }` yang masing-masing menaruh `InfoUmum` sebagai field dan mengimplementasikan `DapatBertarung`.

<details><summary>💡 Petunjuk</summary>

Gunakan slice `&[&dyn DapatBertarung]` atau fungsi generik `<T: DapatBertarung>` untuk menjalankan serangan seluruh karakter secara polimorfik tanpa class induk!

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
struct InfoUmum {
    nama: String,
    _hp: u32,
}

trait DapatBertarung {
    fn nama(&self) -> &str;
    fn serang(&self) -> u32;
}

struct Ksatria {
    info: InfoUmum,
    pedang: u32,
}

impl DapatBertarung for Ksatria {
    fn nama(&self) -> &str {
        &self.info.nama
    }
    fn serang(&self) -> u32 {
        self.pedang * 2
    }
}

struct Penyihir {
    info: InfoUmum,
    mana: u32,
}

impl DapatBertarung for Penyihir {
    fn nama(&self) -> &str {
        &self.info.nama
    }
    fn serang(&self) -> u32 {
        self.mana + 15
    }
}

fn main() {
    let k = Ksatria {
        info: InfoUmum { nama: String::from("Arthur"), _hp: 120 },
        pedang: 18,
    };
    let p = Penyihir {
        info: InfoUmum { nama: String::from("Merlin"), _hp: 80 },
        mana: 25,
    };

    let tim: [&dyn DapatBertarung; 2] = [&k, &p];
    for anggota in tim {
        println!("{} menyerang dengan damage {}!", anggota.nama(), anggota.serang());
    }
}
```
</details>

---

## Soal 4 (`🟢 Mudah`) — Membaca Signature `docs.rs`

Perhatikan signature dari `docs.rs` berikut:
```rust,ignore
pub fn filter<P>(self, predicate: P) -> Filter<Self, P>
where
    Self: Sized,
    P: FnMut(&Self::Item) -> bool,
```
Jawab 3 pertanyaan ini:
1. Mengapa setelah `.filter(...)` kita tidak bisa memakai variabel iterator awalnya lagi?
2. Apa arti simbol `&Self::Item` pada closure `predicate` (khususnya jika iterator berasal dari `vec.iter()`)?
3. Mengapa implementasi `std::fmt::Display` otomatis memberi method `.to_string()` tanpa perlu menulis `impl ToString`?

<details><summary>💡 Petunjuk</summary>

Lihat parameter `self` (move), kombinasi `&` dari `vec.iter()` + `&` milik `filter`, serta *Blanket Implementation* di `std`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

1. Karena `filter(self, ...)` menerima `self` **by value** (memindahkan kepemilikan iterator ke dalam `Filter<Self, P>`).
2. `filter` selalu meminjam item dengan `&Self::Item`. Jika iterator awal berasal dari `vec.iter()` yang itemnya sudah `&T`, maka parameter predicate menjadi **`&&T`**.
3. Karena `std` punya **Blanket Implementation**: `impl<T: Display + ?Sized> ToString for T`.

</details>

---

## Soal 5 (`🟢 Mudah`) — Menyalakan Backtrace Penuh Saat Panic

Tuliskan perintah untuk menjalankan `cargo run` dengan stack trace panic lengkap di:
1. **Windows PowerShell**
2. **Linux / macOS (Bash/Zsh)**

<details><summary>💡 Petunjuk</summary>

Gunakan environment variable `RUST_BACKTRACE=1` (ringkas) atau `RUST_BACKTRACE=full` (lengkap dengan info variabel/baris).

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

1. **Windows PowerShell:**
   ```powershell
   $env:RUST_BACKTRACE="full"; cargo run
   ```
2. **Linux / macOS (Bash/Zsh):**
   ```bash
   RUST_BACKTRACE=full cargo run
   ```

</details>

---

<div align="center">

⬅️ [Kembali ke Materi Bab 42](./materi.md) · [🏠 Daftar Isi](../README.md)

</div>
