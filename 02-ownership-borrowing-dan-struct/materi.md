[🏠 Daftar Isi](../README.md) · [⬅️ Bab 01](../01-dasar-dan-sintaks/materi.md) · [📝 Latihan Soal Bab 02](./soal.md)

# 🟢 Bab 02: Ownership, Borrowing, Struct, dan Enum

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini adalah **lanjutan langsung dari [Bab 01 (Dasar dan Sintaks)](../01-dasar-dan-sintaks/materi.md)** yang membahas variabel, tipe data dasar, dan `fn`. Setelah paham cara menulis sintaks dasar, sekarang kita masuk ke inti pembeda Rust—**Ownership, Borrowing, Slice, Struct, & Enum**—sebagai modal utama sebelum mengolah banyak data sekaligus di [Bab 03](../03-koleksi-closure-dan-iterator/materi.md).
>
> **Target Belajar Bab Ini:**
> - Memahami alasan Rust aman tanpa *Garbage Collector* melalui 3 aturan **Ownership**.
> - Membedakan **Move** (pindah kepemilikan) vs **Copy** (salinan otomatis).
> - Menguasai **Borrowing** (`&T` vs `&mut T`) dan **Slice** (`&str`, `&[T]`).
> - Merancang tipe data terstruktur dengan `struct` + `impl` serta `enum` + `match`.

---

## 1. Kenapa Ada Ownership? (Stack, Heap, & 3 Aturan Emas)

Di bahasa seperti Java, Python, atau Go, ada **Garbage Collector (GC)** yang sesekali menghentikan/memindai memori untuk menghapus data yang tak terpakai. Di C/C++, programmer harus membebaskan memori secara manual (`free` / `delete`) — jika lupa terjadi *memory leak*, jika terhapus dua kali terjadi *double free* (crash/celah keamanan).

Rust mengambil jalan ketiga yang unik: **tidak memakai GC dan tidak manual**, melainkan mengecek aturan kepemilikan memori (**Ownership**) **saat kompilasi**. Begitu sebuah variabel selesai dipakai, compiler menyisipkan pembersihan memori otomatis di akhir blok `}`.

Untuk memahami **Move** vs **Copy**, bayangkan dua lokasi memori:
- **Stack:** cepat, ukurannya tetap & diketahui saat kompilasi (misal `i32`, `bool`, `char`). Menyalinnya sangat murah, sehingga tipe seperti ini otomatis di-**Copy**.
- **Heap:** untuk data yang ukurannya bisa membesar/mengecil saat runtime (misal `String`, `Vec`). Variabel di Stack hanya menyimpan *pointer* ke alamat data di Heap. Jika variabel `s1` disalin mentah ke `s2`, keduanya akan menunjuk ke memori Heap yang sama dan berusaha menghapusnya dua kali saat keluar *scope*. Untuk mencegah itu, Rust melakukan **Move**.

### Tiga Aturan Emas Ownership
1. Setiap nilai di Rust memiliki tepat satu **pemilik** (*owner*).
2. Hanya boleh ada **satu pemilik** dalam satu waktu.
3. Ketika pemilik keluar dari ruang lingkup (*scope* `}`), nilainya otomatis dihapus (*dropped*) dari memori.

```mermaid
flowchart LR
    S1["s1 pemilik awal String Halo"] -->|"let s2 = s1 (Ownership PINDAH)"| S2["s2 menjadi Owner baru"]
    S1 -.->|"s1 tidak valid lagi"| ERR["❌ Error jika s1 dipakai"]
    S2 -->|"Keluar dari scope"| DROP["Memori otomatis dibersihkan"]
```

### Move vs Copy (Perilaku Assignment di Rust)
- **Tipe primitif ringan di Stack** (`i32`, `f64`, `bool`, `char`, dan tuple yang seluruh isinya tipe `Copy`) mengimplementasikan trait **`Copy`**: saat di-assign (`let b = a;`), nilainya disalin otomatis dan `a` tetap bisa dipakai.
- **Tipe dinamis di Heap** (`String`, `Vec`, `struct` biasa) melakukan **Move**: saat di-assign (`let s2 = s1;`), kepemilikannya **pindah** ke `s2` dan `s1` langsung dianggap tidak berlaku lagi oleh compiler!

```rust
fn main() {
    // 1. COPY (Stack) — menyalin nilai, variabel asal tetap bisa dipakai
    let a = 10;
    let b = a; // `a` disalin ke `b`
    println!("a = {a}, b = {b}"); // ✅ Keduanya valid!

    // 2. MOVE (Heap) — kepemilikan berpindah, variabel asal hangus
    let s1 = String::from("Halo");
    let s2 = s1; // Kepemilikan `s1` PINDAH ke `s2`!
    // println!("{s1}"); // ❌ ERROR: value borrowed here after move
    println!("{s2}"); // ✅ OK!

    // 3. Jika memang butuh duplikat terpisah di Heap, gunakan .clone():
    let s3 = s2.clone(); // Menyalin data di Heap secara eksplisit
    println!("s2 = {s2}, s3 = {s3}"); // ✅ Keduanya valid!
}
```

---

## 2. Borrowing & References (`&` dan `&mut`)

Bayangkan kamu punya buku catatan (`String`), lalu temanmu (sebuah fungsi `fn cetak(s: String)`) mau membacanya. Kalau kamu **memberikan** buku itu (Move), kamu tidak punya bukunya lagi setelah fungsi selesai!
Solusinya adalah **Borrowing (Meminjam)** menggunakan tanda **`&`**. Dengan `&`, fungsi cukup melihat alamat datanya tanpa mengambil kepemilikan.

Ada 2 jenis pinjaman:
- **`&T` (*Immutable Reference*):** pinjaman **hanya-baca** (boleh dipinjam banyak tempat sekaligus, karena tidak ada yang mengubah isinya).
- **`&mut T` (*Mutable Reference*):** pinjaman **baca-dan-ubah** (harus eksklusif, hanya boleh 1 peminjam aktif pada saat yang sama).

```mermaid
flowchart TD
    D["Data Asli: mut teks"] -->|"Banyak Peminjam Baca"| R1["&teks (Immutable Ref)"]
    D -->|"Banyak Peminjam Baca"| R2["&teks (Immutable Ref)"]
    D -->|"Atau HANYA 1 Peminjam Ubah"| M1["&mut teks (Mutable Ref)"]
```

> [!IMPORTANT]
> **Aturan Ketat Borrow Checker (dan Kenapa Itu Ada):**
> Dalam satu rentang pemakaian yang sama, kamu boleh memiliki:
> - **Banyak** referensi baca (`&T`), **ATAU**
> - **Tepat satu** referensi ubah (`&mut T`).
> Tidak boleh ada `&` dan `&mut` aktif bersamaan! Kenapa? Karena jika satu bagian sedang membaca daftar sementara bagian lain mengubah/memindahkan memorinya (misal `vec.push()` yang memindahkan alokasi Heap), pembaca bisa membaca memori yang sudah basi (*dangling pointer*).
>
> **Kabar baik (NLL — *Non-Lexical Lifetimes*):** masa hidup sebuah pinjaman berakhir begitu **terakhir kali pinjaman itu dipakai**, bukan harus menunggu sampai `}`. Jadi setelah `&pesan` selesai dipakai di `println!`, kamu boleh langsung meminjam `&mut pesan` di baris berikutnya!

```rust
fn hitung_panjang(s: &str) -> usize {
    s.len() // Hanya membaca, tidak mengambil ownership
}

fn tambah_seru(s: &mut String) {
    s.push_str("!!!"); // Mengubah teks asli lewat referensi mutable
}

fn main() {
    let mut pesan = String::from("Semangat");

    let p = hitung_panjang(&pesan); // Pinjam baca (&String otomatis cocok ke &str)
    println!("Panjang '{pesan}' = {p}");
    // Pinjaman baca sudah tidak dipakai lagi setelah baris di atas

    tambah_seru(&mut pesan);        // Pinjam ubah (syarat: `pesan` harus `let mut`)
    println!("Setelah diubah: {pesan}");
}
```

### Slice (`&str` dan `&[T]`)
Slice adalah referensi ke **sebagian** elemen dari string atau array/vector **tanpa menyalin data**:
```rust
fn main() {
    let teks = String::from("Belajar Rust");
    let kata_pertama: &str = &teks[0..7]; // "Belajar"

    let angka = [10, 20, 30, 40, 50];
    let tengah: &[i32] = &angka[1..4];    // [20, 30, 40]
    println!("Kata: {kata_pertama}, Tengah: {:?}", tengah);
}
```

> [!TIP]
> **Best Practice Parameter Fungsi:**
> Selalu terima `&str` daripada `&String`, dan terima `&[T]` daripada `&Vec<T>`. Parameter `&str` otomatis bisa menerima `&String` maupun literal `"teks"`, dan `&[T]` otomatis menerima `&Vec<T>` maupun array `[T; N]`.

---

## 3. Struct dan Method (`impl`)

`struct` mendefinisikan **bentuk data** (kumpulan field bernama), sedangkan blok `impl` (*implementation*) berisi **fungsi & method** yang menempel pada `struct` tersebut.

Perhatikan 3 jenis parameter pertama di dalam blok `impl`:
1. **Tanpa `self`** (disebut *Associated Function*): dipanggil lewat nama tipe dengan `::`, misalnya `Pengguna::baru(...)`. Umum dipakai sebagai *constructor* (`new` / `baru`).
2. **`&self`** (*Method baca*): meminjam objek secara read-only, dipanggil lewat titik `user.info()`.
3. **`&mut self`** (*Method ubah*): meminjam objek untuk mengubah field-nya (`user.nonaktifkan()`), syaratnya variabel `user` harus dideklarasikan `let mut`.
*(Ada juga `self` tanpa `&` jika method tersebut sengaja mengonsumsi/menghabiskan objeknya.)*

```rust
#[derive(Debug, Clone)] // Macro agar bisa diprint `{:?}` dan diduplikasi `.clone()`
struct Pengguna {
    username: String,
    umur: u8,
    aktif: bool,
}

impl Pengguna {
    // 1. Associated function (constructor konvensional `new` / `baru`)
    fn baru(username: &str, umur: u8) -> Self {
        Self {
            username: username.to_string(),
            umur, // Field init shorthand (sama artinya dengan `umur: umur`)
            aktif: true,
        }
    }

    // 2. Method baca (&self)
    fn info(&self) -> String {
        format!("@{} ({} thn) - aktif: {}", self.username, self.umur, self.aktif)
    }

    // 3. Method ubah (&mut self)
    fn nonaktifkan(&mut self) {
        self.aktif = false;
    }
}

fn main() {
    let mut user = Pengguna::baru("rizky", 24);
    println!("{}", user.info());
    user.nonaktifkan();

    // Struct Update Syntax: menyalin sisa field (`umur` & `aktif`) dari `user`
    let user2 = Pengguna {
        username: String::from("andi"),
        ..user
    };
    println!("{:?}", user2);
    // Catatan: karena field `username` di `user` tidak ikut dipindah (diganti baru),
    // dan `umur`/`aktif` bertipe Copy, variabel `user` masih tetap valid!
}
```

---

## 4. Enum dan `match` (Pattern Matching)

Jika `struct` berarti **"punya semua field ini"**, `enum` berarti **"salah satu dari beberapa kemungkinan varian ini"**. Hebatnya `enum` di Rust: setiap varian bisa membawa data dengan tipe berbeda-beda!
- Varian kosong (unit): `Tunai`
- Varian bergaya struct: `TransferBank { bank: String, norek: String }`
- Varian bergaya tuple: `DompetDigital(String, u32)`

Untuk membedah isi `enum`, kita memakai **`match`**. Aturan penting `match` di Rust: **harus *exhaustive* (menangani semua kemungkinan varian)**. Jika ada 1 varian lupa ditangani, compiler akan menolak — inilah yang membuat program Rust sangat minim bug kasus terlewat!

```rust
enum Pembayaran {
    Tunai,
    TransferBank { bank: String, norek: String },
    DompetDigital(String, u32),
}

fn proses_bayar(metode: &Pembayaran) {
    match metode {
        Pembayaran::Tunai => println!("Bayar tunai di kasir."),
        Pembayaran::TransferBank { bank, norek } => {
            println!("Transfer ke {bank} nomor {norek}.");
        }
        // Match guard (`if *nominal > ...`): syarat tambahan setelah mencocokkan pola
        Pembayaran::DompetDigital(nama, nominal) if *nominal > 1_000_000 => {
            println!("Transaksi besar via {nama} (Rp{nominal}): butuh verifikasi PIN.");
        }
        Pembayaran::DompetDigital(nama, nominal) => {
            println!("Bayar via {nama} sebesar Rp{nominal}.");
        }
    }
}

fn main() {
    proses_bayar(&Pembayaran::Tunai);
    proses_bayar(&Pembayaran::TransferBank {
        bank: String::from("BCA"),
        norek: String::from("123456"),
    });
    proses_bayar(&Pembayaran::DompetDigital(String::from("QRIS"), 1_500_000));
}
```

### Jalan Pintas dengan `if let`
Kalau memakai `match` tapi kamu cuma peduli **1 varian saja** dan sisanya diabaikan (`_ => ()`), pakai `if let` agar jauh lebih ringkas:
```rust
fn main() {
    let pilihan = Some(42);
    if let Some(angka) = pilihan {
        println!("Angkanya adalah {angka}");
    } else {
        println!("Tidak ada angka");
    }
}
```

---

<div align="center">

⬅️ [Bab 01: Dasar & Sintaks](../01-dasar-dan-sintaks/materi.md) · [📝 Kerjakan Soal Bab 02](./soal.md) · ➡️ [Bab 03: Koleksi, Closure & Iterator](../03-koleksi-closure-dan-iterator/materi.md)

</div>
