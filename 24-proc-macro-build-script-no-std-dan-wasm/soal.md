[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 24](./materi.md)

# 📝 Soal Latihan Bab 24: `build.rs`, Proc Macro, `#![no_std]`, & WASM

**Daftar Progres:**
- [ ] Soal 1 — Fungsi Gaya `no_std` (Tanpa Alokasi Heap `Vec`/`String`) (`🟡 Menengah`)
- [ ] Soal 2 — Inspeksi Target Sistem & Env Compile-Time (`🟢 Mudah`)
- [ ] Soal 3 — Merancang Derive Proc-Macro Sederhana (`🔴 Susah`, Proyek Workspace)

---

## Soal 1 (`🟡 Menengah`) — Parser Angka Gaya `no_std` (Tanpa Heap)

Di lingkungan `#![no_std]` tanpa `alloc`, kita tidak boleh memakai `String` maupun `Vec`. Buat fungsi `jumlahkan_digit_ascii(bytes: &[u8]) -> u32` yang menjumlahkan seluruh karakter digit `'0'..='9'` dari potongan byte mentah tanpa alokasi Heap apa pun!
Contoh: `b"a1b2c3"` -> `1 + 2 + 3 = 6`.

<details><summary>💡 Petunjuk</summary>

Loop `for &b in bytes`, cek `if b.is_ascii_digit()`, lalu tambahkan `(b - b'0') as u32`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
fn jumlahkan_digit_ascii(bytes: &[u8]) -> u32 {
    let mut total = 0u32;
    for &b in bytes {
        if b.is_ascii_digit() {
            total += (b - b'0') as u32;
        }
    }
    total
}

fn main() {
    println!("b\"a1b2c3\" -> {}", jumlahkan_digit_ascii(b"a1b2c3")); // 6
    println!("b\"rust2026\" -> {}", jumlahkan_digit_ascii(b"rust2026")); // 10
}
```
</details>

---

## Soal 2 (`🟢 Mudah`) — Kompilasi Kondisional & Info Target (`#[cfg]` + `std::env::consts`)

Buat program yang mencetak OS, arsitektur CPU (`std::env::consts`), serta fungsi `pemisah_path() -> char` yang menggunakan `#[cfg(windows)]` mengembalikan `'\\'` dan `#[cfg(not(windows))]` mengembalikan `'/'`.

<details><summary>💡 Petunjuk</summary>

Definisikan dua versi fungsi `pemisah_path()` dengan atribut `#[cfg(windows)]` dan `#[cfg(not(windows))]`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
#[cfg(windows)]
fn pemisah_path() -> char {
    '\\'
}

#[cfg(not(windows))]
fn pemisah_path() -> char {
    '/'
}

fn main() {
    println!(
        "OS: {} | Arch: {} | Pemisah path: '{}'",
        std::env::consts::OS,
        std::env::consts::ARCH,
        pemisah_path()
    );
}
```
</details>

---

## Soal 3 (`🔴 Susah`) — Tantangan Proyek: Proc-Macro `#[derive(InfoField)]`

Di dalam sebuah **Cargo Workspace** baru (2 crate: `my_macro` dengan `proc-macro = true` dan `app` sebagai binary):
1. `my_macro` menyediakan `#[derive(InfoField)]` yang mengimplementasikan method `fn jumlah_field() -> usize` untuk struct dengan named fields.
2. `app` memasang `#[derive(InfoField)]` pada `struct User { id: u64, nama: String }` dan mencetak `User::jumlah_field()`.

<details><summary>💡 Petunjuk</summary>

Gunakan `syn::Data::Struct(s)` lalu cocokkan `syn::Fields::Named(f)` dan hitung `f.named.len()`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust,ignore
// Di dalam crate `my_macro/src/lib.rs`:
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields};

#[proc_macro_derive(InfoField)]
pub fn derive_info_field(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);
    let nama = &ast.ident;

    let jumlah = match &ast.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(f) => f.named.len(),
            Fields::Unnamed(f) => f.unnamed.len(),
            Fields::Unit => 0,
        },
        _ => panic!("InfoField hanya mendukung struct"),
    };

    quote! {
        impl #nama {
            pub fn jumlah_field() -> usize {
                #jumlah
            }
        }
    }.into()
}
```
</details>
