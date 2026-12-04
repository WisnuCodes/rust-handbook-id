[🏠 Daftar Isi](../README.md) · [⬅️ Bab 01](../01-dasar-dan-sintaks/materi.md) · [📝 Latihan Soal Bab 02](./soal.md)

# 🟢 Bab 02: Ownership, Borrowing, Struct, dan Enum

> [!NOTE]
> **Target Belajar Bab Ini:**
> - Memahami alasan Rust aman tanpa *Garbage Collector* melalui 3 aturan **Ownership**.
> - Membedakan **Move** (pindah kepemilikan) vs **Copy** (salinan otomatis).
> - Menguasai **Borrowing** (`&T` vs `&mut T`) dan **Slice** (`&str`, `&[T]`).
> - Merancang tipe data terstruktur dengan `struct` + `impl` serta `enum` + `match`.

---

## 1. Tiga Aturan Emas Ownership

1. Setiap nilai di Rust memiliki tepat satu **pemilik** (*owner*).
2. Hanya boleh ada **satu pemilik** dalam satu waktu.
3. Ketika pemilik keluar dari ruang lingkup (*scope* `}`), nilainya otomatis dihapus (*dropped*) dari memori.

```mermaid
flowchart LR
    S1["let s1 = String::from(&quot;Halo&quot;)"] -->|"let s2 = s1\n(Ownership PINDAH)"| S2["s2 menjadi Owner baru"]
    S1 -.->|"s1 tidak valid lagi"| ERR["❌ Error jika s1 dipakai"]
    S2 -->|"Keluar scope `}`"| DROP["Memori otomatis dibersihkan"]
```

### Move vs Copy (Perilaku Assignment di Rust)
- **Tipe primitif ringan di Stack** (`i32`, `f64`, `bool`, `char`, dan tuple yang isinya tipe tersebut) mengimplementasikan trait **`Copy`**: saat di-assign, nilainya disalin otomatis.
- **Tipe dinamis di Heap** (`String`, `Vec`, `struct` biasa) melakukan **Move**: kepemilikannya berpindah agar tidak terjadi pembebasan memori ganda (*double free*).

```rust
fn main() {
    // 1. COPY (Stack)
    let a = 10;
    let b = a; // `a` disalin ke `b`
    println!("a = {a}, b = {b}"); // ✅ Keduanya valid!

    // 2. MOVE (Heap)
    let s1 = String::from("Halo");
    let s2 = s1; // Kepemilikan `s1` PINDAH ke `s2`!
    // println!("{s1}"); // ❌ ERROR: value borrowed here after move
    println!("{s2}"); // ✅ OK!

    // 3. Jika memang butuh duplikat terpisah di Heap, gunakan .clone():
    let s3 = s2.clone();
    println!("s2 = {s2}, s3 = {s3}"); // ✅ Keduanya valid!
}
```

---

## 2. Borrowing & References (`&` dan `&mut`)

Mengirim `String` ke fungsi `fn cetak(s: String)` akan memindahkan *ownership* ke fungsi tersebut sehingga variabel asal tidak bisa dipakai lagi setelahnya. Solusinya adalah **Borrowing (Meminjam)** menggunakan tanda **`&`**.

```mermaid
flowchart TD
    D["Data Asli: mut teks"] -->|"Banyak Peminjam Baca"| R1["&teks (Immutable Ref)"]
    D -->|"Banyak Peminjam Baca"| R2["&teks (Immutable Ref)"]
    D -->|"Atau HANYA 1 Peminjam Ubah"| M1["&mut teks (Mutable Ref)"]
```

> [!IMPORTANT]
> **Aturan Ketat Borrow Checker:**
> Dalam satu waktu yang sama, kamu boleh memiliki:
> - **Banyak** referensi baca (`&T`), **ATAU**
> - **Tepat satu** referensi ubah (`&mut T`).
> Tidak boleh ada `&` dan `&mut` aktif bersamaan (mencegah *data race*).

```rust
fn hitung_panjang(s: &str) -> usize {
    s.len() // Hanya membaca, tidak mengambil ownership
}

fn tambah_seru(s: &mut String) {
    s.push_str("!!!"); // Mengubah teks asli
}

fn main() {
    let mut pesan = String::from("Semangat");

    let p = hitung_panjang(&pesan); // Pinjam baca
    println!("Panjang '{pesan}' = {p}");

    tambah_seru(&mut pesan);        // Pinjam ubah
    println!("Setelah diubah: {pesan}");
}
```

### Slice (`&str` dan `&[T]`)
Slice adalah referensi ke **sebagian** elemen dari string atau array/vector **tanpa menyalin data**:
```rust
let teks = String::from("Belajar Rust");
let kata_pertama: &str = &teks[0..7]; // "Belajar"

let angka = [10, 20, 30, 40, 50];
let tengah: &[i32] = &angka[1..4];    // [20, 30, 40]
```

> [!TIP]
> **Best Practice Parameter Fungsi:**
> Selalu terima `&str` daripada `&String`, dan terima `&[T]` daripada `&Vec<T>`. Parameter `&str` otomatis bisa menerima `&String` maupun literal `"teks"`, dan `&[T]` otomatis menerima `&Vec<T>` maupun array `[T; N]`.

---

## 3. Struct dan Method (`impl`)

`struct` mendefinisikan bentuk data, sedangkan blok `impl` berisi fungsi-fungsi milik `struct` tersebut.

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
            umur, // Field init shorthand (nama variabel == nama field)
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

    // Struct Update Syntax: menyalin sisa field dari `user`
    let user2 = Pengguna {
        username: String::from("andi"),
        ..user
    };
    println!("{:?}", user2);
}
```

---

## 4. Enum dan `match` (Pattern Matching)

Setiap varian `enum` di Rust bisa membawa data dengan struktur berbeda-beda (unit, tuple, atau struct):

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
        Pembayaran::DompetDigital(nama, nominal) if *nominal > 1_000_000 => {
            println!("Transaksi besar via {nama} (Rp{nominal}): butuh verifikasi PIN.");
        }
        Pembayaran::DompetDigital(nama, nominal) => {
            println!("Bayar via {nama} sebesar Rp{nominal}.");
        }
    }
}
```

### Jalan Pintas dengan `if let`
Jika kamu hanya peduli pada **1 pola saja** dan ingin mengabaikan sisanya, pakai `if let`:
```rust
let pilihan = Some(42);
if let Some(angka) = pilihan {
    println!("Angkanya adalah {angka}");
}
```

---

<div align="center">

⬅️ [Bab 01: Dasar & Sintaks](../01-dasar-dan-sintaks/materi.md) · [📝 Kerjakan Soal Bab 02](./soal.md) · ➡️ [Bab 03: Koleksi, Closure & Iterator](../03-koleksi-closure-dan-iterator/materi.md)

</div>
