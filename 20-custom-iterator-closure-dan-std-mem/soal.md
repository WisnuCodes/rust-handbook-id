[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 20](./materi.md) · [➡️ Materi Bab 21](../21-lifetime-lanjutan-dan-trait-eq-ord-hash-borrow/materi.md)

# 📝 Soal Latihan Bab 20: Custom `Iterator`, Closure, & `std::mem`

**Daftar Progres:**
- [ ] Soal 1 — Iterator Deret Fibonacci (`🟡 Menengah`)
- [ ] Soal 2 — Factory Closure dengan `impl Fn` (`🟢 Mudah–Menengah`)
- [ ] Soal 3 — Mengambil Ownership dari `&mut self` dengan `std::mem::take` (`🟡 Menengah`)
- [ ] Soal 4 — Implementasi `IntoIterator` untuk Struct Riwayat (`🟡 Menengah–Susah`)

---

## Soal 1 (`🟡 Menengah`) — Iterator Deret Fibonacci

Buat `struct Fibonacci { a: u64, b: u64 }` dengan `Fibonacci::baru()` (`a = 0, b = 1`) dan implementasikan `Iterator<Item = u64>` yang menghasilkan deret `0, 1, 1, 2, 3, 5, 8, ...`. Cetak 10 angka pertama memakai `.take(10)`.

<details><summary>💡 Petunjuk</summary>

Di dalam `next(&mut self)`, simpan `let hasil = self.a;`, hitung `let berikutnya = self.a + self.b;`, geser `self.a = self.b; self.b = berikutnya;`, lalu kembalikan `Some(hasil)`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
struct Fibonacci {
    a: u64,
    b: u64,
}

impl Fibonacci {
    fn baru() -> Self {
        Self { a: 0, b: 1 }
    }
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        let hasil = self.a;
        let berikutnya = self.a + self.b;
        self.a = self.b;
        self.b = berikutnya;
        Some(hasil)
    }
}

fn main() {
    let sepuluh: Vec<u64> = Fibonacci::baru().take(10).collect();
    println!("10 Fibonacci pertama: {:?}", sepuluh);
}
```
</details>

---

## Soal 2 (`🟢 Mudah–Menengah`) — Factory Closure Diskon

Buat fungsi `buat_penghitung_diskon(persen: f64) -> impl Fn(f64) -> f64` yang mengembalikan closure untuk menghitung harga setelah dipotong `persen`%.

<details><summary>💡 Petunjuk</summary>

Gunakan `move |harga| harga * (1.0 - persen / 100.0)` agar `persen` berpindah kepemilikan ke closure.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
fn buat_penghitung_diskon(persen: f64) -> impl Fn(f64) -> f64 {
    move |harga| harga * (1.0 - persen / 100.0)
}

fn main() {
    let diskon_20 = buat_penghitung_diskon(20.0);
    println!("100rb -> Rp{:.0}", diskon_20(100_000.0));
    println!("250rb -> Rp{:.0}", diskon_20(250_000.0));
}
```
</details>

---

## Soal 3 (`🟡 Menengah`) — State Transition Tanpa Clone dengan `std::mem::replace`

Diberikan `enum Status { Menunggu(String), Selesai(String) }`. Buat method `selesaikan(&mut self)` yang mengubah `Status::Menunggu(tugas)` menjadi `Status::Selesai(tugas)` **tanpa `.clone()`**.

<details><summary>💡 Petunjuk</summary>

Gunakan `std::mem::replace(self, Status::Selesai(String::new()))` untuk mengambil `self` lama sementara, lalu `match` untuk memindahkan `tugas`!

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
use std::mem;

#[derive(Debug)]
enum Status {
    Menunggu(String),
    Selesai(String),
}

impl Status {
    fn selesaikan(&mut self) {
        let lama = mem::replace(self, Status::Selesai(String::new()));
        let (Status::Menunggu(tugas) | Status::Selesai(tugas)) = lama;
        *self = Status::Selesai(tugas);
    }
}

fn main() {
    let mut st = Status::Menunggu(String::from("Kirim laporan"));
    println!("Sebelum: {:?}", st);
    st.selesaikan();
    println!("Sesudah: {:?}", st);
}
```
</details>

---

## Soal 4 (`🟡 Menengah–Susah`) — `IntoIterator` & `FromIterator`

Buat `struct DaftarTag(Vec<String>)` yang mengimplementasikan `FromIterator<String>` dan `IntoIterator` sehingga bisa dibangun dari `.collect()` dan di-loop dengan `for tag in daftar`.

<details><summary>💡 Petunjuk</summary>

Untuk `IntoIterator`, atur `type Item = String;` dan `type IntoIter = std::vec::IntoIter<String>;`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
#[derive(Debug)]
struct DaftarTag(Vec<String>);

impl FromIterator<String> for DaftarTag {
    fn from_iter<T: IntoIterator<Item = String>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl IntoIterator for DaftarTag {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

fn main() {
    let daftar: DaftarTag = ["rust", "backend", "cli"]
        .into_iter()
        .map(String::from)
        .collect();

    for tag in daftar {
        println!("#{tag}");
    }
}
```
</details>
