[🏠 Daftar Isi](../README.md) · [⬅️ Bab 02](../02-ownership-borrowing-dan-struct/materi.md) · [📝 Latihan Soal Bab 03](./soal.md)

# 🟡 Bab 03: Koleksi, Closure, dan Daftar Lengkap Semua Fungsi Iterator

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini merupakan **lanjutan dari [Bab 02 (Ownership, Borrowing, Struct & Enum)](../02-ownership-borrowing-dan-struct/materi.md)**. Berbekal aturan kepemilikan dan peminjaman (`&T` / `&mut T`), sekarang kamu akan mempelajari cara menyimpan dan memproses kumpulan data secara idiomatis memakai **`Vec`, `HashMap`, `Closure`, dan seluruh fungsi `Iterator`**—yang nantinya dipadukan dengan penanganan error & abstraksi di [Bab 04](../04-error-handling-generics-dan-trait/materi.md).
>
> **Target Belajar Bab Ini:**
> - Menguasai koleksi utama (`Vec`, `HashMap`, `HashSet`) beserta cara kerja `Entry` API.
> - Memahami `Closure` dan perbedaan trait `Fn`, `FnMut`, `FnOnce`.
> - Memahami cara kerja Iterator (*lazy evaluation*) dan **seluruh fungsi Iterator** (*Generator, Adapter, & Consumer*) di `std::iter`.

---

## 1. Koleksi Utama di Rust (`std::collections`)

### A. `Vec<T>` (Vector — Daftar Dinamis)
Berbeda dengan array `[T; N]` yang panjangnya mati dan disimpan di Stack, `Vec<T>` menyimpan elemennya di Heap sehingga panjangnya bisa bertambah atau berkurang kapan saja.

- Pakai `vec![...]` untuk membuat `Vec` dengan nilai awal, atau `Vec::new()` untuk vector kosong.
- Hati-hati saat mengakses indeks: `angka[99]` akan membuat program **panic (crash)** jika di luar batas, sedangkan `angka.get(99)` mengembalikan `Option<&T>` (`Some(&nilai)` atau `None`) yang jauh lebih aman!

```rust
fn main() {
    let mut angka = vec![10, 20, 30];
    angka.push(40);             // Menambah di akhir -> [10, 20, 30, 40]
    let terakhir = angka.pop(); // Mengambil & menghapus elemen terakhir -> Some(40)
    println!("Terakhir: {:?}", terakhir);

    // Akses aman (tidak panic jika index di luar batas):
    println!("{:?}", angka.get(1));   // Some(&20)
    println!("{:?}", angka.get(99));  // None
}
```

### B. `HashMap<K, V>` (Peta Key-Value)
`HashMap` menyimpan pasangan kunci-nilai (*key-value*), seperti `dict` di Python atau `Object`/`Map` di JavaScript.
- Pencarian berdasarkan key sangat cepat rata-rata $O(1)$, namun **urutannya acak** (tidak dijamin urut sesuai urutan masuk).
- Perhatikan pattern **`.entry(key).or_insert(nilai_awal)`**: ini cara idiomatik di Rust untuk menulis *"jika key belum ada, masukkan nilai awal; setelah itu ubah nilainya"*. Method `.or_insert()` mengembalikan `&mut V`, jadi kita pakai tanda `*` (*dereference*) di depan untuk mengubah angka di dalamnya (`*... += 5`).

```rust
use std::collections::HashMap;

fn main() {
    let mut stok: HashMap<String, i32> = HashMap::new();
    stok.insert("Apel".to_string(), 15);
    stok.insert("Jeruk".to_string(), 8);

    // Membaca dengan aman (mengembalikan Option<&V>)
    // .copied() mengubah Option<&i32> menjadi Option<i32>, lalu .unwrap_or(0) memberi nilai default
    let jml_apel = stok.get("Apel").copied().unwrap_or(0); // 15

    // Pattern `.entry()`: jika "Mangga" belum ada masukkan 0, lalu tambah 5
    *stok.entry("Mangga".to_string()).or_insert(0) += 5;
    println!("Apel: {jml_apel}, Semua stok: {:?}", stok);
}
```

### C. `HashSet<T>` (Himpunan Nilai Unik)
`HashSet` mirip `HashMap` tetapi hanya menyimpan *key* tanpa *value*. Cocok untuk menyimpan daftar unik (misal tag, ID yang sudah dikunjungi, atau cek duplikat dengan cepat).

```rust
use std::collections::HashSet;

fn main() {
    let mut tag = HashSet::new();
    tag.insert("rust");
    tag.insert("backend");
    tag.insert("rust"); // Diabaikan karena sudah ada, mengembalikan false

    println!("Ada 'rust'? {}", tag.contains("rust")); // true
}
```

*(Untuk daftar lengkap seluruh method `Vec`, `VecDeque`, `HashMap`, `BTreeMap`, `HashSet`, `BTreeSet`, dan `BinaryHeap`, lihat [Bab 13](../13-semua-method-koleksi-dan-struktur-data/materi.md).)*

---

## 2. Closure (Fungsi Anonim & `Fn` / `FnMut` / `FnOnce`)

**Closure** adalah fungsi tanpa nama yang bisa kamu simpan di variabel atau kirim langsung sebagai argumen ke method seperti `.map()` dan `.filter()`. Kelebihan utama closure dibanding `fn` biasa adalah **closure bisa menangkap (*capture*) variabel dari lingkungan di sekitarnya**.

Parameter closure ditulis di antara dua garis tegak `|param1, param2|`. Jika tubuhnya hanya 1 ekspresi, kurung kurawal `{ ... }` boleh dihilangkan.

```rust
fn main() {
    let kali_dua = |x: i32| x * 2;
    let tambah = |a, b| a + b; // Tipe otomatis ditebak compiler saat pertama kali dipakai!

    let faktor = 3;
    let kali_faktor = |x| x * faktor; // Menangkap `faktor` dari luar secara otomatis
    println!("{} | {} | {}", kali_dua(4), tambah(2, 3), kali_faktor(5)); // 8 | 5 | 15
}
```

### Memahami 3 Trait Closure (`Fn`, `FnMut`, `FnOnce`)
Saat mengirim closure ke sebuah fungsi/thread, Rust membedakan closure berdasarkan **bagaimana ia memakai variabel luar yang ditangkapnya**:

| Trait | Cara Menangkap Variabel Luar | Berapa Kali Bisa Dipanggil? | Contoh Kasus |
| :--- | :--- | :--- | :--- |
| **`Fn`** | Hanya meminjam baca (`&`) | Berkali-kali (bahkan paralel) | `\|x\| x * faktor` |
| **`FnMut`** | Meminjam mutable (`&mut`) — bisa mengubah variabel luar | Berkali-kali (butuh `mut` pada variabel closure) | `let mut hitung = 0; \|\| { hitung += 1; }` |
| **`FnOnce`** | Mengambil *ownership* (`move` / membuang variabel luar) | Tepat **1 kali** | `let s = String::new(); \|\| drop(s)` |

> [!TIP]
> **Kenapa muncul error `closure may outlive the current function`?**
> Biasanya terjadi saat mengirim closure ke `thread::spawn`. Tambahkan kata kunci **`move`** di depan closure (`move || { ... }`) agar closure mengambil alih kepemilikan variabel yang dipakai sehingga aman dibawa ke thread lain.

---

## 3. Cara Kerja Iterator (`.iter()` vs `.iter_mut()` vs `.into_iter()`)

Di Rust, kamu **tidak langsung** memanggil `.map()` atau `.filter()` pada `Vec` atau array — kamu harus mengubahnya menjadi **Iterator** dulu. Pilih salah satu dari 3 pintu masuk berikut sesuai kebutuhan ownership:

```mermaid
flowchart LR
    K["Koleksi Vec"] -->|".iter()"| R1["Hasil: &T\n(Pinjam Baca, koleksi utuh)"]
    K -->|".iter_mut()"| R2["Hasil: &mut T\n(Pinjam Ubah di tempat)"]
    K -->|".into_iter()"| R3["Hasil: T\n(Pindah Ownership ke iterator)"]
```

**Kenapa di `.filter()` atau `.find()` sering ditulis `|&&x|` atau `|&x|`?**
1. `vec![1, 2, 3].iter()` menghasilkan item bertipe **`&i32`** (referensi).
2. Method `.filter(|item| ...)` **meminjam lagi** item tersebut agar tidak habis dimakan closure, sehingga tipe `item` menjadi **`&&i32`**.
3. Dengan menulis pola **`|&&x|`**, kita langsung membongkar dua lapis `&` menjadi nilai `i32` biasa!
4. **Cara yang lebih bersih:** tambahkan `.copied()` (untuk tipe angka/Copy) atau `.cloned()` (untuk `String`/struct) di depan rantai: `angka.iter().copied().filter(|&x| x > 1)`.

> [!IMPORTANT]
> **Sifat *Lazy* (Malas) pada Iterator:**
> *Iterator Adapter* (`.map()`, `.filter()`, `.take()`, dll.) **tidak melakukan komputasi apa pun** sampai ada *Consumer* (`.collect()`, `.sum()`, `.find()`, `.for_each()`, `.count()`, atau `for`) yang menarik nilainya!
> Itulah sebabnya merangkai banyak `.filter().map()` di Rust secepat loop manual (`for`), karena **tidak membuat `Vec` sementara di setiap langkah**.
>
> **Tips `.collect()`:** Karena `.collect()` bisa menghasilkan banyak tipe (`Vec`, `HashSet`, `String`, bahkan `Result`), compiler butuh tahu target tipenya — tulis di tipe variabel (`let v: Vec<i32> = ...`) atau pakai *turbofish* (`...collect::<Vec<_>>()`).

---

## 4. Fungsi Pembuat Iterator (`std::iter`)

Selain dari koleksi, modul `std::iter` menyediakan generator siap pakai:

```rust
use std::iter;

fn main() {
    // 1. once(val): iterator berisi tepat 1 elemen
    let satu: Vec<i32> = iter::once(42).collect(); // [42]

    // 2. empty::<T>(): iterator kosong tanpa elemen
    let kosong: Vec<i32> = iter::empty().collect(); // []

    // 3. repeat(val): mengulang nilai yang sama tanpa batas (wajib batasi .take!)
    let lima_nol: Vec<i32> = iter::repeat(0).take(5).collect(); // [0, 0, 0, 0, 0]

    // 4. repeat_with(|| ...): mengulang hasil panggilan closure
    let mut n = 0;
    let naik: Vec<i32> = iter::repeat_with(|| { n += 1; n }).take(3).collect(); // [1, 2, 3]

    // 5. successors(awal, |prev| ...): nilai berikutnya dihitung dari nilai sebelumnya
    let pangkat_dua: Vec<i32> = iter::successors(Some(1), |&x| {
        if x < 16 { Some(x * 2) } else { None }
    }).collect(); // [1, 2, 4, 8, 16]

    // 6. from_fn(|| ...): menghasilkan nilai dari closure hingga mengembalikan None
    let mut hit = 3;
    let mundur: Vec<i32> = iter::from_fn(|| {
        if hit > 0 { let v = hit; hit -= 1; Some(v) } else { None }
    }).collect(); // [3, 2, 1]

    println!("{satu:?} | {kosong:?} | {lima_nol:?} | {naik:?} | {pangkat_dua:?} | {mundur:?}");
}
```

---

## 5. Daftar Lengkap SEMUA Method `Iterator` (Adapters)

### A. Transformasi & Penyaringan
| Method | Fungsi & Cara Kerja | Contoh Singkat |
| :--- | :--- | :--- |
| `.map(\|x\| ...)` | Mengubah setiap elemen `A -> B` | `[1, 2].iter().map(\|x\| x * 10)` -> `10, 20` |
| `.filter(\|&x\| ...)` | Menyaring elemen yang closure-nya `true` | `[1, 2, 3].iter().filter(\|&&x\| x > 1)` -> `2, 3` |
| `.filter_map(\|x\| ...)` | Gabungan `filter` + `map`: buang `None`, ambil isi `Some` | `["1", "a", "2"].iter().filter_map(\|s\| s.parse::<i32>().ok())` |
| `.flat_map(\|x\| ...)` | `map` lalu meratakan hasil iterator bersarang | `["a b", "c"].iter().flat_map(\|s\| s.split(' '))` |
| `.flatten()` | Meratakan iterator bertingkat (`Vec<Vec<T>>` atau `Option<T>`) | `[Some(1), None, Some(2)].into_iter().flatten()` -> `1, 2` |
| `.map_while(\|x\| ...)` | Seperti `filter_map`, tapi **berhenti total** saat pertama kali `None` | `[1, 2, -1, 3].iter().map_while(\|&x\| if x > 0 { Some(x) } else { None })` -> `1, 2` |
| `.scan(state, \|st, x\| ...)` | `map` dengan *state* internal (berhenti saat `None`) | `[1, 2, 3].iter().scan(0, \|acc, &x\| { *acc += x; Some(*acc) })` -> `1, 3, 6` |
| `.copied()` | Mengubah iterator `&T` menjadi `T` (untuk tipe `Copy`) | `[1, 2].iter().copied()` |
| `.cloned()` | Mengubah iterator `&T` menjadi `T` dengan `.clone()` | `vec_string.iter().cloned()` |

### B. Pengindeksan, Penggabungan, & Pengulangan
| Method | Fungsi | Contoh Singkat |
| :--- | :--- | :--- |
| `.enumerate()` | Memasangkan `(index, item)` | `["a", "b"].iter().enumerate()` -> `(0, &"a"), (1, &"b")` |
| `.zip(iter_lain)` | Menggabungkan 2 iterator berpasangan `(a, b)` (berhenti di yang terpendek) | `[1, 2].iter().zip(["x", "y"])` -> `(&1, "x"), (&2, "y")` |
| `.chain(iter_lain)` | Menyambung 2 iterator secara berurutan | `[1, 2].iter().chain([3, 4].iter())` -> `1, 2, 3, 4` |
| `.cycle()` | Mengulang iterator dari awal terus-menerus (*infinite*) | `[1, 2].iter().cycle().take(5)` -> `1, 2, 1, 2, 1` |
| `.step_by(n)` | Melompat setiap `n` langkah | `(0..10).step_by(3)` -> `0, 3, 6, 9` |
| `.rev()` | Membalik arah iterasi (butuh `DoubleEndedIterator`) | `(1..=4).rev()` -> `4, 3, 2, 1` |

### C. Pemotongan & Kontrol Iterator (`take`, `skip`, `peekable`, `inspect`, `fuse`)
| Method | Fungsi | Contoh Singkat |
| :--- | :--- | :--- |
| `.take(n)` | Mengambil maksimal `n` elemen pertama | `(1..100).take(3)` -> `1, 2, 3` |
| `.take_while(\|&x\| ...)` | Mengambil elemen selama kondisi `true`, berhenti saat `false` | `[2, 4, 5, 6].iter().take_while(\|&&x\| x % 2 == 0)` -> `2, 4` |
| `.skip(n)` | Melewati `n` elemen pertama | `[10, 20, 30, 40].iter().skip(2)` -> `30, 40` |
| `.skip_while(\|&x\| ...)` | Melewati elemen selama kondisi `true`, ambil seluruh sisanya | `[1, 2, 5, 1].iter().skip_while(\|&&x\| x < 3)` -> `5, 1` |
| `.inspect(\|x\| ...)` | Mengintip elemen di tengah rantai iterator (ampuh untuk debug!) | `.iter().inspect(\|x\| println!("Cek: {x}")).map(...)` |
| `.peekable()` | Menambah `.peek()` untuk melihat elemen berikut tanpa mengambilnya | `let mut it = [1, 2].iter().peekable(); it.peek();` |
| `.fuse()` | Menjamin iterator selalu return `None` setelah `None` pertama | `iter.fuse()` |
| `.by_ref()` | Meminjam `&mut` iterator agar bisa dikonsumsi sebagian dulu | `let dua: Vec<_> = it.by_ref().take(2).collect();` |

---

## 6. Daftar Lengkap SEMUA Method `Iterator` (Consumers)

### A. Pencarian & Pengambilan Elemen Tunggal
| Method | Return Type | Penjelasan |
| :--- | :--- | :--- |
| `.next()` | `Option<T>` | Mengambil elemen berikutnya dan menggeser iterator 1 langkah |
| `.next_back()` | `Option<T>` | Mengambil elemen dari belakang (`DoubleEndedIterator`) |
| `.nth(n)` | `Option<T>` | Mengambil elemen ke-`n` (indeks 0) dan melewati sebelumnya |
| `.last()` | `Option<T>` | Mengonsumsi seluruh iterator lalu mengembalikan elemen terakhir |
| `.find(\|x\| ...)` | `Option<T>` | Mencari elemen pertama yang cocok (*short-circuit*) |
| `.rfind(\|x\| ...)` | `Option<T>` | Mencari elemen yang cocok dari belakang |
| `.find_map(\|x\| ...)` | `Option<B>` | Mengembalikan `Some(B)` pertama yang dihasilkan closure |
| `.position(\|x\| ...)` | `Option<usize>` | Mengembalikan indeks pertama yang cocok |
| `.rposition(\|x\| ...)` | `Option<usize>` | Mengembalikan indeks yang cocok dari belakang |
| `.any(\|x\| ...)` | `bool` | `true` jika **minimal 1** elemen cocok (*short-circuit*) |
| `.all(\|x\| ...)` | `bool` | `true` jika **semua** elemen cocok (*short-circuit*) |

### B. Agregasi, Reduksi, & Perbandingan
| Method | Return Type | Penjelasan & Contoh |
| :--- | :--- | :--- |
| `.collect::<B>()` | `B` | Mengumpulkan iterator menjadi `Vec`, `HashSet`, `HashMap`, `String`, `Result`, atau `Option` |
| `.count()` | `usize` | Menghitung jumlah total elemen |
| `.sum::<S>()` | `S` | Menjumlahkan seluruh elemen angka |
| `.product::<P>()` | `P` | Mengalikan seluruh elemen angka (`[2, 3, 4].iter().product::<i32>()` -> `24`) |
| `.fold(init, \|acc, x\| ...)` | `B` | Menggabungkan seluruh elemen dari kiri dengan nilai awal `init` |
| `.rfold(init, \|acc, x\| ...)` | `B` | Sama seperti `fold`, berjalan dari kanan ke kiri |
| `.try_fold(init, \|acc, x\| ...)` | `Result` / `Option` | `fold` yang berhenti lebih awal jika closure return `Err` / `None` |
| `.reduce(\|acc, x\| ...)` | `Option<T>` | Seperti `fold`, tetapi memakai elemen pertama sebagai nilai awal |
| `.max()` / `.min()` | `Option<T>` | Elemen terbesar / terkecil |
| `.max_by(cmp)` / `.min_by(cmp)` | `Option<T>` | Terbesar / terkecil menggunakan fungsi pembanding custom |
| `.max_by_key(\|x\| ...)` / `.min_by_key(\|x\| ...)` | `Option<T>` | Terbesar / terkecil berdasarkan nilai properti tertentu |
| `.partition(\|x\| ...)` | `(B, B)` | Memisahkan elemen menjadi 2 koleksi `(yang_true, yang_false)` |
| `.unzip()` | `(A, B)` | Kebalikan `.zip()`: memecah iterator `(a, b)` menjadi 2 koleksi |
| `.for_each(\|x\| ...)` | `()` | Menjalankan closure pada tiap elemen |
| `.try_for_each(\|x\| ...)` | `Result` / `Option` | Seperti `for_each`, langsung berhenti jika menemui `Err` / `None` |
| `.eq(other)` / `.ne(other)` | `bool` | Membandingkan kesamaan isi dua iterator secara berurutan |
| `.cmp(other)` / `.lt` / `.gt` / `.le` / `.ge` | `Ordering` / `bool` | Membandingkan dua iterator secara leksikografis |

---

## 7. Contoh Praktis & Method Slice Tambahan

### A. `.collect::<Result<Vec<T>, E>>()` — Validasi Sekaligus!
```rust
fn main() {
    let teks = ["10", "20", "abc", "40"];
    let hasil: Result<Vec<i32>, _> = teks.iter().map(|s| s.parse::<i32>()).collect();
    println!("{:?}", hasil); // Err(ParseIntError ...) — langsung berhenti di "abc"!
}
```

### B. `.scan()`, `.unzip()`, dan `.reduce()`
```rust
fn main() {
    let transaksi = [100, -30, 50];
    let saldo_berjalan: Vec<i32> = transaksi
        .iter()
        .scan(0, |saldo, &mutasi| {
            *saldo += mutasi;
            Some(*saldo)
        })
        .collect(); // [100, 70, 120]

    let pasangan = vec![("Apel", 5000), ("Jeruk", 7000)];
    let (buah, harga): (Vec<&str>, Vec<i32>) = pasangan.into_iter().unzip();

    let maks = [4, 15, 9].into_iter().reduce(|a, b| if a > b { a } else { b }); // Some(15)
    println!("{saldo_berjalan:?} | {buah:?} {harga:?} | {maks:?}");
}
```

### C. Method Penting pada Slice (`&[T]`)
- `.chunks(n)` / `.chunks_exact(n)` / `.rchunks(n)` -> memotong slice jadi grup berukuran `n`
- `.windows(n)` -> *sliding window* berukuran `n`
- `.split(|x| ...)` / `.splitn(n, |x| ...)` -> memecah slice berdasarkan kondisi elemen
- `.sort()` / `.sort_by(...)` / `.sort_by_key(...)` / `.sort_unstable()` -> mengurutkan di tempat
- `.binary_search(&target)` -> pencarian super cepat $O(\log n)$ pada slice yang sudah terurut

---

<div align="center">

⬅️ [Bab 02: Ownership & Struct](../02-ownership-borrowing-dan-struct/materi.md) · [📝 Kerjakan Soal Bab 03](./soal.md) · ➡️ [Bab 04: Error, Generics & Trait](../04-error-handling-generics-dan-trait/materi.md)

</div>
