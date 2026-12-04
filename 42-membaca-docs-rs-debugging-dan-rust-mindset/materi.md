[🏠 Daftar Isi](../README.md) · [⬅️ Bab 41](../41-method-resolution-konversi-tipe-dan-api-design/materi.md) · [📝 Latihan Soal Bab 42](./soal.md)

# 🔍 Bab 42: Membaca `docs.rs`, Debugging Harian, & *Rust Mindset* (Anti-OOP Trap)

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 41 (Method Resolution & Desain API)](../41-method-resolution-konversi-tipe-dan-api-design/materi.md)** dengan melatih cara membaca `docs.rs`, debugging harian, dan mengubah pola pikir OOP menuju *Rust Mindset*. Selanjutnya kita membedah kasus-kasus halus *ownership* di [Bab 43](../43-partial-move-interior-mutability-dan-closure-capture/materi.md).
>
> **Fokus Pembahasan:**  
> Menguasai sintaks saja belum cukup — programmer Rust yang mandiri tahu **cara membaca halaman dokumentasi `docs.rs` yang penuh generic rumit**, tahu cara melacak panic dengan cepat, dan tidak memaksakan pola OOP klasik yang justru melawan *borrow checker*.

---

## 1. Panduan Membedah Dokumentasi `docs.rs` & `doc.rust-lang.org`

Saat membuka dokumentasi `Iterator::map` atau crate seperti `axum` / `tokio`, pembelajar sering kewalahan melihat signature seperti:

```rust,ignore
pub fn map<B, F>(self, f: F) -> Map<Self, F>
where
    Self: Sized,
    F: FnMut(Self::Item) -> B,
```

Cara membacanya dalam 4 langkah cepat:
1. **Abaikan `Map<Self, F>` dulu:** fokus pada apa trait yang diimplementasikan tipe hasil tersebut (`impl Iterator<Item = B> for Map<...>` -> artinya hasilnya masih berupa `Iterator` beritem `B`!).
2. **Perhatikan `self` vs `&self` vs `&mut self`:**
   - `self` (tanpa `&`): method **memakan** ownership receiver (`into_iter()`, `.map()`).
   - `&self` / `&mut self`: hanya meminjam (`len()`, `push()`).
3. **Kenapa di `docs.rs` ada bagian *Blanket Implementations*?**
   - Misalnya `impl<T, U> Into<U> for T where U: From<T>` dan `impl<T: Display> ToString for T`.
   - Artinya: kalau kamu mengimplementasikan `Display` untuk struct-mu, kamu **otomatis mendapat** method `.to_string()` tanpa menulisnya lagi!
4. **Cek *Feature Flags* & *Auto Traits*:**
   - Crate besar (`tokio`, `serde`, `reqwest`) menandai fitur opsional di kotak biru `Available on crate feature "..." only` — kalau method tidak ketemu di IDE, hampir pasti feature-nya belum diaktifkan di `Cargo.toml`!
   - Bagian *Auto Trait Implementations* menunjukkan apakah struct aman dikirim lintas thread (`Send` / `Sync`).

---

## 2. Workflow Debugging Harian di Rust

| Alat / Env | Kapan Dipakai | Contoh / Catatan Penting |
| :--- | :--- | :--- |
| **`dbg!(expr)`** | Mengecek nilai di tengah ekspresi tanpa mengubah struktur kode | `let x = dbg!(a + b) * 2;` — mencetak `[src/main.rs:4] a + b = ...` ke `stderr` dan **mengembalikan ownership nilainya!** |
| **`RUST_BACKTRACE=1`** | Melacak urutan pemanggilan fungsi tepat saat program mengalami `panic!` | Windows PowerShell: `$env:RUST_BACKTRACE=1; cargo run` · Bash: `RUST_BACKTRACE=1 cargo run` (gunakan `full` untuk stack lengkap) |
| **`eprintln!(...)`** | Log cepat tanpa mengotori `stdout` (penting untuk CLI yang outputnya di-pipe `>`!) | Selalu cetak pesan error/debug ke `stderr` via `eprintln!` |
| **`rust-analyzer` (IDE)** | Memahami tipe implisit di rantai iterator kompleks | Aktifkan *Inlay Type Hints*, *Go to Definition* ke source `std`, serta tombol *Run Test* langsung di atas `#[test]` |

### Keajaiban `dbg!()` di Tengah Rantai Ekspresi

```rust
fn main() {
    let daftar = [2, 4, 6, 8];
    // `dbg!` mengembalikan nilai yang dicetaknya sehingga tidak memutus chaining/ownership!
    let total: i32 = dbg!(daftar.iter().map(|x| x * 10).sum());
    println!("Total akhir: {}", total);
}
```

---

## 3. Transisi *Mindset*: Dari OOP (Java/Python/JS/C++) ke *Rust Mindset*

Banyak frustrasi saat belajar Rust terjadi karena mencoba **menerjemahkan desain class OOP secara mentah**. Berikut tiga pola jebakan OOP dan padanan sehatnya di Rust:

| Kebiasaan OOP Klasik | Mengapa Bermasalah di Rust | Padanan Idiomatis *Rust Mindset* |
| :--- | :--- | :--- |
| **Inheritance bertingkat (`class Anjing extends Hewan`)** | Rust tidak punya pewarisan data struct (`extends`) | **Composition** (struct di dalam struct) + **Trait** untuk perilaku bersama |
| **Objek saling pegang dua arah (`Parent <-> Child` pointer)** | Memicu perang borrow checker atau siklus `Rc<RefCell>` bocor | **Indeks `Vec` (*Index Arena*)**, **ID kunci `HashMap`**, atau aliran data satu arah (Parent ➔ Child) |
| **State boolean berantakan + `null` (`is_paid: bool, shipped_at: Option<...>`)** | Mengizinkan status tidak masuk akal (belum bayar tapi sudah dikirim!) | **Enum State Machine** (*Illegal states unrepresentable!*) |

### Contoh Transformasi OOP ➔ Rust *Enum State Machine*

❌ **Gaya OOP rawan bug:** banyak `Option` & `bool` terpisah yang bisa tidak sinkron.  
✅ **Gaya Rust:** setiap state hanya membawa data yang relevan untuk state tersebut!

```rust
enum StatusPesanan {
    MenungguBayar { batas_menit: u32 },
    Diproses { resi_gudang: String },
    Dikirim { kurir: &'static str, no_resi: String },
}

impl StatusPesanan {
    fn tampilkan(&self) {
        match self {
            Self::MenungguBayar { batas_menit } => {
                println!("Bayar dalam {} menit", batas_menit);
            }
            Self::Diproses { resi_gudang } => {
                println!("Sedang dikemas (gudang: {})", resi_gudang);
            }
            Self::Dikirim { kurir, no_resi } => {
                println!("Dikirim via {} [{}]", kurir, no_resi);
            }
        }
    }
}

fn main() {
    let mut pesanan = StatusPesanan::MenungguBayar { batas_menit: 30 };
    pesanan.tampilkan();

    pesanan = StatusPesanan::Diproses {
        resi_gudang: String::from("GDG-01"),
    };
    pesanan.tampilkan();

    pesanan = StatusPesanan::Dikirim {
        kurir: "JNE",
        no_resi: String::from("RESI-9981"),
    };
    pesanan.tampilkan();
}
```

---

<div align="center">

⬅️ [Bab 41: Method Resolution, Konversi Tipe & API Design](../41-method-resolution-konversi-tipe-dan-api-design/materi.md) · [📝 Kerjakan Soal Bab 42](./soal.md) · [Bab 43: Partial Move, Interior Mutability & Closure Capture ➡️](../43-partial-move-interior-mutability-dan-closure-capture/materi.md)

</div>
