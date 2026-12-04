[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 03](./materi.md) · [➡️ Materi Bab 04](../04-error-handling-generics-dan-trait/materi.md)

# 📝 Soal Latihan Bab 03: Koleksi, Closure, dan Iterator

> [!TIP]
> Selesaikan semua soal ini **memanfaatkan method Iterator** (`.iter()`, `.find()`, `.filter()`, `.map()`, `.fold()`, `.partition()`, `HashMap`, `HashSet`, dll.) dan sebisa mungkin hindari `for` loop manual kecuali saat membangun `HashMap`.

**Daftar Progres:**
- [ ] Soal 1 — Mencari & Menyaring User (`🟢 Mudah–Menengah`)
- [ ] Soal 2 — Penghitung Frekuensi Kata (`🟡 Menengah`)
- [ ] Soal 3 — Parse & Total Keranjang Belanja (`🟡 Menengah`)
- [ ] Soal 4 — Papan Peringkat Pemain Per Tim (`🟡 Menengah+`)
- [ ] Soal 5 — Hapus Duplikat Menjaga Urutan & `partition` (`🔴 Menengah–Susah`)

---

## Soal 1 (`🟢 Mudah–Menengah`) — Mencari & Menyaring User (`find`, `filter`, `any`)

Gunakan struct berikut:
```rust
#[derive(Debug, Clone)]
struct User {
    id: u32,
    nama: String,
    umur: u8,
    aktif: bool,
}
```
Diberikan `users: Vec<User>`:
1. Cari user pertama dengan `id == 3` menggunakan `.find()`.
2. Ambil `Vec<String>` nama user yang `aktif == true` dan `umur >= 18` menggunakan `.filter()` + `.map()`.
3. Cek apakah ada user yang berumur `< 18` menggunakan `.any()`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Di dalam `.filter(|u| ...)`, `u` bertipe `&&User`, dan Rust otomatis melakukan dereference saat kamu mengakses `u.aktif` atau `u.umur`. Untuk mengubah `&String` menjadi `String` di `.map()`, pakai `u.nama.clone()`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
#[derive(Debug, Clone)]
struct User {
    id: u32,
    nama: String,
    umur: u8,
    aktif: bool,
}

fn main() {
    let users = vec![
        User { id: 1, nama: "Ani".into(), umur: 22, aktif: true },
        User { id: 2, nama: "Budi".into(), umur: 16, aktif: true },
        User { id: 3, nama: "Citra".into(), umur: 28, aktif: false },
        User { id: 4, nama: "Dedi".into(), umur: 30, aktif: true },
    ];

    let user_3 = users.iter().find(|u| u.id == 3);
    println!("User 3: {:?}", user_3);

    let dewasa_aktif: Vec<String> = users
        .iter()
        .filter(|u| u.aktif && u.umur >= 18)
        .map(|u| u.nama.clone())
        .collect();
    println!("Dewasa aktif: {:?}", dewasa_aktif); // ["Ani", "Dedi"]

    let ada_anak = users.iter().any(|u| u.umur < 18);
    println!("Ada di bawah umur? {ada_anak}"); // true
}
```

</details>

---

## Soal 2 (`🟡 Menengah`) — Penghitung Frekuensi Kata (`HashMap::entry`)

Buat fungsi `hitung_kata(teks: &str) -> HashMap<String, usize>` yang menghitung kemunculan setiap kata (tidak membedakan huruf besar/kecil, abaikan tanda baca seperti `,`, `.`, `!`).
- **Contoh Input:** `"Rust itu cepat, rust itu aman. Belajar RUST!"`
- **Ekspektasi:** `"rust" -> 3`, `"itu" -> 2`, `"cepat" -> 1`, `"aman" -> 1`, `"belajar" -> 1`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Pecah kata dengan `teks.split_whitespace()`, bersihkan tanda baca di pinggir kata menggunakan `.trim_matches(|c: char| !c.is_alphanumeric())`, ubah ke `.to_lowercase()`, lalu hitung dengan `*frekuensi.entry(bersih).or_insert(0) += 1`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::collections::HashMap;

fn hitung_kata(teks: &str) -> HashMap<String, usize> {
    let mut frekuensi = HashMap::new();

    for kata in teks.split_whitespace() {
        let bersih = kata
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();

        if !bersih.is_empty() {
            *frekuensi.entry(bersih).or_insert(0) += 1;
        }
    }

    frekuensi
}

fn main() {
    let hasil = hitung_kata("Rust itu cepat, rust itu aman. Belajar RUST!");
    println!("{:?}", hasil);
}
```

</details>

---

## Soal 3 (`🟡 Menengah`) — Parse & Total Keranjang Belanja (`filter_map` + `fold`)

Diberikan daftar transaksi kotor:
`let data = vec!["Buku:50000:2", "Rusak", "Pena:10000:5", "Penghapus:abc:1", "Tas:150000:1"];`

Format valid adalah `"nama:harga:qty"`.
1. Gunakan `.filter_map(...)` untuk mem-parse hanya item yang valid menjadi `(String, u32, u32)`.
2. Gunakan `.fold(...)` untuk menghitung total harga belanja keseluruhan (`harga * qty`).

<details>
<summary>💡 Petunjuk (Hint)</summary>

Di dalam closure `.filter_map(|baris| ...)`, pecah dengan `.split(':').collect::<Vec<_>>()`. Cek panjangnya harus `3`, lalu parse `harga` dan `qty` dengan `.parse::<u32>().ok()?`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
fn main() {
    let data = vec![
        "Buku:50000:2",
        "Rusak",
        "Pena:10000:5",
        "Penghapus:abc:1",
        "Tas:150000:1",
    ];

    let item_valid: Vec<(String, u32, u32)> = data
        .iter()
        .filter_map(|baris| {
            let bagian: Vec<&str> = baris.split(':').collect();
            if bagian.len() != 3 {
                return None;
            }
            let harga = bagian[1].parse::<u32>().ok()?;
            let qty = bagian[2].parse::<u32>().ok()?;
            Some((bagian[0].to_string(), harga, qty))
        })
        .collect();

    let total: u32 = item_valid
        .iter()
        .fold(0, |acc, (_, harga, qty)| acc + harga * qty);

    println!("Item valid: {:?}", item_valid);
    println!("Total belanja: Rp{total}"); // 300000
}
```
**Bedah Kode:** Operator `?` di dalam closure `filter_map` membuat baris `"Penghapus:abc:1"` otomatis menghasilkan `None` dan langsung dilewati tanpa `panic!`.

</details>

---

## Soal 4 (`🟡 Menengah+`) — Pengelompokan & Pengurutan Papan Peringkat Pemain

Diberikan `SkorPemain { nama: String, tim: String, poin: u32 }`.
Buat fungsi `papan_peringkat(daftar: &[SkorPemain]) -> HashMap<String, Vec<SkorPemain>>` yang mengelompokkan pemain berdasarkan `tim`, lalu di dalam setiap tim pemain terurut dari **poin tertinggi ke terendah**.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Bangun `HashMap` menggunakan `.entry(pemain.tim.clone()).or_default().push(pemain.clone())`, lalu iterasi `for anggota in grup.values_mut()` dan panggil `anggota.sort_by(|a, b| b.poin.cmp(&a.poin))`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
use std::collections::HashMap;

#[derive(Debug, Clone)]
struct SkorPemain {
    nama: String,
    tim: String,
    poin: u32,
}

fn papan_peringkat(daftar: &[SkorPemain]) -> HashMap<String, Vec<SkorPemain>> {
    let mut grup: HashMap<String, Vec<SkorPemain>> = HashMap::new();

    for pemain in daftar {
        grup.entry(pemain.tim.clone())
            .or_default()
            .push(pemain.clone());
    }

    for anggota in grup.values_mut() {
        anggota.sort_by(|a, b| b.poin.cmp(&a.poin)); // Urut menurun
    }

    grup
}

fn main() {
    let data = vec![
        SkorPemain { nama: "A".into(), tim: "Merah".into(), poin: 120 },
        SkorPemain { nama: "B".into(), tim: "Biru".into(), poin: 200 },
        SkorPemain { nama: "C".into(), tim: "Merah".into(), poin: 350 },
        SkorPemain { nama: "D".into(), tim: "Biru".into(), poin: 90 },
    ];

    println!("{:#?}", papan_peringkat(&data));
}
```

</details>

---

## Soal 5 (`🔴 Menengah–Susah`) — Hapus Duplikat Menjaga Urutan & `partition`

Diberikan `[10, 22, 10, 35, 22, 40, 5]`:
1. Pisahkan angka menjadi `(genap, ganjil)` menggunakan `.partition()`.
2. Hilangkan duplikat dari masing-masing vector dengan tetap **mempertahankan urutan kemunculan pertama** menggunakan `HashSet`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Buat `let mut terlihat = HashSet::new();`, lalu saring dengan `.into_iter().filter(|x| terlihat.insert(*x)).collect()`. Ingat: `HashSet::insert` mengembalikan `true` hanya jika elemen tersebut baru pertama kali dimasukkan!

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

```rust
use std::collections::HashSet;

fn unik_jaga_urutan(data: Vec<i32>) -> Vec<i32> {
    let mut terlihat = HashSet::new();
    data.into_iter()
        .filter(|x| terlihat.insert(*x))
        .collect()
}

fn main() {
    let angka = vec![10, 22, 10, 35, 22, 40, 5];

    let (genap, ganjil): (Vec<i32>, Vec<i32>) = angka
        .into_iter()
        .partition(|x| x % 2 == 0);

    println!("Genap unik: {:?}", unik_jaga_urutan(genap));   // [10, 22, 40]
    println!("Ganjil unik: {:?}", unik_jaga_urutan(ganjil)); // [35, 5]
}
```

</details>

---

<div align="center">

⬅️ [Materi Bab 03](./materi.md) · ➡️ [Bab 04: Error Handling, Generics & Trait](../04-error-handling-generics-dan-trait/materi.md)

</div>
