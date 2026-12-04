[🏠 Daftar Isi](../README.md) · [⬅️ Bab 06](../06-proyek-mini-dan-tantangan/tantangan-akhir.md) · [📝 Latihan Soal Bab 07](./soal.md)

# 🟡 Bab 07: Manipulasi String, `&str`, `char`, dan Parsing Teks

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan jalur pendalaman setelah pos tantangan [Bab 06](../06-proyek-mini-dan-tantangan/tantangan-akhir.md)** dengan memperdalam pengenalan `&str` vs `String` dari [Bab 01](../01-dasar-dan-sintaks/materi.md) dan [Bab 02](../02-ownership-borrowing-dan-struct/materi.md). Kamu akan membedah UTF-8 serta seluruh method pemrosesan teks sebagai bekal parsing & format di [Bab 08](../08-kompilasi-komentar-literal-operator-dan-format/materi.md)–[Bab 09](../09-pattern-matching-lanjutan-dan-parsing/materi.md).
>
> **Target Belajar Bab Ini:**
> - Memahami struktur memori UTF-8 pada `&str`, `String`, `char`, dan `&[u8]`.
> - Menguasai seluruh method string penting: `format!`, `trim`, `strip_prefix`, `replace`, `split_once`, `split_whitespace`, `lines`, dan `chars`.
> - Menghindari error UTF-8 saat mengiris atau mengambil karakter tertentu.

---

## 1. Memahami Anatomi Teks di Rust

Di Rust, teks dirancang aman untuk semua karakter dunia (UTF-8: huruf Latin, aksen, Arab, Kanji, hingga Emoji). Karena itulah Rust memisahkan peran tipe teks secara tegas:

| Tipe | Arti | Lokasi Memori | Bisa Diubah? | Contoh Pemakaian |
| :--- | :--- | :--- | :---: | :--- |
| **`&str`** | *String Slice* (referensi ke potongan teks UTF-8) | Static binary / pinjam dari `String` | Tidak | Parameter fungsi, literal `"halo"` |
| **`String`** | *Owned String* (buffer `Vec<u8>` valid UTF-8) | Heap | Ya (`mut`) | Input user, teks dibangun dinamis |
| **`char`** | 1 karakter Unicode (4 byte, petik tunggal `'a'`, `'🦀'`) | Stack | — | Huruf atau emoji tunggal |
| **`&[u8]`** | Potongan byte mentah | Stack / Heap | Tidak | Data biner atau jaringan |

---

## 2. Daftar Fungsi & Method String Terlengkap

### A. Membuat & Menggabungkan String
Di Rust, kamu sering perlu mengubah `&str` (pinjaman) menjadi `String` (milik sendiri di Heap), atau menggabungkan beberapa bagian teks:
- Gunakan **`format!(...)`** jika ingin menggabungkan teks **tanpa mengambil ownership** variabel asal (`s1`, `s2`, `s3` tetap aman dipakai lagi sesudahnya!).
- Gunakan **`push('c')`** / **`push_str("...")`** untuk menempelkan teks ke `String` yang sudah `mut` secara efisien tanpa alokasi objek baru.

```rust
fn main() {
    // 1. Dari &str ke String
    let s1 = String::from("Halo");
    let s2 = "Dunia".to_string();
    let s3: String = "Rust".into();

    // 2. Menggabungkan teks tanpa memindahkan ownership -> gunakan format!
    let gabung = format!("{s1}, {s2} {s3}!");
    println!("{gabung}"); // s1, s2, s3 tetap valid!

    // 3. Menambah teks ke String mut
    let mut teks = String::from("Belajar");
    teks.push(' ');          // Tambah 1 char
    teks.push_str("Rust");   // Tambah &str

    // 4. Menggabungkan slice/array string dengan pemisah
    let buah = ["Apel", "Jeruk", "Mangga"];
    let kalimat = buah.join(", "); // "Apel, Jeruk, Mangga"

    // 5. Mengulang string sebanyak N kali
    let tawa = "ha".repeat(3); // "hahaha"
    println!("{teks} | {kalimat} | {tawa}");
}
```

### B. Memeriksa Isi String (`contains`, `starts_with`, `ends_with`, `is_empty`)
Semua method pemeriksaan ini bekerja langsung pada `&str` maupun `String` (berkat fitur *Deref Coercion* yang otomatis meminjam `String` sebagai `&str`), tanpa menyalin atau mengubah isi teksnya:
```rust
fn main() {
    let file = "laporan_keuangan_2026.csv";

    println!("Kosong? {}", file.is_empty());                    // false
    println!("Awalan 'laporan'? {}", file.starts_with("laporan")); // true
    println!("Akhiran '.csv'? {}", file.ends_with(".csv"));     // true
    println!("Ada '2026'? {}", file.contains("2026"));          // true
    println!("Sama tanpa case? {}", "RuSt".eq_ignore_ascii_case("rust")); // true
}
```

### C. Membersihkan & Mengubah Case (`trim`, `strip_prefix`, `replace`)
Penting: `.trim()` dan `.strip_prefix()` **tidak mengubah string asli** — keduanya mengembalikan irisan `&str` baru yang sangat ringan (tanpa alokasi Heap baru), sedangkan `.replace()` mengembalikan `String` baru karena ada karakter yang diganti.
```rust
fn main() {
    let kotor = "   \t Halo   Dunia \n  ";
    println!("'{}'", kotor.trim());       // "Halo   Dunia"
    println!("'{}'", kotor.trim_start()); // Hapus spasi kiri saja
    println!("'{}'", kotor.trim_end());   // Hapus spasi kanan saja

    let url = "/api/v1/users/";
    println!("{}", url.trim_matches('/')); // "api/v1/users"

    // Menghapus awalan/akhiran secara aman (mengembalikan Option<&str>):
    let tag = "#rustlang";
    let tanpa_pagar = tag.strip_prefix('#').unwrap_or(tag); // "rustlang"
    println!("Tanpa pagar: {tanpa_pagar}");

    let teks = "saya suka kopi, kopi itu enak";
    println!("{}", teks.replace("kopi", "teh"));     // Ganti semua kemunculan
    println!("{}", teks.replacen("kopi", "teh", 1)); // Ganti hanya 1x
}
```

### D. Memecah String (`split`, `split_once`, `split_whitespace`, `lines`)
Pilih pemecah yang tepat sesuai kasus:
- **`.split(',')`**: memecah setiap kali bertemu koma (kalau ada dua koma berurutan `,,`, akan ada item kosong `""`).
- **`.split_once('=')`**: membelah **tepat 1 kali** di kemunculan pertama — jauh lebih aman untuk format `KEY=VALUE` yang nilainya sendiri mungkin mengandung tanda `=` (seperti token base64 atau query URL).
- **`.split_whitespace()`**: memecah berdasarkan spasi, tab (`\t`), atau baris baru dan otomatis membuang spasi berlebih.
- **`.lines()`**: memecah per baris dan otomatis menangani perbedaan akhiran baris `\n` (Linux/macOS) maupun `\r\n` (Windows).
```rust
fn main() {
    // 1. split biasa
    let csv = "andi,budi,citra";
    let nama: Vec<&str> = csv.split(',').collect(); // ["andi", "budi", "citra"]
    println!("Nama: {:?}", nama);

    // 2. split_once — membelah tepat 1x di pemisah pertama (ideal untuk key=value!)
    let env = "DATABASE_URL=postgres://user:pass@localhost/db";
    if let Some((kunci, nilai)) = env.split_once('=') {
        println!("Key: {kunci}, Value: {nilai}");
    }

    // 3. split_whitespace — membelah berdasarkan spasi/tab/newline berapapun jumlahnya
    let acak = "  belajar   rust \t sangat   seru  ";
    let kata: Vec<&str> = acak.split_whitespace().collect();
    println!("Kata: {:?}", kata);

    // 4. lines — memecah teks multi-baris (otomatis menangani \n dan \r\n Windows!)
    let catatan = "baris 1\nbaris 2\r\nbaris 3";
    for (i, baris) in catatan.lines().enumerate() {
        println!("{}: {baris}", i + 1);
    }
}
```

### E. Mengakses Karakter & UTF-8
Di banyak bahasa lain, `teks[0]` mengambil huruf pertama. **Rust melarang `teks[0]`** untuk mencegah bug serius pada teks UTF-8!
Kenapa? Karena satu huruf ASCII (`'H'`) memakan **1 byte**, huruf beraksen (`'é'`) memakan **2 byte**, dan emoji (`'🦀'`) memakan **4 byte**.
- `.len()` menghitung **jumlah byte**, bukan jumlah huruf!
- `.chars()` memecah teks berdasarkan **huruf/karakter Unicode asli** (`char`).

> [!WARNING]
> Pada string `"Halo 🦀"`, `.len()` bernilai **9** (5 huruf + spasi = 5 byte + 4 byte emoji), sedangkan `.chars().count()` bernilai **6**. Mengiris byte tepat di tengah karakter multi-byte (misal `&teks[0..7]`) akan menyebabkan **panic** saat runtime! Selalu gunakan `.chars()` jika berurusan dengan karakter non-ASCII.

```rust
fn main() {
    let teks = "Halo 🦀";
    println!("Byte len: {}, Char count: {}", teks.len(), teks.chars().count());

    // Ambil karakter dengan aman:
    println!("Huruf ke-5: {:?}", teks.chars().nth(5)); // Some('🦀')
    let tiga_huruf: String = teks.chars().take(3).collect(); // "Hal"
    let terbalik: String = teks.chars().rev().collect();     // "🦀 olaH"
    println!("{tiga_huruf} | {terbalik}");
}
```

### F. Parsing & Optimasi Kapasitas (`String::with_capacity`)
- **`.parse::<T>()`** mengubah teks menjadi angka/boolean (`Result`).
- **`String::with_capacity(n)`** memesan ruang memori di Heap sejak awal. Saat membangun string besar di dalam loop, ini mencegah Rust berulang-ulang memindahkan & memperbesar kapasitas memori (jauh lebih cepat!).
```rust
fn main() {
    // String <-> Angka
    let angka: i32 = "42".parse().expect("Bukan angka");
    let pad_nol = format!("{:04}", 7); // "0007"
    println!("Angka: {angka}, Pad: {pad_nol}");

    // Alokasi awal di Heap untuk loop besar agar terhindar dari realokasi berulang:
    let mut output = String::with_capacity(1024);
    for i in 1..=5 {
        output.push_str(&format!("Item-{i}\n"));
    }
    print!("{output}");
}
```

---

<div align="center">

⬅️ [Bab 06: Proyek Mini](../06-proyek-mini-dan-tantangan/tantangan-akhir.md) · [📝 Kerjakan Soal Bab 07](./soal.md) · ➡️ [Bab 08: Kompilasi, Literal & Operator](../08-kompilasi-komentar-literal-operator-dan-format/materi.md)

</div>
