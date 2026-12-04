[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 25](./materi.md) · [➡️ Materi Bab 26](../26-unsafe-lanjutan-maybeuninit-unsafecell-dan-miri/materi.md)

# 📝 Soal Latihan Bab 25: `Send`/`Sync`, Sealed Trait, & GATs

**Daftar Progres:**
- [ ] Soal 1 — Menguji Batas `Send` & `Sync` pada Tipe Bawaan (`🟢 Mudah`)
- [ ] Soal 2 — Menerapkan Sealed Trait Pattern untuk `Koneksi` (`🟡 Menengah`)
- [ ] Soal 3 — Lending Iterator dengan GATs (`🔴 Susah`)

---

## Soal 1 (`🟢 Mudah`) — Pemeriksa Compile-Time `Send` dan `Sync`

Buat dua fungsi generik kosong `fn cek_send<T: Send>(_v: &T)` dan `fn cek_sync<T: Sync>(_v: &T)`. Uji apakah `String`, `Arc<i32>`, dan `Cell<i32>` lolos `cek_send` maupun `cek_sync` (beri komentar pada yang gagal compile dan jelaskan alasannya!).

<details><summary>💡 Petunjuk</summary>

`Cell<i32>` bersifat `Send` (boleh pindah kepemilikan ke thread lain), tetapi **bukan `Sync`** karena mutasi lewat `&Cell` tidak atomik!

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
use std::cell::Cell;
use std::sync::Arc;

fn cek_send<T: Send>(_v: &T) {}
fn cek_sync<T: Sync>(_v: &T) {}

fn main() {
    let s = String::from("Rust");
    let a = Arc::new(42);
    let c = Cell::new(10);

    cek_send(&s);
    cek_sync(&s);

    cek_send(&a);
    cek_sync(&a);

    cek_send(&c); // ✅ Cell<i32> adalah Send!
    // cek_sync(&c); // ❌ ERROR compile: Cell<i32> bukan Sync!
    println!("s={s}, a={a}, c={}", c.get());
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Sealed Trait `Enkripsi`

Buat modul `akses` dengan trait publik `Enkripsi` yang hanya boleh diimplementasikan oleh `struct Aes256` dan `struct ChaCha20` menggunakan pola *Sealed Trait*, lalu buat fungsi `label_algoritma<E: Enkripsi>(alg: &E) -> &'static str`.

<details><summary>💡 Petunjuk</summary>

Letakkan `pub trait Sealed {}` di dalam submodul private `mod rahasia`, dan tulis `pub trait Enkripsi: rahasia::Sealed`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
mod akses {
    mod rahasia {
        pub trait Sealed {}
        impl Sealed for super::Aes256 {}
        impl Sealed for super::ChaCha20 {}
    }

    pub trait Enkripsi: rahasia::Sealed {
        fn nama(&self) -> &'static str;
    }

    pub struct Aes256;
    pub struct ChaCha20;

    impl Enkripsi for Aes256 {
        fn nama(&self) -> &'static str { "AES-256-GCM" }
    }

    impl Enkripsi for ChaCha20 {
        fn nama(&self) -> &'static str { "ChaCha20-Poly1305" }
    }
}

fn label_algoritma<E: akses::Enkripsi>(alg: &E) -> &'static str {
    alg.nama()
}

fn main() {
    println!("Algoritma 1: {}", label_algoritma(&akses::Aes256));
    println!("Algoritma 2: {}", label_algoritma(&akses::ChaCha20));
}
```
</details>

---

## Soal 3 (`🔴 Susah`) — GATs untuk Meminjam Slice Berpasangan

Buat trait `PasanganSlice` dengan GAT `type Irisan<'a> where Self: 'a;` dan method `fn ambil_irisan<'a>(&'a self, awal: usize, akhir: usize) -> Self::Irisan<'a>;`. Implementasikan untuk `struct GudangAngka(Vec<i32>)` yang mengembalikan `&'a [i32]`.

<details><summary>💡 Petunjuk</summary>

Gunakan `.get(awal..akhir).unwrap_or(&[])` agar aman dari indeks di luar batas.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
trait PasanganSlice {
    type Irisan<'a> where Self: 'a;
    fn ambil_irisan<'a>(&'a self, awal: usize, akhir: usize) -> Self::Irisan<'a>;
}

struct GudangAngka(Vec<i32>);

impl PasanganSlice for GudangAngka {
    type Irisan<'a> = &'a [i32] where Self: 'a;

    fn ambil_irisan<'a>(&'a self, awal: usize, akhir: usize) -> Self::Irisan<'a> {
        self.0.get(awal..akhir).unwrap_or(&[])
    }
}

fn main() {
    let g = GudangAngka(vec![10, 20, 30, 40, 50]);
    println!("Irisan 1..4: {:?}", g.ambil_irisan(1, 4));
    println!("Irisan invalid: {:?}", g.ambil_irisan(2, 99));
}
```
</details>
