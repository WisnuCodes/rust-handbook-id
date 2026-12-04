[🏠 Daftar Isi](../README.md) · [⬅️ Bab 12: Bank Soal](../12-bank-soal-komprehensif/level-1-mudah.md) · [📝 Latihan Soal Bab 13](./soal.md)

# 🟡 Bab 13: Referensi Lengkap Semua Struktur Data & Method Koleksi (`std::collections`)

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan jalur setelah evaluasi [Bab 12](../12-bank-soal-komprehensif/level-1-mudah.md)** dengan memperdalam pengenalan `Vec`/`HashMap`/`HashSet` dari [Bab 03](../03-koleksi-closure-dan-iterator/materi.md). Kamu akan menguasai *seluruh* struktur data standar (`VecDeque`, `BTreeMap`, `BTreeSet`, `BinaryHeap`) dan kompleksitasnya sebelum mendalami trait-trait standar `std` di [Bab 14](../14-trait-standar-dan-operator-overloading/materi.md).
>
> **Target Belajar Bab Ini:**
> - Memilih struktur data `std::collections` yang paling tepat & cepat sesuai kebutuhan masalah.
> - Menguasai seluruh method manipulasi `Vec`, `VecDeque`, `HashMap`, `BTreeMap`, `HashSet`, `BTreeSet`, dan `BinaryHeap`.
> - Menggunakan operasi himpunan matematika (`union`, `intersection`, `difference`) dan Priority Queue (*Max-Heap* / *Min-Heap*).

---

## Panduan Memilih Struktur Data di Rust

```mermaid
flowchart TD
    START{"Butuh menyimpan apa?"} -->|"Urutan Elemen"| SEQ{"Sering tambah/hapus di DEPAN?"}
    SEQ -->|"Tidak (hanya di belakang)"| VEC["Vec"]
    SEQ -->|"Ya (Antrean FIFO / Deque)"| VDEQ["VecDeque"]
    START -->|"Pasangan Key-Value"| MAP{"Perlu key terurut otomatis?"}
    MAP -->|"Tidak (butuh O(1) cepat)"| HMAP["HashMap"]
    MAP -->|"Ya (butuh .range())"| BMAP["BTreeMap"]
    START -->|"Himpunan Unik"| SET{"Perlu terurut otomatis?"}
    SET -->|"Tidak"| HSET["HashSet"]
    SET -->|"Ya"| BSET["BTreeSet"]
    START -->|"Selalu ambil nilai terbesar/terkecil"| HEAP["BinaryHeap\n(Priority Queue)"]
```

---

## 1. `Vec<T>` — Daftar Dinamis Berurutan

`Vec<T>` adalah struktur data yang paling sering dipakai di Rust. Elemennya disimpan bersebelahan di Heap (*contiguous memory*), sehingga membaca elemen ke-`i` sangat cepat ($O(1)$) dan ramah CPU *cache*.

**Tips performa penting:**
- Jika kamu sudah tahu kira-kira butuh 1.000 elemen, buat dengan `Vec::with_capacity(1000)` agar `Vec` tidak perlu memindahkan memori berkali-kali saat kapasitasnya penuh.
- Jika urutan tidak penting saat menghapus elemen di tengah, pakai `.swap_remove(idx)` ($O(1)$) daripada `.remove(idx)` ($O(n)$).
- Ingat: `.dedup()` hanya menghapus duplikat yang **bersebelahan**, jadi panggil `.sort()` dulu sebelum `.dedup()` jika ingin semua duplikat hilang!

| Method | Kompleksitas | Penjelasan & Contoh |
| :--- | :---: | :--- |
| `Vec::new()` / `Vec::with_capacity(n)` | $O(1)$ | Membuat vector kosong (kapasitas awal `n` mencegah realokasi berulang) |
| `.push(val)` / `.pop()` | $O(1)$ | Tambah / ambil elemen di akhir (`pop` mengembalikan `Option<T>`) |
| `.insert(idx, val)` / `.remove(idx)` | $O(n)$ | Sisipkan / hapus di indeks tertentu (menggeser elemen setelahnya) |
| `.swap_remove(idx)` | **$O(1)$** | Hapus di `idx` dengan menukar elemen terakhir (tidak menjaga urutan, sangat cepat) |
| `.retain(\|x\| ...)` | $O(n)$ | Pertahankan hanya elemen yang memenuhi kondisi (*filter in-place*) |
| `.drain(range)` | $O(n)$ | Memotong & mengambil iterator elemen dari rentang tertentu (`v.drain(1..3)`) |
| `.dedup()` / `.dedup_by(\|a, b\| ...)` | $O(n)$ | Menghapus duplikat **bersebelahan** (biasanya panggil `.sort()` terlebih dahulu) |
| `.split_off(idx)` | $O(n)$ | Membelah `Vec` pada `idx` dan mengembalikan bagian kanannya |
| `.append(&mut other)` | $O(n)$ | Memindahkan seluruh elemen `other` ke `self` (`other` menjadi kosong) |
| `.extend_from_slice(&slice)` | $O(k)$ | Menyalin semua elemen dari slice ke akhir `Vec` |
| `.truncate(len)` / `.clear()` | $O(n)$ | Memotong panjang jadi `len` / mengosongkan seluruh isi |
| `.resize(new_len, val)` | $O(n)$ | Mengubah panjang menjadi `new_len`, mengisi slot baru dengan `val` |
| `.first()` / `.last()` / `.get(i)` | $O(1)$ | Mengakses elemen dengan aman (`Option<&T>`) |
| `.swap(i, j)` / `.reverse()` | $O(1)$ / $O(n)$ | Menukar 2 elemen / membalik seluruh urutan |

```rust
fn main() {
    let mut v = vec![10, 20, 30, 40, 50];
    v.retain(|&x| x >= 25);         // [30, 40, 50]
    let diambil = v.swap_remove(0); // diambil = 30, v = [50, 40]
    v.sort();                       // [40, 50]
    println!("Diambil: {diambil}, Sisa: {:?}", v);
}
```

---

## 2. `VecDeque<T>` — Antrean Dua Arah (*Queue / Deque*)

Pada `Vec`, menambah/menghapus elemen di depan (`insert(0, x)` / `remove(0)`) itu lambat ($O(n)$) karena seluruh elemen di belakangnya harus digeser! Jika kamu butuh **antrean FIFO** (*First-In, First-Out*) atau sering menambah/menghapus dari depan **dan** belakang (misal BFS, antrean tugas, *sliding buffer*), gunakan **`VecDeque<T>`** (*ring buffer*) yang butuh $O(1)$ di kedua ujungnya.

| Method | Kompleksitas | Kegunaan |
| :--- | :---: | :--- |
| `.push_front(x)` / `.push_back(x)` | $O(1)$ | Tambah elemen di depan / belakang |
| `.pop_front()` / `.pop_back()` | $O(1)$ | Ambil elemen dari depan / belakang (`Option<T>`) |
| `.front()` / `.back()` | $O(1)$ | Intip elemen depan / belakang tanpa menghapus (`Option<&T>`) |
| `.rotate_left(k)` / `.rotate_right(k)` | $O(n)$ | Menggeser elemen secara melingkar sejauh `k` posisi |
| `.make_contiguous()` | $O(n)$ | Merapikan memori internal agar bisa diambil sebagai `&mut [T]` |

```rust
use std::collections::VecDeque;

fn main() {
    let mut antrean = VecDeque::from(["Andi", "Budi"]);
    antrean.push_back("Citra");  // Masuk belakang
    antrean.push_front("VIP");   // Masuk depan

    while let Some(orang) = antrean.pop_front() {
        println!("Dilayani: {orang}");
    }
}
```

---

## 3. `HashMap<K, V>` & `BTreeMap<K, V>` — Peta Key-Value

- **`HashMap<K, V>`**: $O(1)$ rata-rata, urutan acak, key wajib `Eq + Hash`.
- **`BTreeMap<K, V>`**: $O(\log n)$, key **selalu terurut otomatis**, mendukung `.range(..)`, key wajib `Ord`.

| Method | Kegunaan |
| :--- | :--- |
| `.insert(k, v)` | Memasukkan/menimpa nilai (`Option<V>` mengembalikan nilai lama jika ada) |
| `.get(&k)` / `.get_mut(&k)` | Mengambil referensi baca (`Option<&V>`) / ubah (`Option<&mut V>`) |
| `.get_key_value(&k)` | Mengembalikan `Option<(&K, &V)>` |
| `.contains_key(&k)` | Cek keberadaan key (`bool`) |
| `.remove(&k)` / `.remove_entry(&k)` | Hapus dan kembalikan `Option<V>` / `Option<(K, V)>` |
| `.retain(\|k, v\| ...)` | Pertahankan hanya entri yang memenuhi kondisi |
| `.keys()` / `.values()` / `.values_mut()` | Iterator atas semua key atau value |
| `.into_keys()` / `.into_values()` | Mengambil ownership semua key atau value |
| `.entry(k)` | Mengakses `Entry` API (`.or_insert()`, `.or_insert_with()`, `.or_default()`, `.and_modify()`) |

```rust
use std::collections::{BTreeMap, HashMap};

fn main() {
    let mut poin = HashMap::new();
    for nama in ["Ani", "Budi", "Ani"] {
        poin.entry(nama)
            .and_modify(|p| *p += 10)
            .or_insert(10);
    }
    println!("Poin HashMap: {:?}", poin); // Ani: 20, Budi: 10

    let nilai = BTreeMap::from([(10, "Sepuluh"), (5, "Lima"), (20, "Dua Puluh")]);
    for (k, v) in nilai.range(5..=15) {
        println!("Rentang 5..=15 -> {k}: {v}");
    }
}
```

---

## 4. `HashSet<T>` & `BTreeSet<T>` — Operasi Himpunan Matematika

Seperti halnya `HashMap` vs `BTreeMap`:
- **`HashSet<T>`** cepat ($O(1)$ rata-rata), urutan acak.
- **`BTreeSet<T>`** selalu terurut otomatis ($O(\log n)$), mendukung `.range(..)`.

Keduanya menyediakan operasi himpunan matematika yang menghasilkan iterator referensi (`&T`), sehingga kamu bisa menggabungkannya atau mengumpulkannya dengan `.copied().collect()`:

| Method | Arti |
| :--- | :--- |
| `a.union(&b)` | Gabungan elemen A dan B ($A \cup B$) |
| `a.intersection(&b)` | Irisan: elemen yang ada di A **dan** B ($A \cap B$) |
| `a.difference(&b)` | Elemen yang ada di A tapi **tidak** di B ($A \setminus B$) |
| `a.symmetric_difference(&b)` | Elemen yang hanya ada di salah satu ($A \triangle B$) |
| `a.is_subset(&b)` / `a.is_superset(&b)` / `a.is_disjoint(&b)` | Cek himpunan bagian / superhimpunan / saling lepas |

```rust
use std::collections::HashSet;

fn main() {
    let kelas_a = HashSet::from(["Ani", "Budi", "Citra"]);
    let kelas_b = HashSet::from(["Budi", "Deni"]);

    let irisan: Vec<&&str> = kelas_a.intersection(&kelas_b).collect();
    let hanya_a: Vec<&&str> = kelas_a.difference(&kelas_b).collect();
    println!("Ikut keduanya: {:?}, Hanya A: {:?}", irisan, hanya_a);
}
```

---

## 5. `BinaryHeap<T>` — Priority Queue (*Max-Heap* & *Min-Heap*)

Gunakan `BinaryHeap` ketika kamu selalu ingin mengambil elemen dengan **prioritas tertinggi** ($O(\log n)$ push/pop, $O(1)$ intip puncak dengan `.peek()`), tanpa harus mengurutkan ulang seluruh daftar setiap kali data baru masuk (seperti antrean IGD rumah sakit atau algoritma Dijkstra).

`BinaryHeap` secara bawaan adalah **Max-Heap** (nilai terbesar keluar duluan). Untuk **Min-Heap** (nilai terkecil keluar duluan), bungkus elemen menggunakan **`std::cmp::Reverse`**:

```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn main() {
    let mut max_heap = BinaryHeap::from([3, 1, 5, 2]);
    println!("Terbesar: {:?}", max_heap.pop()); // Some(5)

    let mut min_heap = BinaryHeap::new();
    min_heap.push(Reverse(3));
    min_heap.push(Reverse(1));
    min_heap.push(Reverse(5));
    println!("Terkecil: {:?}", min_heap.pop().map(|r| r.0)); // Some(1)
}
```

---

<div align="center">

⬅️ [Bab 12: Bank Soal](../12-bank-soal-komprehensif/level-1-mudah.md) · [📝 Kerjakan Soal Bab 13](./soal.md) · ➡️ [Bab 14: Standard Library Traits & Operator Overloading](../14-trait-standar-dan-operator-overloading/materi.md)

</div>
