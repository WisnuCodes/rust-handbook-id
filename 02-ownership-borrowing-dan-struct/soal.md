[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 02](./materi.md) · [➡️ Materi Bab 03](../03-koleksi-closure-dan-iterator/materi.md)

# 📝 Soal Latihan Bab 02: Ownership, Borrowing, Struct, dan Enum

**Daftar Progres:**
- [ ] Soal 1 — Memperbaiki Error Ownership (`🟢 Mudah`)
- [ ] Soal 2 — Dompet Digital dengan `struct` & `impl` (`🟡 Mudah–Menengah`)
- [ ] Soal 3 — Kata Pertama Tanpa Alokasi Baru (`🟡 Menengah`)
- [ ] Soal 4 — Mesin Status Pesanan dengan `enum` & `match` (`🟡 Menengah`)
- [ ] Soal 5 — Memahami Aturan Pinjaman `&mut` (`🟡 Menengah+`)

---

## Soal 1 (`🟢 Mudah`) — Memperbaiki Error Ownership

Kode berikut **gagal compile** karena *ownership* `nama` berpindah saat memanggil `cetak_nama(nama)`. Perbaiki kode ini **tanpa memakai `.clone()`**!

```rust
fn cetak_nama(nama: String) {
    println!("Halo, {nama}!");
}

fn main() {
    let nama = String::from("Siti");
    cetak_nama(nama);
    println!("Panjang nama: {}", nama.len()); // ERROR di sini!
}
```

<details>
<summary>💡 Petunjuk (Hint)</summary>

Ubah parameter `cetak_nama` agar hanya **meminjam** (`&str` atau `&String`), lalu kirim `&nama` saat memanggilnya.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
fn cetak_nama(nama: &str) {
    println!("Halo, {nama}!");
}

fn main() {
    let nama = String::from("Siti");
    cetak_nama(&nama); // Hanya meminjam, tidak mengambil ownership
    println!("Panjang nama: {}", nama.len()); // ✅ `nama` masih valid!
}
```
**Bedah Kode:** Dengan mengubah tipe parameter menjadi `&str`, `main()` tetap menjadi pemilik sah dari `nama`, sehingga `.len()` setelahnya tetap bisa dipanggil.

</details>

---

## Soal 2 (`🟡 Mudah–Menengah`) — Dompet Digital dengan `struct` & `impl`

Buat `struct Dompet` dengan field `pemilik: String` dan `saldo: u64`, beserta 4 method di `impl Dompet`:
1. `baru(pemilik: &str, saldo_awal: u64) -> Self`
2. `top_up(&mut self, jumlah: u64)` -> menambah `saldo`
3. `tarik(&mut self, jumlah: u64) -> bool` -> jika `saldo >= jumlah`, kurangi saldo dan return `true`; jika tidak cukup, return `false` tanpa mengubah saldo
4. `cek_saldo(&self) -> u64`

<details>
<summary>💡 Petunjuk (Hint)</summary>

Perhatikan jenis `self` di tiap method: `baru` tanpa `self`, `top_up` & `tarik` memakai `&mut self` karena mengubah saldo, dan `cek_saldo` cukup memakai `&self`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
#[derive(Debug)]
struct Dompet {
    pemilik: String,
    saldo: u64,
}

impl Dompet {
    fn baru(pemilik: &str, saldo_awal: u64) -> Self {
        Self {
            pemilik: pemilik.to_string(),
            saldo: saldo_awal,
        }
    }

    fn top_up(&mut self, jumlah: u64) {
        self.saldo += jumlah;
    }

    fn tarik(&mut self, jumlah: u64) -> bool {
        if self.saldo >= jumlah {
            self.saldo -= jumlah;
            true
        } else {
            false
        }
    }

    fn cek_saldo(&self) -> u64 {
        self.saldo
    }
}

fn main() {
    let mut dompet = Dompet::baru("Budi", 50_000);
    dompet.top_up(25_000);
    println!("Tarik 60rb berhasil? {}", dompet.tarik(60_000)); // true
    println!("Tarik 30rb berhasil? {}", dompet.tarik(30_000)); // false
    println!("Saldo {} sekarang: Rp{}", dompet.pemilik, dompet.cek_saldo()); // 15000
}
```

</details>

---

## Soal 3 (`🟡 Menengah`) — Kata Pertama Tanpa Alokasi Baru (Slice)

Buat fungsi `kata_pertama(kalimat: &str) -> &str` yang mengembalikan kata pertama sebagai **string slice (`&str`)**, bukan `String` baru.
- `"Belajar Rust menyenangkan"` -> `"Belajar"`
- `"Rust"` -> `"Rust"`
- `"   Halo dunia"` -> `"Halo"` (abaikan spasi di awal).

<details>
<summary>💡 Petunjuk (Hint)</summary>

Bersihkan spasi depan dengan `.trim_start()`, lalu cari posisi spasi pertama dengan `.find(' ')` dan iris `&bersih[..idx]`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
fn kata_pertama(kalimat: &str) -> &str {
    let bersih = kalimat.trim_start();
    match bersih.find(' ') {
        Some(idx) => &bersih[..idx],
        None => bersih,
    }
    // Alternatif singkat: kalimat.split_whitespace().next().unwrap_or("")
}

fn main() {
    println!("'{}'", kata_pertama("Belajar Rust menyenangkan")); // 'Belajar'
    println!("'{}'", kata_pertama("Rust"));                     // 'Rust'
    println!("'{}'", kata_pertama("   Halo dunia"));             // 'Halo'
}
```
**Bedah Kode:** `&bersih[..idx]` hanya membuat *view* (pinjaman) tanpa menyalin teks ke memori Heap baru.

</details>

---

## Soal 4 (`🟡 Menengah`) — Mesin Status Pesanan dengan `enum` & `match`

Buat `enum StatusPesanan` dengan 5 varian:
- `MenungguPembayaran`
- `Diproses { kurir: String }`
- `Dikirim { resi: String, estimasi_hari: u8 }`
- `Selesai`
- `Dibatalkan(String)`

Buat method `deskripsi(&self) -> String` menggunakan `match` untuk menghasilkan pesan status yang informatif.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Di dalam `match self`, setiap varian yang membawa field struct harus di-destructure dengan `{ kurir }`, sedangkan tuple variant di-destructure dengan `(alasan)`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
enum StatusPesanan {
    MenungguPembayaran,
    Diproses { kurir: String },
    Dikirim { resi: String, estimasi_hari: u8 },
    Selesai,
    Dibatalkan(String),
}

impl StatusPesanan {
    fn deskripsi(&self) -> String {
        match self {
            StatusPesanan::MenungguPembayaran => {
                String::from("Pesanan menunggu pembayaran Anda.")
            }
            StatusPesanan::Diproses { kurir } => {
                format!("Pesanan sedang dikemas untuk dikirim via {kurir}.")
            }
            StatusPesanan::Dikirim { resi, estimasi_hari } => {
                format!("Dalam perjalanan (Resi: {resi}), estimasi {estimasi_hari} hari.")
            }
            StatusPesanan::Selesai => String::from("Pesanan telah diterima. Terima kasih!"),
            StatusPesanan::Dibatalkan(alasan) => {
                format!("Pesanan dibatalkan. Alasan: {alasan}")
            }
        }
    }
}

fn main() {
    let s1 = StatusPesanan::Dikirim {
        resi: String::from("JNE-99812"),
        estimasi_hari: 2,
    };
    let s2 = StatusPesanan::Dibatalkan(String::from("Stok habis"));

    println!("{}", s1.deskripsi());
    println!("{}", s2.deskripsi());
}
```

</details>

---

## Soal 5 (`🟡 Menengah+`) — Aturan Pinjaman Ganda (`&mut`)

Jelaskan mengapa kode di bawah gagal compile, lalu perbaiki agar tetap mencetak elemen pertama **dan** menambahkan `99` ke `Vec`!

```rust
fn main() {
    let mut daftar = vec![10, 20, 30];
    let referensi_pertama = &daftar[0];
    daftar.push(99);
    println!("Elemen pertama: {referensi_pertama}");
}
```

<details>
<summary>💡 Petunjuk (Hint)</summary>

`daftar.push(99)` membutuhkan pinjaman `&mut daftar` (yang berpotensi memindahkan memori `Vec` ke lokasi baru). Jangan simpan `&daftar[0]` melintasi pemanggilan `.push()`, atau salin nilainya (`daftar[0]`) karena `i32` bertipe `Copy`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

**Mengapa gagal:** `referensi_pertama` masih meminjam `daftar` secara immutable (`&i32`) karena dipakai di baris `println!` paling bawah. Sementara di baris tengah, `daftar.push(99)` meminjam `daftar` secara mutable (`&mut Vec<i32>`). Rust melarang ada `&` dan `&mut` hidup bersamaan karena `push` bisa memindahkan kapasitas `Vec` ke alamat memori baru sehingga referensi lama menjadi *dangling pointer*.

**Perbaikan:**
```rust
fn main() {
    let mut daftar = vec![10, 20, 30];
    let nilai_pertama = daftar[0]; // Menyalin nilai i32 (Copy), bukan meminjam referensi
    daftar.push(99);
    println!("Elemen pertama: {nilai_pertama}, seluruh daftar: {:?}", daftar);
}
```

</details>

---

<div align="center">

⬅️ [Materi Bab 02](./materi.md) · ➡️ [Bab 03: Koleksi, Closure & Iterator](../03-koleksi-closure-dan-iterator/materi.md)

</div>
