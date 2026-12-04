[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 41](./materi.md)

# 📝 Soal Latihan Bab 41: *Method Resolution*, Konversi Tipe, & Pola Desain API

**Daftar Progres:**
- [ ] Soal 1 — Parameter Fleksibel dengan `&str`, `AsRef<Path>`, & `impl Into<String>` (`🟢 Mudah`)
- [ ] Soal 2 — *Auto-Deref Coercion* pada Smart Wrapper Custom (`🟡 Menengah`)
- [ ] Soal 3 — *Consuming Builder Pattern* dengan Validasi (`🟡 Menengah`)
- [ ] Soal 4 — *RAII Scope Guard* Penghitung Durasi Eksekusi Blok (`🟡 Menengah`)
- [ ] Soal 5 — Menentukan Fungsi `#[non_exhaustive]` & `#[must_use]` (`🟢 Mudah`)

---

## Soal 1 (`🟢 Mudah`) — Mendesain Parameter Fungsi yang Paling Fleksibel

Buat dua fungsi idiomatis:
1. `fn apakah_file_markdown<P: AsRef<std::path::Path>>(p: P) -> bool` yang memeriksa apakah ekstensi file adalah `"md"`.
2. `fn buat_judul(teks: impl Into<String>) -> String` yang mengembalikan teks dengan prefiks `"[DOC] "`.

Uji di `main()` dengan `&str`, `String`, dan `std::path::PathBuf`!

<details><summary>💡 Petunjuk</summary>

`p.as_ref().extension().and_then(|e| e.to_str()) == Some("md")`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
use std::path::{Path, PathBuf};

fn apakah_file_markdown<P: AsRef<Path>>(p: P) -> bool {
    p.as_ref().extension().and_then(|e| e.to_str()) == Some("md")
}

fn buat_judul(teks: impl Into<String>) -> String {
    format!("[DOC] {}", teks.into())
}

fn main() {
    assert!(apakah_file_markdown("README.md"));
    assert!(apakah_file_markdown(PathBuf::from("bab41/materi.md")));
    assert!(!apakah_file_markdown(String::from("main.rs")));

    println!("{}", buat_judul("Panduan Rust"));
    println!("{}", buat_judul(String::from("Seri Lanjutan")));
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Membuktikan Rantai *Auto-Deref* Method Resolution

Buat `struct TeksRahasia(String)` yang mengimplementasikan `std::ops::Deref<Target = str>`. Di `main()`, bungkus nilainya ke `Box::new(TeksRahasia(String::from("Rustacean")))`, lalu panggil `.to_uppercase()` langsung pada referensi `&&Box<TeksRahasia>`!

<details><summary>💡 Petunjuk</summary>

Dengan `impl Deref for TeksRahasia { type Target = str; fn deref(&self) -> &str { &self.0 } }`, compiler otomatis melepaskan `&` ➔ `Box` ➔ `TeksRahasia` ➔ `str` untuk menemukan method `.to_uppercase()`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::ops::Deref;

struct TeksRahasia(String);

impl Deref for TeksRahasia {
    type Target = str;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn main() {
    let kotak = Box::new(TeksRahasia(String::from("Rustacean")));
    let ref_ganda = &&kotak;

    // Method Resolution melakukan auto-deref berlapis hingga ke `str::to_uppercase`!
    println!("Huruf besar: {}", ref_ganda.to_uppercase());
}
```
</details>

---

## Soal 3 (`🟡 Menengah`) — *Consuming Builder* untuk `HttpRequest`

Buat `struct HttpRequest { method: String, url: String, timeout_ms: u64 }` dan `struct RequestBuilder` dengan method:
- `RequestBuilder::get(url: impl Into<String>) -> Self` (default `timeout_ms = 5000`)
- `fn timeout_ms(mut self, ms: u64) -> Self`
- `fn build(self) -> Result<HttpRequest, &'static str>` (gagal jika `url` kosong atau `timeout_ms == 0`).

<details><summary>💡 Petunjuk</summary>

Simpan field target di dalam `RequestBuilder`, mutasi lewat `mut self`, lalu validasi sebelum mengembalikan `Ok(HttpRequest { ... })`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
#[derive(Debug)]
struct HttpRequest {
    method: String,
    url: String,
    timeout_ms: u64,
}

struct RequestBuilder {
    method: String,
    url: String,
    timeout_ms: u64,
}

impl RequestBuilder {
    fn get(url: impl Into<String>) -> Self {
        Self {
            method: String::from("GET"),
            url: url.into(),
            timeout_ms: 5000,
        }
    }

    fn timeout_ms(mut self, ms: u64) -> Self {
        self.timeout_ms = ms;
        self
    }

    fn build(self) -> Result<HttpRequest, &'static str> {
        if self.url.trim().is_empty() {
            return Err("URL tidak boleh kosong");
        }
        if self.timeout_ms == 0 {
            return Err("Timeout harus > 0");
        }
        Ok(HttpRequest {
            method: self.method,
            url: self.url,
            timeout_ms: self.timeout_ms,
        })
    }
}

fn main() {
    let req = RequestBuilder::get("https://example.com")
        .timeout_ms(2500)
        .build()
        .unwrap();
    println!("Request siap: {:?} {} ({}ms)", req.method, req.url, req.timeout_ms);
}
```
</details>

---

## Soal 4 (`🟡 Menengah`) — *RAII Scope Guard* Pencatat Waktu Otomatis

Buat `#[must_use]` `struct TimerGuard<'a> { label: &'a str, mulai: std::time::Instant }`. Saat `TimerGuard::mulai(label)` dipanggil, catat `Instant::now()`. Di `impl Drop`, cetak durasi elapsed dalam mikrodetik. Uji pada fungsi yang memakai `?` untuk keluar lebih awal agar terbukti `Drop` tetap berjalan!

<details><summary>💡 Petunjuk</summary>

Ingat: beri nama variabel guard `let _timer = TimerGuard::mulai("...");` (bukan `let _ = ...` karena `let _ =` langsung me-drop nilai di baris yang sama!).

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
use std::time::Instant;

#[must_use = "Simpan guard ke variabel bernama (misal `let _g = ...`) agar aktif hingga akhir scope"]
struct TimerGuard<'a> {
    label: &'a str,
    mulai: Instant,
}

impl<'a> TimerGuard<'a> {
    fn mulai(label: &'a str) -> Self {
        Self {
            label,
            mulai: Instant::now(),
        }
    }
}

impl Drop for TimerGuard<'_> {
    fn drop(&mut self) {
        println!(
            "[TIMER] '{}' selesai dalam {} us",
            self.label,
            self.mulai.elapsed().as_micros()
        );
    }
}

fn kerja_cepat(gagal: bool) -> Result<(), &'static str> {
    let _timer = TimerGuard::mulai("Proses Data");
    if gagal {
        return Err("Berhenti di tengah jalan");
    }
    Ok(())
}

fn main() {
    let _ = kerja_cepat(true);
    let _ = kerja_cepat(false);
}
```
</details>

---

## Soal 5 (`🟢 Mudah`) — Peran `#[non_exhaustive]` & `#[must_use]`

Jawab dua pertanyaan singkat ini:
1. Mengapa `let _ = TimerGuard::mulai("uji");` **salah** saat memakai RAII guard, sedangkan `let _guard = TimerGuard::mulai("uji");` **benar**?
2. Apa efek atribut `#[non_exhaustive]` pada `pub enum ErrorApi` bagi pengguna crate eksternal?

<details><summary>💡 Petunjuk</summary>

`_` (tanpa huruf setelahnya) tidak mengikat nilai ke variabel sehingga langsung di-drop pada `;`, berbeda dengan `_nama`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

1. **`let _ = ...` langsung membuang (drop) nilai di titik koma `;` baris itu juga**, sehingga guard belum sempat menjaga blok kode di bawahnya. Sebaliknya, `let _guard = ...` tetap hidup hingga akhir scope `}` baru di-drop!
2. Pengguna crate eksternal **diwajibkan menyertakan cabang wildcard `_ => ...`** di setiap `match` pada `ErrorApi`, sehingga penambahan varian error baru di versi minor library tidak mematahkan kompilasi kode pengguna (*SemVer-safe*).

</details>

---

<div align="center">

⬅️ [Kembali ke Materi Bab 41](./materi.md) · [🏠 Daftar Isi](../README.md)

</div>
