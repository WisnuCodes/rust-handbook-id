[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 38](./materi.md)

# 📝 Soal Latihan Bab 38: Fitur Rust Terbaru, *Strict Provenance*, Plugin, Monorepo, & AI/ML

**Daftar Progres:**
- [ ] Soal 1 — Trait Upcasting `&dyn KendaraanListrik` ke `&dyn Mesin` & `&dyn Any` (`🟡 Menengah`)
- [ ] Soal 2 — Menyederhanakan Nested `match` Menjadi `if let` Chain (`🟢 Mudah–Menengah`)
- [ ] Soal 3 — Tagged Pointer Menggunakan Strict Provenance (`addr()` & `with_addr()`) (`🟡 Menengah`)
- [ ] Soal 4 — Konfigurasi `[workspace.package]` & `[workspace.dependencies]` (`🟢 Mudah`)
- [ ] Soal 5 — Menentukan Alat Monorepo, Plugin `cdylib`, & Stack AI/ML Rust (`🟢 Mudah`)

---

## Soal 1 (`🟡 Menengah`) — Trait Upcasting Langsung di Rust 1.86+

Buat hierarki trait:
- `trait Komponen: std::any::Any { fn kode(&self) -> &'static str; }`
- `trait Sensor: Komponen { fn baca_nilai(&self) -> f64; }`
Implementasikan pada `struct SensorSuhu { id: &'static str, celcius: f64 }`.
Di `main()`, simpan referensi `&dyn Sensor`, lakukan **upcast langsung** ke `&dyn Komponen` dan ke `&dyn Any`, lalu lakukan `downcast_ref::<SensorSuhu>()`!

<details><summary>💡 Petunjuk</summary>

Pastikan `Komponen: Any` agar `Sensor` (subtrait-nya) ikut mewarisi kemampuan upcast ke `dyn Any`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
use std::any::Any;

trait Komponen: Any {
    fn kode(&self) -> &'static str;
}

trait Sensor: Komponen {
    fn baca_nilai(&self) -> f64;
}

struct SensorSuhu {
    id: &'static str,
    celcius: f64,
}

impl Komponen for SensorSuhu {
    fn kode(&self) -> &'static str {
        self.id
    }
}

impl Sensor for SensorSuhu {
    fn baca_nilai(&self) -> f64 {
        self.celcius
    }
}

fn main() {
    let s = SensorSuhu {
        id: "TEMP-01",
        celcius: 29.5,
    };
    let sensor_ref: &dyn Sensor = &s;

    // Trait Upcasting ke supertrait
    let komp_ref: &dyn Komponen = sensor_ref;
    println!("Kode komponen: {} | Nilai: {} C", komp_ref.kode(), sensor_ref.baca_nilai());

    // Trait Upcasting ke Any lalu downcast kembali ke tipe konkret
    let any_ref: &dyn Any = sensor_ref;
    let konkret = any_ref.downcast_ref::<SensorSuhu>().unwrap();
    assert!((konkret.celcius - 29.5).abs() < f64::EPSILON);
}
```
</details>

---

## Soal 2 (`🟢 Mudah–Menengah`) — Validasi Input Bersih dengan *Let Chains*

Ubah logika validasi berantai berikut memakai **Let Chains** (`if ... && let ... && let ...`):
Fungsi `fn ekstrak_diskon(kupon: Option<&str>, member: bool) -> Option<u8>` hanya mengembalikan `Some(angka)` jika:
1. `member == true`
2. `kupon` berisi `Some(teks)` dengan awalan `"HEMAT-"` (`strip_prefix("HEMAT-")`)
3. Bagian angka setelah `"HEMAT-"` berhasil di-parse menjadi `u8` dan nilainya `<= 50`.

<details><summary>💡 Petunjuk</summary>

Gabungkan keempat syarat itu dalam satu ekspresi `if member && let Some(teks) = kupon && let Some(kode) = teks.strip_prefix("HEMAT-") && let Ok(persen) = kode.parse::<u8>() && persen <= 50`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
fn ekstrak_diskon(kupon: Option<&str>, member: bool) -> Option<u8> {
    if member
        && let Some(teks) = kupon
        && let Some(kode) = teks.strip_prefix("HEMAT-")
        && let Ok(persen) = kode.parse::<u8>()
        && persen <= 50
    {
        Some(persen)
    } else {
        None
    }
}

fn main() {
    assert_eq!(ekstrak_diskon(Some("HEMAT-25"), true), Some(25));
    assert_eq!(ekstrak_diskon(Some("HEMAT-80"), true), None);
    assert_eq!(ekstrak_diskon(Some("HEMAT-25"), false), None);
    println!("Semua kasus Let Chains lolos!");
}
```
</details>

---

## Soal 3 (`🟡 Menengah`) — Tagged Pointer Aman Miri via *Strict Provenance*

Buat fungsi `fn baca_dengan_tag(nilai: &u64, tag_dua_bit: usize) -> (usize, u64)` yang:
1. Mengambil `ptr: *const u64 = nilai`.
2. Menyematkan 2-bit tag (`tag_dua_bit & 0b11`) ke bit terbawah pointer menggunakan `ptr.with_addr(ptr.addr() | (tag_dua_bit & 0b11))`.
3. Mengekstrak kembali tag-nya lewat `.addr() & 0b11` dan memulihkan pointer lewat `.with_addr(... & !0b11)` untuk membaca nilai `u64` secara `unsafe` tanpa menghilangkan provenance!

<details><summary>💡 Petunjuk</summary>

Karena `u64` memiliki alignment 8 byte, 3 bit terendah alamatnya selalu `0` sehingga 2 bit terendah aman dipakai sebagai *metadata tag*!

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
fn baca_dengan_tag(nilai: &u64, tag_dua_bit: usize) -> (usize, u64) {
    let ptr: *const u64 = nilai;
    let tagged = ptr.with_addr(ptr.addr() | (tag_dua_bit & 0b11));

    let tag = tagged.addr() & 0b11;
    let clean_ptr = tagged.with_addr(tagged.addr() & !0b11);
    // SAFETY: `clean_ptr` tetap membawa provenance dari `nilai` dan alamatnya sudah bersih kembali
    let val = unsafe { *clean_ptr };
    (tag, val)
}

fn main() {
    let angka = 9876_u64;
    let (tag, terbaca) = baca_dengan_tag(&angka, 3);
    println!("Tag: {}, Nilai: {}", tag, terbaca);
    assert_eq!((tag, terbaca), (3, 9876));
}
```
</details>

---

## Soal 4 (`🟢 Mudah`) — Workspace Inheritance di `Cargo.toml`

Tuliskan konfigurasi `Cargo.toml` root workspace dan `crates/core/Cargo.toml` yang mewarisi `version`, `edition`, serta dependensi `anyhow = "1.0"` dari root workspace.

<details><summary>💡 Petunjuk</summary>

Gunakan `.workspace = true` di `crates/core/Cargo.toml` setelah mendefinisikan `[workspace.package]` dan `[workspace.dependencies]` di root.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

Root `Cargo.toml`:
```toml
[workspace]
resolver = "2"
members = ["crates/core"]

[workspace.package]
version = "0.2.0"
edition = "2024"

[workspace.dependencies]
anyhow = "1.0"
```

`crates/core/Cargo.toml`:
```toml
[package]
name = "core"
version.workspace = true
edition.workspace = true

[dependencies]
anyhow.workspace = true
```
</details>

---

## Soal 5 (`🟢 Mudah`) — Menentukan Alat Plugin, Governance, & AI Rust

Cocokkan 4 skenario berikut dengan tool/crate yang tepat:
1. Memuat file plugin `.so` / `.dll` saat aplikasi sudah berjalan.
2. Mengecek di CI apakah perubahan kode merusak SemVer (*breaking API change*).
3. Menjalankan model neural network Hugging Face secara lokal murni Rust.
4. Menyimpan dan mencari jutaan *vector embedding* dengan client Rust resmi.

<details><summary>💡 Petunjuk</summary>

Pilih dari daftar teknologi Bab 38: `libloading`, `cargo-semver-checks`, `candle`, `qdrant-client`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

1. Dynamic plugin loading `.so`/`.dll` -> **`libloading`** (dengan `crate-type = ["cdylib"]` di plugin)
2. Pemeriksaan *breaking change* SemVer -> **`cargo-semver-checks`**
3. Inferensi model ML/LLM murni Rust -> **`candle`**
4. Client Vector Database -> **`qdrant-client`**

</details>

---

<div align="center">

⬅️ [Kembali ke Materi Bab 38](./materi.md) · [🏠 Daftar Isi](../README.md)

</div>
