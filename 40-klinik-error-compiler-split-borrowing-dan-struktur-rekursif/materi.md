[🏠 Daftar Isi](../README.md) · [⬅️ Bab 39](../39-proyek-capstone-backend-produksi/materi.md) · [📝 Latihan Soal Bab 40](./soal.md)

# 🩺 Bab 40: Klinik Error Compiler, *Split Borrowing*, & Struktur Data Rekursif

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Bab ini **membuka seri pendalaman intuisi & pemecahan masalah Rust setelah [Bab 39](../39-proyek-capstone-backend-produksi/materi.md)** (dapat dibaca kapan saja sejak kamu menuntaskan [Bab 02](../02-ownership-borrowing-dan-struct/materi.md)–[Bab 05](../05-lanjutan-lifetime-smart-pointer-async/materi.md)!). Setelah menguasai klinik error & *split borrowing*, lanjutkan ke aturan *Method Resolution* & desain API di [Bab 41](../41-method-resolution-konversi-tipe-dan-api-design/materi.md).
>
> **Fokus Pembahasan:**  
> Salah satu kunci paling penting agar cepat mahir Rust adalah **tidak panik melihat pesan error merah** dari `rustc`, melainkan langsung tahu *mengapa* error itu muncul dan **apa perbaikan idiomatisnya**. Bab ini juga membedah dua rintangan besar pembelajar menengah: *Split Borrowing* dan struktur data Tree/Graph.

---

## 1. Klinik 6 Error Compiler Paling Sering Muncul

| Kode Error | Arti Singkat | Penyebab Umum | Obat Tercepat |
| :--- | :--- | :--- | :--- |
| **`E0382`** | *Use of moved value* | Nilai non-`Copy` (`String`, `Vec`) sudah dipindah kepemilikannya lalu dipakai lagi | Pinjam `&`, `.clone()`, atau `std::mem::take` |
| **`E0507`** | *Cannot move out of `&` / behind shared ref* | Mencoba mengeluarkan kepemilikan field (`self.nama` atau isi `Option<String>`) dari referensi `&T` | Gunakan `.as_ref()`, `.as_deref()`, atau `.clone()` |
| **`E0502`** | *Cannot borrow as mutable because also borrowed as immutable* | Ada `&` dan `&mut` hidup bersamaan atas data/struct yang sama | Perpendek scope `&`, atau pisahkan field (*Split Borrowing*) |
| **`E0597` / `E0716`** | *Does not live long enough* / *Temporary value dropped* | Menyimpan referensi ke nilai sementara yang langsung mati di titik koma `;` | Ikat dulu ke `let` variabel permanen, atau kembalikan owned `String`/`Vec` |
| **`E0308`** | *Mismatched types* | Cabang `if`/`match` mengembalikan tipe beda, atau bingung `&String` vs `&str` | Samakan tipe (misal bungkus enum atau pakai `.as_str()`) |
| **`E0277`** | *The trait bound is not satisfied* | Lupa `#[derive(Debug/Clone)]`, atau memanggil `tokio::spawn` dengan tipe non-`Send` (`Rc`) | Tambahkan derive/bound, atau ganti `Rc` menjadi `Arc` |

### Contoh Nyata: Error `E0507` (`Cannot move out of &Option<String>`) & Perbaikannya

❌ **Kode yang memicu `E0507`** (mencoba mengambil `String` keluar dari `&Option<String>`):
```rust,compile_fail
fn sambut(nama: &Option<String>) {
    match nama {
        Some(n) => println!("Halo, {}!", n), // Jika `n` berjenis `String` lalu dipindahkan: ERROR E0507!
        None => println!("Anonim"),
    }
}
```
*(Lebih tepatnya saat menulis `let teks: String = opt_ref.unwrap();` atau memindahkan `String` keluar dari `&User { nama }`).*

✅ **Obat idiomatis:** pakai `.as_deref()` (untuk `&Option<String>` ➔ `Option<&str>`) atau `.as_ref()`:

```rust
struct Profil {
    bio: Option<String>,
}

fn ringkas_bio(profil: &Profil) -> &str {
    // `as_deref()` mengubah `&Option<String>` menjadi `Option<&str>` tanpa memindahkan `String`!
    profil.bio.as_deref().unwrap_or("Belum ada bio")
}

fn main() {
    let p = Profil {
        bio: Some(String::from("Suka Rust!")),
    };
    println!("Bio: {}", ringkas_bio(&p));
}
```

### Contoh `E0716` (*Temporary Value Dropped While Borrowed*)

❌ **Kode yang error `E0716`:**
```rust,compile_fail
fn main() {
    let potongan = String::from("  halo  ").trim(); // String sementara langsung di-drop di `;`!
    println!("{}", potongan);
}
```

✅ **Obat idiomatis:** simpan dulu `String`-nya di variabel `let` agar lifetime-nya cukup panjang:

```rust
fn main() {
    let teks = String::from("  halo  ");
    let potongan = teks.trim();
    println!("Bersih: '{}'", potongan);
}
```

---

## 2. *Split Borrowing* (*Disjoint Field Borrowing*) di dalam Struct

Ini salah satu momen paling sering membuat pemula bingung: **mengapa memanggil `self.method_lain(&self.field)` gagal compile, padahal field-nya berbeda?**

❌ **Kenapa gagal (`E0502`):** saat memanggil `self.ubah_skor(...)` dengan `&mut self`, Rust menganggap **seluruh `self`** dipinjam mutable — termasuk `self.bonus`! Akibatnya `self.ubah_skor(self.bonus)` bisa ditolak bila ada referensi ke field lain. Lebih parah lagi jika kamu memanggil method `&mut self` lain sembari memegang referensi `&self.nama`:

```rust,compile_fail
struct Pemain {
    nama: String,
    skor: u32,
}

impl Pemain {
    fn tambah(&mut self, poin: u32) {
        self.skor += poin;
    }

    fn aksi(&mut self) {
        let ref_nama = &self.nama; // Meminjam `self` lewat `ref_nama`
        self.tambah(10);           // ERROR E0502: `tambah(&mut self)` mengunci SELURUH `self`!
        println!("{}", ref_nama);
    }
}
```

✅ **Solusi *Split Borrowing*:**
Borrow checker **sangat pintar** jika kita langsung meminjam **field yang berbeda secara terpisah** (atau memecah logika ke fungsi bebas/sub-struct):

```rust
struct Pemain {
    nama: String,
    skor: u32,
}

fn tambah_poin(skor: &mut u32, poin: u32) {
    *skor += poin;
}

impl Pemain {
    fn aksi(&mut self) {
        // Meminjam `self.nama` (&) dan `self.skor` (&mut) secara TERPISAH -> DIINKAN!
        let ref_nama = &self.nama;
        tambah_poin(&mut self.skor, 10);
        println!("Pemain {} kini berskor {}", ref_nama, self.skor);
    }
}

fn main() {
    let mut p = Pemain {
        nama: String::from("Siti"),
        skor: 50,
    };
    p.aksi();
}
```

> [!TIP]
> Jika sebuah struct membesar dan method `&mut self` sering bentrok dengan field lain, **pecah field-field itu ke dalam sub-struct terpisah** (misal `self.statistik.tambah(10)` sambil memegang `&self.nama`). Rust tahu `self.statistik` terpisah dari `self.nama`!

---

## 3. Struktur Data Rekursif (`E0072`), Tree, & Pola Index-Based Arena

Jika kamu menulis struct yang menyimpan dirinya sendiri secara langsung:
```rust,compile_fail
struct Node {
    nilai: i32,
    berikutnya: Option<Node>, // ERROR E0072: ukuran `Node` tak terhingga!
}
```
Compiler menolak karena tidak bisa menghitung ukuran struct yang berisi dirinya sendiri (*infinite recursion*).

### A. Solusi untuk Tree Sederhana: `Option<Box<Node>>`
`Box<T>` selalu berukuran tetap sebesar **1 pointer** (8 byte di 64-bit), sehingga ukuran `Node` bisa dihitung:

```rust
#[derive(Debug)]
struct TreeNode {
    nilai: i32,
    kiri: Option<Box<TreeNode>>,
    kanan: Option<Box<TreeNode>>,
}

fn jumlah_tree(node: &Option<Box<TreeNode>>) -> i32 {
    match node {
        None => 0,
        Some(n) => n.nilai + jumlah_tree(&n.kiri) + jumlah_tree(&n.kanan),
    }
}

fn main() {
    let akar = Some(Box::new(TreeNode {
        nilai: 10,
        kiri: Some(Box::new(TreeNode { nilai: 4, kiri: None, kanan: None })),
        kanan: Some(Box::new(TreeNode { nilai: 6, kiri: None, kanan: None })),
    }));
    println!("Total nilai tree: {}", jumlah_tree(&akar));
}
```

### B. Jebakan Graph / Doubly Linked List & Solusi Terbaik: **Index-Based Arena (`Vec` + `usize`)**
Untuk **Graph** atau **Doubly Linked List** (di mana dua node saling menunjuk), memakai `Rc<RefCell<Node>>` rawan *memory leak* (siklus referensi tidak pernah turun ke 0) dan `borrow_mut()` panic saat runtime.

Di Rust, cara yang paling **aman, cepat (*cache-friendly*), dan bebas siklus leak** adalah menyimpan semua node di satu `Vec<Node>` lalu saling menunjuk memakai **indeks `usize`**!

```rust
struct NodeGraph {
    label: &'static str,
    tetangga: Vec<usize>, // Menyimpan INDEKS node lain, bukan pointer/Rc!
}

struct GraphArena {
    nodes: Vec<NodeGraph>,
}

impl GraphArena {
    fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    fn tambah_node(&mut self, label: &'static str) -> usize {
        let id = self.nodes.len();
        self.nodes.push(NodeGraph {
            label,
            tetangga: Vec::new(),
        });
        id
    }

    fn hubungkan(&mut self, dari: usize, ke: usize) {
        self.nodes[dari].tetangga.push(ke);
    }
}

fn main() {
    let mut g = GraphArena::new();
    let jakarta = g.tambah_node("Jakarta");
    let bandung = g.tambah_node("Bandung");

    // Siklus dua arah (Jakarta <-> Bandung) AMAN 100% tanpa memory leak atau RefCell!
    g.hubungkan(jakarta, bandung);
    g.hubungkan(bandung, jakarta);

    for &t in &g.nodes[jakarta].tetangga {
        println!("Dari Jakarta terhubung ke: {}", g.nodes[t].label);
    }
}
```

---

<div align="center">

⬅️ [Bab 39: Proyek Capstone Backend Produksi](../39-proyek-capstone-backend-produksi/materi.md) · [📝 Kerjakan Soal Bab 40](./soal.md) · [Bab 41: Method Resolution, Konversi Tipe & API Design ➡️](../41-method-resolution-konversi-tipe-dan-api-design/materi.md)

</div>
