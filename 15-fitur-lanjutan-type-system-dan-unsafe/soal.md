[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 15](./materi.md)

# 📝 Soal Latihan Bab 15: Type System Lanjutan, `Cow`, `LazyLock`, & `unsafe`

**Daftar Progres:**
- [ ] Soal 1 — Newtype Pattern `UserId` & `OrderId` (`🟢 Mudah`)
- [ ] Soal 2 — Normalisasi Teks dengan `Cow<'_, str>` (`🟡 Menengah`)
- [ ] Soal 3 — `#[must_use]` & Global `LazyLock` (`🟡 Menengah–Susah`)
- [ ] Soal 4 — Type-State Pattern dengan `PhantomData` (`🔴 Susah`)

---

## Soal 1 (`🟢 Mudah`) — Newtype Pattern `UserId` dan `OrderId`

Buat `struct UserId(u64);` dan `struct OrderId(u64);`, lalu buat fungsi `cari_pesanan(user: UserId, order: OrderId)` agar kedua ID tidak bisa tertukar posisinya saat compile.

<details><summary>💡 Petunjuk</summary>

Turunkan `#[derive(Debug, Copy, Clone, PartialEq)]` di kedua struct.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
#[derive(Debug, Copy, Clone, PartialEq)]
struct UserId(u64);

#[derive(Debug, Copy, Clone, PartialEq)]
struct OrderId(u64);

fn cari_pesanan(user: UserId, order: OrderId) {
    println!("Mencari Order #{} milik User #{}", order.0, user.0);
}

fn main() {
    cari_pesanan(UserId(10), OrderId(999));
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Normalisasi Teks Hemat Memori dengan `Cow<'_, str>`

Buat fungsi `pastikan_tanpa_tab(teks: &str) -> Cow<'_, str>` yang mengganti `'\t'` menjadi `"    "` hanya jika `teks` mengandung tab; jika tidak, kembalikan `Cow::Borrowed(teks)`.

<details><summary>💡 Petunjuk</summary>

Cek `if teks.contains('\t')` untuk memilih antara `Cow::Owned(...)` dan `Cow::Borrowed(...)`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::borrow::Cow;

fn pastikan_tanpa_tab(teks: &str) -> Cow<'_, str> {
    if teks.contains('\t') {
        Cow::Owned(teks.replace('\t', "    "))
    } else {
        Cow::Borrowed(teks)
    }
}

fn main() {
    let a = pastikan_tanpa_tab("bersih");
    let b = pastikan_tanpa_tab("ada\ttab");
    println!("a borrowed? {} -> '{}'", matches!(a, Cow::Borrowed(_)), a);
    println!("b owned? {} -> '{}'", matches!(b, Cow::Owned(_)), b);
}
```
</details>

---

## Soal 3 (`🟡 Menengah–Susah`) — `#[must_use]` & Global `LazyLock`

Buat `static KONFIG_DEFAULT: LazyLock<Vec<&'static str>>` berisi `["rs", "toml", "md"]` dan fungsi `#[must_use] fn apakah_diizinkan(ekstensi: &str) -> bool`.

<details><summary>💡 Petunjuk</summary>

Gunakan `LazyLock::new(|| vec!["rs", "toml", "md"])` dan `KONFIG_DEFAULT.contains(&ekstensi)`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
use std::sync::LazyLock;

static KONFIG_DEFAULT: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
    vec!["rs", "toml", "md"]
});

#[must_use]
fn apakah_diizinkan(ekstensi: &str) -> bool {
    KONFIG_DEFAULT.contains(&ekstensi)
}

fn main() {
    println!("rs diizinkan? {}", apakah_diizinkan("rs"));
    println!("exe diizinkan? {}", apakah_diizinkan("exe"));
}
```
</details>

---

## Soal 4 (`🔴 Susah`) — Type-State Pattern dengan `PhantomData`

Rancang `struct Dokumen<Status>` memakai `PhantomData<Status>` dan marker `Draft` / `Terbit` sehingga `cetak_publik(&self)` **hanya bisa dipanggil** setelah `terbitkan(self)` dijalankan!

<details><summary>💡 Petunjuk</summary>

Pisahkan menjadi dua blok `impl`: `impl Dokumen<Draft>` (punya `baru` & `terbitkan`) dan `impl Dokumen<Terbit>` (punya `cetak_publik`).

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
use std::marker::PhantomData;

struct Draft;
struct Terbit;

struct Dokumen<Status> {
    judul: String,
    _status: PhantomData<Status>,
}

impl Dokumen<Draft> {
    fn baru(judul: &str) -> Self {
        Self { judul: judul.to_string(), _status: PhantomData }
    }

    fn terbitkan(self) -> Dokumen<Terbit> {
        Dokumen { judul: self.judul, _status: PhantomData }
    }
}

impl Dokumen<Terbit> {
    fn cetak_publik(&self) {
        println!("[TERBIT] {}", self.judul);
    }
}

fn main() {
    let draft = Dokumen::baru("Panduan Rust");
    // draft.cetak_publik(); // ❌ Gagal compile sebelum terbit!
    let terbit = draft.terbitkan();
    terbit.cetak_publik();
}
```
</details>

---

<div align="center">

⬅️ [Materi Bab 15](./materi.md) · [🏠 Kembali ke Daftar Isi](../README.md)

</div>
