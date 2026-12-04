[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 28](./materi.md)

# 📝 Soal Latihan Bab 28: FFI ABI `#[repr(C)]`, Profile Rilis & Keamanan

**Daftar Progres:**
- [ ] Soal 1 — Struct dan Fungsi ABI-Safe (`#[repr(C)]` + `extern "C"`) (`🟢 Mudah–Menengah`)
- [ ] Soal 2 — Menyusun Konfigurasi `[profile.release]` & Checklist Produksi (`🟢 Mudah`)

---

## Soal 1 (`🟢 Mudah–Menengah`) — Fungsi Penjumlahan Vektor ABI `extern "C"`

Buat `#[repr(C)] struct VektorC { x: i32, y: i32 }` dan fungsi `#[unsafe(no_mangle)] pub extern "C" fn tambah_vektor(a: VektorC, b: VektorC) -> VektorC`. Panggil fungsi tersebut di `main()` untuk menguji hasilnya.

<details><summary>💡 Petunjuk</summary>

Pastikan struct memakai `#[repr(C)]` agar tata letak field-nya sesuai standar C ABI.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct VektorC {
    pub x: i32,
    pub y: i32,
}

#[unsafe(no_mangle)]
pub extern "C" fn tambah_vektor(a: VektorC, b: VektorC) -> VektorC {
    VektorC {
        x: a.x + b.x,
        y: a.y + b.y,
    }
}

fn main() {
    let v1 = VektorC { x: 3, y: 7 };
    let v2 = VektorC { x: -1, y: 5 };
    let hasil = tambah_vektor(v1, v2);
    println!("Hasil tambah_vektor: {:?}", hasil); // VektorC { x: 2, y: 12 }
}
```
</details>

---

## Soal 2 (`🟢 Mudah`) — Audit & Konfigurasi Produksi `Cargo.toml`

Tuliskan blok konfigurasi `[profile.release]` di `Cargo.toml` yang mengaktifkan LTO (`lto = true`), menghapus simbol debug (`strip = true`), dan memakai `codegen-units = 1`, serta sebutkan 2 perintah Cargo untuk mengecek kualitas kode dan celah keamanan dependensi sebelum rilis.

<details><summary>💡 Petunjuk</summary>

Ingat linter bawaan (`cargo clippy`) dan pemindai RustSec (`cargo audit` / `cargo deny check`).

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```toml
[profile.release]
lto = true
codegen-units = 1
strip = true
```
Perintah wajib sebelum rilis:
1. `cargo clippy --all-targets` (cek kualitas & potensi bug kode)
2. `cargo test` (pastikan semua unit, integration, & doc test lulus)
3. `cargo audit` / `cargo deny check` (cek kerentanan CVE & kepatuhan lisensi dependensi di `Cargo.lock`)
</details>
