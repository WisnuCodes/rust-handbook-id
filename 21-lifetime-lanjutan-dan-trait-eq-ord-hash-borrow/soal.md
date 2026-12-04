[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 21](./materi.md) · [➡️ Materi Bab 22](../22-networking-web-api-database-dan-logging/materi.md)

# 📝 Soal Latihan Bab 21: Lifetime Lanjutan & `Eq`, `Ord`, `Hash`, `Borrow`

**Daftar Progres:**
- [ ] Soal 1 — Multiple Lifetimes pada Fungsi Pencari (`🟡 Menengah`)
- [ ] Soal 2 — Sorting Struct dengan Nilai `f64` via `Ord` (`🟡 Menengah`)
- [ ] Soal 3 — Lookup `HashMap` Tanpa Alokasi dengan `Borrow<str>` (`🟡 Menengah–Susah`)

---

## Soal 1 (`🟡 Menengah`) — Multiple Lifetimes (`<'a, 'b>`)

Buat fungsi `pilih_jika_cocok<'a, 'b>(teks: &'a str, kata_kunci: &'b str) -> Option<&'a str>` yang mengembalikan `Some(teks)` jika `teks.contains(kata_kunci)`, dan `None` jika tidak. Buktikan di `main()` bahwa `kata_kunci` boleh di-drop sebelum hasil return-nya dipakai!

<details><summary>💡 Petunjuk</summary>

Karena output hanya meminjam `'a` (`Option<&'a str>`), `'b` tidak memengaruhi umur nilai kembalian.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
fn pilih_jika_cocok<'a, 'b>(teks: &'a str, kata_kunci: &'b str) -> Option<&'a str> {
    if teks.contains(kata_kunci) {
        Some(teks)
    } else {
        None
    }
}

fn main() {
    let kalimat = String::from("Belajar Rust sangat seru");
    let hasil;
    {
        let kunci = String::from("Rust");
        hasil = pilih_jika_cocok(&kalimat, &kunci);
    } // `kunci` sudah di-drop di sini, namun `hasil` masih valid!
    println!("Hasil: {:?}", hasil);
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Sorting `Produk` Berdasarkan Harga `f64`

Buat `struct Produk { nama: String, rating: f64 }`. Implementasikan `PartialEq`, `Eq`, `PartialOrd`, dan `Ord` agar `Vec<Produk>` bisa langsung diurutkan dengan `.sort()` berdasarkan `rating` dari tertinggi ke terendah (gunakan `other.rating.total_cmp(&self.rating)`).

<details><summary>💡 Petunjuk</summary>

Gunakan `.then_with(|| self.nama.cmp(&other.nama))` jika rating sama agar konsisten.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::cmp::Ordering;

#[derive(Debug)]
struct Produk {
    nama: String,
    rating: f64,
}

impl PartialEq for Produk {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Produk {}

impl PartialOrd for Produk {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Produk {
    fn cmp(&self, other: &Self) -> Ordering {
        other.rating
            .total_cmp(&self.rating) // Tertinggi lebih dulu
            .then_with(|| self.nama.cmp(&other.nama))
    }
}

fn main() {
    let mut daftar = vec![
        Produk { nama: String::from("Mouse"), rating: 4.5 },
        Produk { nama: String::from("Keyboard"), rating: 4.9 },
        Produk { nama: String::from("Monitor"), rating: 4.7 },
    ];
    daftar.sort();
    for p in &daftar {
        println!("{} (rating: {})", p.nama, p.rating);
    }
}
```
</details>

---

## Soal 3 (`🟡 Menengah–Susah`) — `HashSet<Email>` dengan Lookup `&str` (`Borrow<str>`)

Buat newtype `#[derive(Debug, PartialEq, Eq, Hash)] struct Email(String);` lalu implementasikan `Borrow<str>` agar `HashSet<Email>` bisa dicek langsung dengan `.contains("budi@mail.id")`.

<details><summary>💡 Petunjuk</summary>

`impl std::borrow::Borrow<str> for Email { fn borrow(&self) -> &str { &self.0 } }`

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
use std::borrow::Borrow;
use std::collections::HashSet;

#[derive(Debug, PartialEq, Eq, Hash)]
struct Email(String);

impl Borrow<str> for Email {
    fn borrow(&self) -> &str {
        &self.0
    }
}

fn main() {
    let mut terdaftar = HashSet::new();
    terdaftar.insert(Email(String::from("budi@mail.id")));
    terdaftar.insert(Email(String::from("ani@mail.id")));

    println!("Ada budi? {}", terdaftar.contains("budi@mail.id")); // true, 0 alokasi!
    println!("Ada citra? {}", terdaftar.contains("citra@mail.id")); // false
}
```
</details>
