[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 40](./materi.md)

# 📝 Soal Latihan Bab 40: Klinik Error Compiler, *Split Borrowing*, & Struktur Rekursif

**Daftar Progres:**
- [ ] Soal 1 — Memperbaiki Error `E0507` pada `&Option<String>` Tanpa `.clone()` (`🟢 Mudah`)
- [ ] Soal 2 — Memperbaiki Error `E0502` di Struct dengan *Split Borrowing* (`🟡 Menengah`)
- [ ] Soal 3 — Memperbaiki Error `E0716` (*Temporary Value Dropped*) (`🟢 Mudah`)
- [ ] Soal 4 — Menghitung Tinggi Maksimum Binary Tree (`Option<Box<Node>>`) (`🟡 Menengah`)
- [ ] Soal 5 — Menelusuri Tetangga di Graph Berbasis Indeks `Vec` (*Index Arena*) (`🟡 Menengah`)

---

## Soal 1 (`🟢 Mudah`) — Perbaiki Error `E0507` Tanpa `.clone()`

Kode berikut memicu `E0507` (*cannot move out of a shared reference*):
```rust,compile_fail
fn ambil_kota_atau_default(kota: &Option<String>) -> &str {
    match kota {
        Some(k) => &k, // Jika menggunakan .unwrap_or(...) pada String mentah akan error!
        None => "Jakarta",
    }
}
```
Tulis ulang `fn ambil_kota_atau_default(kota: &Option<String>) -> &str` secara ringkas memakai `.as_deref()` agar terbebas dari error move dan tanpa alokasi `.clone()`.

<details><summary>💡 Petunjuk</summary>

`kota.as_deref().unwrap_or("Jakarta")` mengubah `&Option<String>` menjadi `Option<&str>`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
fn ambil_kota_atau_default(kota: &Option<String>) -> &str {
    kota.as_deref().unwrap_or("Jakarta")
}

fn main() {
    let k1 = Some(String::from("Surabaya"));
    let k2: Option<String> = None;

    assert_eq!(ambil_kota_atau_default(&k1), "Surabaya");
    assert_eq!(ambil_kota_atau_default(&k2), "Jakarta");
    println!("Hasil: {} & {}", ambil_kota_atau_default(&k1), ambil_kota_atau_default(&k2));
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Perbaiki `E0502` dengan *Split Borrowing* Sub-Struct

Perhatikan `struct Keranjang { pemilik: String, total_harga: u64 }`. Jika method `proses(&mut self)` meminjam `let nama = &self.pemilik;` lalu memanggil `self.tambah_ongkir(15_000)` (`&mut self`), program gagal compile dengan `E0502`.

Pisahkan `total_harga` ke dalam helper atau sub-struct `struct Tagihan { total: u64 }` sehingga di dalam `fn proses(&mut self)` kamu dapat memegang `let nama = &self.pemilik;` sekaligus memanggil `self.tagihan.tambah(15_000)`!

<details><summary>💡 Petunjuk</summary>

Karena `self.pemilik` dan `self.tagihan` adalah dua field yang berbeda di dalam `Keranjang`, borrow checker mengizinkan `&self.pemilik` dan `&mut self.tagihan` hidup bersamaan!

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
struct Tagihan {
    total: u64,
}

impl Tagihan {
    fn tambah(&mut self, biaya: u64) {
        self.total += biaya;
    }
}

struct Keranjang {
    pemilik: String,
    tagihan: Tagihan,
}

impl Keranjang {
    fn proses(&mut self) {
        let nama = &self.pemilik;       // Meminjam hanya field `pemilik` (&)
        self.tagihan.tambah(15_000);    // Meminjam hanya field `tagihan` (&mut) -> SAH!
        println!("Keranjang milik {}: total Rp{}", nama, self.tagihan.total);
    }
}

fn main() {
    let mut k = Keranjang {
        pemilik: String::from("Andi"),
        tagihan: Tagihan { total: 100_000 },
    };
    k.proses();
}
```
</details>

---

## Soal 3 (`🟢 Mudah`) — Atasi `E0716` (*Temporary Value Dropped While Borrowed*)

Perbaiki cuplikan berikut agar tidak mengalami error `E0716`:
```rust,compile_fail
fn main() {
    let pertama = format!("Rust-{}", 2026).split('-').next().unwrap();
    println!("{}", pertama);
}
```

<details><summary>💡 Petunjuk</summary>

Simpan hasil `format!(...)` ke dalam variabel `let teks = format!("Rust-{}", 2026);` terlebih dahulu sebelum mengambil slice `.split('-').next()`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
fn main() {
    let teks = format!("Rust-{}", 2026);
    let pertama = teks.split('-').next().unwrap();
    println!("Bagian pertama: {}", pertama);
}
```
</details>

---

## Soal 4 (`🟡 Menengah`) — Kedalaman Maksimum Binary Tree (`Box<TreeNode>`)

Gunakan struct rekursif:
```rust,ignore
struct Node {
    val: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}
```
Buat fungsi `fn kedalaman(root: &Option<Box<Node>>) -> usize` yang menghitung tinggi maksimum tree (`0` jika `None`, dan `1 + kedalaman(left).max(kedalaman(right))` jika `Some`). Uji pada tree setinggi 3 level!

<details><summary>💡 Petunjuk</summary>

Gunakan rekursi `match root { None => 0, Some(n) => 1 + kedalaman(&n.left).max(kedalaman(&n.right)) }`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
struct Node {
    _val: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

fn leaf(val: i32) -> Option<Box<Node>> {
    Some(Box::new(Node {
        _val: val,
        left: None,
        right: None,
    }))
}

fn kedalaman(root: &Option<Box<Node>>) -> usize {
    match root {
        None => 0,
        Some(n) => 1 + kedalaman(&n.left).max(kedalaman(&n.right)),
    }
}

fn main() {
    let root = Some(Box::new(Node {
        _val: 1,
        left: Some(Box::new(Node {
            _val: 2,
            left: leaf(4),
            right: None,
        })),
        right: leaf(3),
    }));

    println!("Kedalaman tree: {}", kedalaman(&root));
    assert_eq!(kedalaman(&root), 3);
}
```
</details>

---

## Soal 5 (`🟡 Menengah`) — Hitung Derajat Keluar (*Out-Degree*) di Graph Index Arena

Gunakan `Vec<Vec<usize>>` sebagai *adjacency list* berbasis indeks (tanpa `Rc<RefCell>`). Buat graph berarah 3 node (`0 -> 1`, `0 -> 2`, `1 -> 2`, `2 -> 0`), lalu buat fungsi `fn tetangga_dari(adj: &[Vec<usize>], node: usize) -> &[usize]` dan cetak tetangga dari node `0` serta `2`.

<details><summary>💡 Petunjuk</summary>

Cukup kembalikan `&adj[node]` (atau `.get(node).map(Vec::as_slice).unwrap_or(&[])` agar aman terhadap indeks tidak valid!).

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

```rust
fn tetangga_dari(adj: &[Vec<usize>], node: usize) -> &[usize] {
    adj.get(node).map(Vec::as_slice).unwrap_or(&[])
}

fn main() {
    let mut adj = vec![Vec::new(); 3];
    adj[0].extend([1, 2]);
    adj[1].push(2);
    adj[2].push(0); // Siklus aman tanpa Rc/RefCell!

    println!("Tetangga node 0: {:?}", tetangga_dari(&adj, 0));
    println!("Tetangga node 2: {:?}", tetangga_dari(&adj, 2));
}
```
</details>

---

<div align="center">

⬅️ [Kembali ke Materi Bab 40](./materi.md) · [🏠 Daftar Isi](../README.md)

</div>
