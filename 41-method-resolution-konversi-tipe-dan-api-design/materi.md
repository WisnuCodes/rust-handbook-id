[🏠 Daftar Isi](../README.md) · [⬅️ Bab 40](../40-klinik-error-compiler-split-borrowing-dan-struktur-rekursif/materi.md) · [📝 Latihan Soal Bab 41](./soal.md)

# 🧭 Bab 41: *Method Resolution*, Konversi Tipe, & Pola Desain API Idiomatis

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan seri penguasaan inti dari [Bab 40](../40-klinik-error-compiler-split-borrowing-dan-struktur-rekursif/materi.md)** serta menyatukan konsep trait `Deref`/`From`/`AsRef`/`Drop` dari [Bab 14](../14-trait-standar-dan-operator-overloading/materi.md) & [Bab 16](../16-trait-lanjutan-deref-dan-arsitektur-modul/materi.md). Berikutnya di [Bab 42](../42-membaca-docs-rs-debugging-dan-rust-mindset/materi.md), kita melatih kemandirian membaca `docs.rs` & mindset Rust.
>
> **Fokus Pembahasan:**  
> Bab ini menjawab pertanyaan yang paling sering membuat pembelajar bingung saat membaca dan menulis kode Rust idiomatis: **bagaimana `.method()` menemukan targetnya (`Auto-Ref` / `Auto-Deref`)**, **kapan memilih `Into`, `AsRef`, atau `ToOwned`**, serta **pola API terbaik sehari-hari** (`Builder Pattern`, `#[non_exhaustive]`, `#[must_use]`, dan *RAII Scope Guard*).

---

## 1. Bagaimana *Method Resolution* (`x.method()`) Bekerja?

Pernah bertanya-tanya kenapa kita bisa memanggil `.len()` pada `String`, `&String`, `Box<String>`, bahkan `&&Box<String>` tanpa menulis `(*(*x)).len()`?

Saat bertemu `x.method()`, compiler `rustc` melakukan urutan pencarian otomatis:
1. Cek apakah tipe `T` punya method `method(self)` / `(&self)` / `(&mut self)`.
2. Jika tidak ketemu, coba tambahkan **Auto-Ref**: cek `&T` lalu `&mut T`.
3. Jika masih tidak ketemu, lakukan **Auto-Deref** (`*x` melalui trait `Deref` hingga ke targetnya, misal `Box<String>` ➔ `String` ➔ `str`), lalu ulangi langkah 1–2 pada setiap lapisan deref!

```rust
use std::ops::Deref;

struct Pembungkus(String);

impl Deref for Pembungkus {
    type Target = String;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn main() {
    let p = Pembungkus(String::from("  rustacean  "));
    let ref_p = &&&p;

    // Auto-deref berantai: `&&&Pembungkus` -> `Pembungkus` -> `String` -> `str` -> `.trim()`!
    println!("Hasil auto-deref: '{}'", ref_p.trim());
}
```

---

## 2. Pohon Keputusan Konversi Tipe (`From`, `AsRef`, `Borrow`, `ToOwned`)

Jangan menebak-nebak saat mendesain parameter fungsi atau mengonversi nilai. Ikuti panduan keputusan ini:

| Tujuan Konversi / Parameter | Pilihan Idiomatis | Alasan |
| :--- | :--- | :--- |
| Parameter hanya **membaca** string / slice | **`&str`** / **`&[T]`** (bukan `&String` / `&Vec<T>`) | Berkat *Deref Coercion*, `&String` dan `&str` sama-sama diterima tanpa konversi |
| Parameter butuh **path file** atau slice fleksibel | **`impl AsRef<Path>`** / **`impl AsRef<str>`** | Pemanggil bisa langsung kirim `"file.txt"`, `String`, `PathBuf`, atau `&Path` |
| Parameter butuh **memiliki** (`String` milik sendiri) | **`impl Into<String>`** (atau `String` langsung jika jelas) | Bisa menerima `"teks"` (`&str`) *maupun* `String` tanpa alokasi dobel jika pemanggil sudah punya `String` |
| Mengubah tipe pinjaman menjadi versi **owned** | **`.to_owned()`** | Lebih eksplisit daripada `.to_string()` saat mengubah `&str` ➔ `String` atau `&[T]` ➔ `Vec<T>` |
| Mencari key pinjaman di `HashMap<String, V>` | Trait **`Borrow<str>`** (sudah diimplementasi otomatis) | Membolehkan `map.get("kunci")` tanpa membuat `String` sementara |

```rust
use std::path::Path;

// `AsRef<Path>` menerima `&str`, `String`, `&Path`, dan `PathBuf` sekaligus!
fn cek_ekstensi<P: AsRef<Path>>(jalur: P) -> bool {
    jalur.as_ref().extension().and_then(|e| e.to_str()) == Some("rs")
}

// `impl Into<String>` fleksibel untuk `&str` maupun `String`
fn sapa(nama: impl Into<String>) -> String {
    format!("Selamat datang, {}!", nama.into())
}

fn main() {
    println!("main.rs valid? {}", cek_ekstensi("src/main.rs"));
    println!("Cargo.toml valid? {}", cek_ekstensi(String::from("Cargo.toml")));
    println!("{}", sapa("Budi"));
    println!("{}", sapa(String::from("Sari")));
}
```

---

## 3. Dua Gaya *Builder Pattern* + *Struct Update Syntax*

Saat sebuah struct punya banyak field opsional, Rust **tidak punya default parameter atau named arguments** di fungsi. Solusi idiomatisnya ada dua:

1. **Untuk struct konfigurasi transparan (semua field `pub`):** cukup implementasikan `Default` dan gunakan *Struct Update Syntax* `..Default::default()`.
2. **Untuk konfigurasi kompleks dengan validasi:** gunakan **Builder Pattern** (*consuming* `mut self -> Self` untuk chaining satu baris, atau `&mut self -> &mut Self` jika dipakai dalam blok `if`).

```rust
#[derive(Debug)]
struct KonfigServer {
    host: String,
    port: u16,
    tls: bool,
}

impl Default for KonfigServer {
    fn default() -> Self {
        Self {
            host: String::from("127.0.0.1"),
            port: 8080,
            tls: false,
        }
    }
}

struct ServerBuilder {
    konfig: KonfigServer,
}

impl ServerBuilder {
    fn new() -> Self {
        Self {
            konfig: KonfigServer::default(),
        }
    }

    // Consuming Builder (`mut self -> Self`) cocok untuk chaining ringkas
    fn port(mut self, port: u16) -> Self {
        self.konfig.port = port;
        self
    }

    fn aktifkan_tls(mut self) -> Self {
        self.konfig.tls = true;
        self
    }

    fn build(self) -> Result<KonfigServer, &'static str> {
        if self.konfig.port == 0 {
            return Err("Port tidak boleh 0");
        }
        Ok(self.konfig)
    }
}

fn main() {
    // Gaya 1: Struct Update Syntax (ringkas!)
    let dev = KonfigServer {
        port: 3000,
        ..Default::default()
    };

    // Gaya 2: Builder dengan validasi
    let prod = ServerBuilder::new().port(443).aktifkan_tls().build().unwrap();
    assert_eq!(dev.host, "127.0.0.1");
    println!("Dev: {:?}\nProd: {:?}", dev, prod);
}
```

---

## 4. `#[non_exhaustive]`, `#[must_use]`, & *RAII Scope Guard*

Tiga idiom kecil yang membuat kualitas API library-mu langsung naik ke level crate standar produksi:

1. **`#[non_exhaustive]`:** dipasang pada `pub enum` atau `pub struct` di library publik agar pengguna **wajib menyertakan lengan `_ => ...`** pada `match`. Dengan begitu, jika kamu menambah varian error baru di versi minor berikutnya, kode pengguna tidak mengalami *compile break*!
2. **`#[must_use = "..."]`:** compiler akan mengeluarkan peringatan jika pemanggil lupa memakai nilai return fungsi (misalnya lupa mengecek status `bool` atau menyimpan objek guard).
3. **RAII Scope Guard:** memanfaatkan `Drop` untuk menjamin aksi cleanup/rollback selalu dijalankan saat fungsi selesai — **meskipun keluar dini lewat `?` atau terjadi `panic!`**:

```rust
#[non_exhaustive]
#[derive(Debug)]
pub enum StatusKoneksi {
    Terhubung,
    Terputus,
}

#[must_use = "Guard harus diikat ke variabel (`let _g = ...`) agar cleanup berjalan di akhir scope"]
struct TransaksiGuard<'a> {
    nama: &'a str,
    selesai: bool,
}

impl<'a> TransaksiGuard<'a> {
    fn mulai(nama: &'a str) -> Self {
        println!("[MULAI] Transaksi '{}'", nama);
        Self { nama, selesai: false }
    }

    fn commit(mut self) {
        println!("[COMMIT] Transaksi '{}' berhasil disimpan!", self.nama);
        self.selesai = true;
    }
}

impl Drop for TransaksiGuard<'_> {
    fn drop(&mut self) {
        if !self.selesai {
            println!("[ROLLBACK OTOMATIS] Transaksi '{}' dibatalkan!", self.nama);
        }
    }
}

fn proses_gagal_di_tengah() -> Result<(), &'static str> {
    let _guard = TransaksiGuard::mulai("Transfer Saldo");
    Err("Saldo tidak cukup!")?; // Keluar dini lewat `?` -> Drop otomatis me-rollback!
    Ok(())
}

fn main() {
    let _ = proses_gagal_di_tengah();

    let sukses = TransaksiGuard::mulai("Update Profil");
    sukses.commit();
}
```

---

<div align="center">

⬅️ [Bab 40: Klinik Error Compiler, Split Borrowing & Struktur Rekursif](../40-klinik-error-compiler-split-borrowing-dan-struktur-rekursif/materi.md) · [📝 Kerjakan Soal Bab 41](./soal.md) · [Bab 42: Membaca `docs.rs`, Debugging & Rust Mindset ➡️](../42-membaca-docs-rs-debugging-dan-rust-mindset/materi.md)

</div>
