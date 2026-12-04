[🏠 Daftar Isi](../README.md) · [🟢 Level 1: Mudah](./level-1-mudah.md) · [🟡 Level 2: Menengah](./level-2-menengah.md) · [➡️ Bab 13: Koleksi Lengkap](../13-semua-method-koleksi-dan-struktur-data/materi.md)

# 🔴 Bank Soal Komprehensif — Level 3: Susah

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Halaman ini adalah **lanjutan dari [Bank Soal Level 2: Menengah](./level-2-menengah.md)** sekaligus penutup evaluasi Bab 01–11 (mencakup iterator kustom, algoritma stack, `Rc<RefCell>`, lifetime, & thread dari [Bab 05](../05-lanjutan-lifetime-smart-pointer-async/materi.md)). Setelah tuntas, lanjutkan pendalaman struktur data `std::collections` di [Bab 13](../13-semua-method-koleksi-dan-struktur-data/materi.md).
>
> Kumpulan **6 soal tingkat lanjut** mencakup custom `Iterator`, Generics + Closure, algoritma Stack, `Rc<RefCell<...>>`, Lifetime zero-copy, dan `std::thread::scope`.

**Daftar Progres:**
- [ ] #1 Membuat Custom `Iterator` (Fibonacci)
- [ ] #2 Fungsi `group_by` Generik Reusable
- [ ] #3 Validasi Kurung Seimbang (*Balanced Brackets*)
- [ ] #4 Tree dengan `Rc<RefCell<Node>>`
- [ ] #5 Pipeline Lifetime Zero-Copy
- [ ] #6 Penjumlahan Array Paralel (`thread::scope`)

---

### 1. Membuat Iterator Custom (`Fibonacci`)
Implementasikan trait `std::iter::Iterator` pada `struct Fibonacci` sehingga dapat langsung dirangkai dengan `.take()`, `.filter()`, `.sum()`, dll.

<details><summary>💡 Petunjuk</summary>

Simpan `sekarang: u64` dan `berikutnya: u64`. Di dalam `fn next(&mut self) -> Option<u64>`, pakai `checked_add` agar tidak overflow.

</details>
<details><summary>✅ Kunci Jawaban #1</summary>

```rust
struct Fibonacci {
    sekarang: u64,
    berikutnya: u64,
}

impl Fibonacci {
    fn baru() -> Self {
        Self { sekarang: 0, berikutnya: 1 }
    }
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        let nilai = self.sekarang;
        let baru = self.sekarang.checked_add(self.berikutnya)?;
        self.sekarang = self.berikutnya;
        self.berikutnya = baru;
        Some(nilai)
    }
}

fn main() {
    let delapan: Vec<u64> = Fibonacci::baru().take(8).collect();
    let jumlah_genap: u64 = Fibonacci::baru()
        .take_while(|&x| x < 100)
        .filter(|&x| x % 2 == 0)
        .sum();
    println!("8 pertama: {:?}, Jumlah genap < 100: {jumlah_genap}", delapan);
}
```
</details>

---

### 2. Fungsi `group_by` Generik Reusable
Buat fungsi generik `group_by<T, K, F>(items: Vec<T>, key_fn: F) -> HashMap<K, Vec<T>>` (`K: Eq + Hash`, `F: Fn(&T) -> K`), lalu uji pada daftar kata dan daftar angka.

<details><summary>💡 Petunjuk</summary>

Untuk setiap `item` di `items`, hitung `let key = key_fn(&item);` terlebih dahulu **sebelum** memindahkan `item` ke `map.entry(key).or_default().push(item);`.

</details>
<details><summary>✅ Kunci Jawaban #2</summary>

```rust
use std::collections::HashMap;
use std::hash::Hash;

fn group_by<T, K, F>(items: Vec<T>, key_fn: F) -> HashMap<K, Vec<T>>
where
    K: Eq + Hash,
    F: Fn(&T) -> K,
{
    let mut map: HashMap<K, Vec<T>> = HashMap::new();
    for item in items {
        let key = key_fn(&item);
        map.entry(key).or_default().push(item);
    }
    map
}

fn main() {
    let kata = vec!["rust", "c", "ada", "zig", "haskell", "go"];
    println!("Per panjang: {:?}", group_by(kata, |s| s.len()));

    let angka = vec![1, 2, 3, 4, 5, 6, 7];
    println!("Per mod 3: {:?}", group_by(angka, |&n| n % 3));
}
```
</details>

---

### 3. Validasi Kurung Seimbang (*Balanced Brackets* dengan Stack `Vec`)
Buat fungsi `kurung_seimbang(s: &str) -> bool` untuk memeriksa pasangan `()`, `[]`, `{}` (abaikan karakter selain kurung).

<details><summary>💡 Petunjuk</summary>

Saat bertemu kurung buka `'('`, push kurung tutup pasangannya `')'` ke stack. Saat bertemu kurung tutup, panggil `stack.pop()` dan pastikan nilainya sama persis dengan karakter tersebut. Di akhir, pastikan `stack.is_empty()`.

</details>
<details><summary>✅ Kunci Jawaban #3</summary>

```rust
fn kurung_seimbang(s: &str) -> bool {
    let mut stack = Vec::new();
    for c in s.chars() {
        match c {
            '(' => stack.push(')'),
            '[' => stack.push(']'),
            '{' => stack.push('}'),
            ')' | ']' | '}' => {
                if stack.pop() != Some(c) {
                    return false;
                }
            }
            _ => {}
        }
    }
    stack.is_empty()
}

fn main() {
    println!("{}", kurung_seimbang("{[()]}"));          // true
    println!("{}", kurung_seimbang("{[(])}"));          // false
    println!("{}", kurung_seimbang("((a + b) * [c])")); // true
}
```
</details>

---

### 4. Tree Sederhana dengan `Rc<RefCell<Node>>`
Buat `struct Node { nilai: i32, anak: Vec<Rc<RefCell<Node>>> }`, bangun pohon beranak 2 level, dan hitung jumlah seluruh nilainya secara rekursif.

<details><summary>💡 Petunjuk</summary>

Gunakan `node.borrow_mut().anak.push(...)` untuk menambah anak, dan `node.borrow()` di dalam fungsi rekursif penjumlahan.

</details>
<details><summary>✅ Kunci Jawaban #4</summary>

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Node {
    nilai: i32,
    anak: Vec<Rc<RefCell<Node>>>,
}

impl Node {
    fn baru(nilai: i32) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self { nilai, anak: vec![] }))
    }

    fn jumlah_tree(node: &Rc<RefCell<Self>>) -> i32 {
        let borrowed = node.borrow();
        let sum_anak: i32 = borrowed.anak.iter().map(Self::jumlah_tree).sum();
        borrowed.nilai + sum_anak
    }
}

fn main() {
    let root = Node::baru(1);
    let anak1 = Node::baru(2);
    let anak2 = Node::baru(3);

    anak1.borrow_mut().anak.push(Node::baru(4));
    root.borrow_mut().anak.push(Rc::clone(&anak1));
    root.borrow_mut().anak.push(anak2);

    println!("Total nilai tree: {}", Node::jumlah_tree(&root)); // 10
}
```
</details>

---

### 5. Pipeline Data dengan `Lifetime` Zero-Copy
Buat `struct PasanganTeks<'a, 'b> { kunci: &'a str, nilai: &'b str }` dan fungsi `parse_kv<'a>(baris: &'a str) -> Option<PasanganTeks<'a, 'a>>` tanpa alokasi `String`.

<details><summary>💡 Petunjuk</summary>

Pecah dengan `baris.split_once('=')?` lalu trim masing-masing sisinya.

</details>
<details><summary>✅ Kunci Jawaban #5</summary>

```rust
#[derive(Debug)]
struct PasanganTeks<'a, 'b> {
    kunci: &'a str,
    nilai: &'b str,
}

fn parse_kv<'a>(baris: &'a str) -> Option<PasanganTeks<'a, 'a>> {
    let (k, v) = baris.split_once('=')?;
    Some(PasanganTeks {
        kunci: k.trim(),
        nilai: v.trim(),
    })
}

fn main() {
    let input = String::from("host = localhost");
    println!("{:?}", parse_kv(&input));
}
```
</details>

---

### 6. Penjumlahan Array Paralel Multi-Thread (`std::thread::scope`)
Bagi `Vec<u64>` berisi `1..=10_000` menjadi 4 chunk dan jumlahkan secara paralel tanpa memakai `Arc` menggunakan `std::thread::scope`.

<details><summary>💡 Petunjuk</summary>

Di dalam `thread::scope(|s| { ... })`, gunakan `data.chunks(ukuran_chunk).map(|potongan| s.spawn(move || potongan.iter().sum::<u64>())).collect::<Vec<_>>()`, lalu `.join()` semua handle dan `.sum()`.

</details>
<details><summary>✅ Kunci Jawaban #6</summary>

```rust
use std::thread;

fn main() {
    let data: Vec<u64> = (1..=10_000).collect();
    let ukuran_chunk = data.len() / 4;

    let total: u64 = thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(ukuran_chunk)
            .map(|potongan| s.spawn(move || potongan.iter().sum::<u64>()))
            .collect();

        handles.into_iter().map(|h| h.join().unwrap()).sum()
    });

    println!("Total 1..=10000 = {total}"); // 50005000
}
```
**Bedah Kode:** `std::thread::scope` menjamin semua *scoped thread* selesai sebelum blok `scope` berakhir, sehingga thread boleh langsung meminjam slice `&[u64]` dari `data` tanpa perlu `Arc` atau `.clone()`.
</details>

---

<div align="center">

⬅️ [🟡 Bank Soal Level 2: Menengah](./level-2-menengah.md) · ➡️ [Bab 13: Semua Method Koleksi](../13-semua-method-koleksi-dan-struktur-data/materi.md)

</div>
