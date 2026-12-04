[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 34](./materi.md)

# 📝 Soal Latihan Bab 34: `tower::Service`, `JoinSet`, `const` Evaluation, Orphan Rule, & PGO

**Daftar Progres:**
- [ ] Soal 1 — Lookup Table Bilangan Faktorial di Compile Time (`const fn`) (`🟢 Mudah–Menengah`)
- [ ] Soal 2 — Memvalidasi Konfigurasi Saat Kompilasi dengan Inline `const { ... }` (`🟡 Menengah`)
- [ ] Soal 3 — Mengatasi Orphan Rule untuk `Vec<i32>` Menggunakan Newtype (`🟢 Mudah`)
- [ ] Soal 4 — Simulasi Pipeline Middleware Pola `Service` Sederhana di `std` (`🟡 Menengah`)
- [ ] Soal 5 — Alur Build Optimasi PGO (`cargo-pgo`) & Fungsi `JoinSet` (`🟢 Mudah`)

---

## Soal 1 (`🟢 Mudah–Menengah`) — Lookup Table Faktorial `const fn`

Buat fungsi `const fn tabel_faktorial<const N: usize>() -> [u64; N]` yang mengisi array berisi `0!`, `1!`, ..., `(N-1)!` sepenuhnya saat kompilasi menggunakan loop `while`. Simpan hasilnya di `const FAKTORIAL: [u64; 10]` dan cetak nilai `FAKTORIAL[6]` di `main()`.

<details><summary>💡 Petunjuk</summary>

Inisialisasi `tabel[0] = 1`, lalu di loop `while i < N`, isi `tabel[i] = tabel[i - 1] * (i as u64)`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
const fn tabel_faktorial<const N: usize>() -> [u64; N] {
    let mut tabel = [1_u64; N];
    let mut i = 1;
    while i < N {
        tabel[i] = tabel[i - 1] * (i as u64);
        i += 1;
    }
    tabel
}

const FAKTORIAL: [u64; 10] = tabel_faktorial();

fn main() {
    println!("6! = {}", FAKTORIAL[6]);
    assert_eq!(FAKTORIAL[6], 720);
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Validasi Compile-Time dengan Inline `const { ... }`

Buat `const fn cek_port_valid(port: u16) -> u16` yang akan memanggil `panic!("Port tidak boleh < 1024")` jika `port < 1024`. Panggil fungsi ini di dalam blok inline `const { cek_port_valid(8080) }` di `main()` agar validasi berjalan saat kompilasi (bukan saat runtime).

<details><summary>💡 Petunjuk</summary>

`assert!(port >= 1024, "Port tidak boleh < 1024");` sudah didukung penuh di dalam `const fn`!

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
const fn cek_port_valid(port: u16) -> u16 {
    assert!(port >= 1024, "Port sistem tidak diizinkan (< 1024)");
    port
}

fn main() {
    // Jika diganti cek_port_valid(80), program GAGAL COMPILE!
    let port_server = const { cek_port_valid(8080) };
    println!("Port tervalidasi di compile time: {}", port_server);
}
```
</details>

---

## Soal 3 (`🟢 Mudah`) — Implementasi `Display` untuk `Vec<i32>` via Newtype

Karena `Display` dan `Vec<i32>` keduanya milik `std` (Orphan Rule melarang `impl Display for Vec<i32>`), buat Newtype `struct AngkaCsv(Vec<i32>);` yang mengimplementasikan `std::fmt::Display` agar tercetak sebagai `"1, 2, 3, 4"`.

<details><summary>💡 Petunjuk</summary>

Iterasi `self.0` dengan `.enumerate()`, lalu tulis `", "` sebelum elemen jika `idx > 0`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
use std::fmt;

struct AngkaCsv(Vec<i32>);

impl fmt::Display for AngkaCsv {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, n) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{}", n)?;
        }
        Ok(())
    }
}

fn main() {
    let data = AngkaCsv(vec![10, 20, 30, 40]);
    println!("CSV: {}", data);
}
```
</details>

---

## Soal 4 (`🟡 Menengah`) — Simulasi Pola Decorator Middleware (`Service`)

Untuk memahami cara kerja wrapping di `tower::Service` tanpa crate eksternal, buat trait `trait Handler { fn panggil(&self, req: &str) -> String; }`. Implementasikan dua struct:
1. `EchoHandler` (mengembalikan `format!("OK: {}", req)`).
2. `PrefixMiddleware<H: Handler> { prefix: &'static str, inner: H }` yang meneruskan panggilan ke `self.inner.panggil(req)` lalu membubuhkan `self.prefix` di depannya.

<details><summary>💡 Petunjuk</summary>

Ini adalah inti pola *decorator/layering* pada `tower::Service`: membungkus `inner: S` generik agar bisa ditumpuk bertingkat.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
trait Handler {
    fn panggil(&self, req: &str) -> String;
}

struct EchoHandler;
impl Handler for EchoHandler {
    fn panggil(&self, req: &str) -> String {
        format!("OK: {}", req)
    }
}

struct PrefixMiddleware<H> {
    prefix: &'static str,
    inner: H,
}

impl<H: Handler> Handler for PrefixMiddleware<H> {
    fn panggil(&self, req: &str) -> String {
        let hasil_dalam = self.inner.panggil(req);
        format!("{} {}", self.prefix, hasil_dalam)
    }
}

fn main() {
    let app = PrefixMiddleware {
        prefix: "[V1]",
        inner: EchoHandler,
    };
    println!("{}", app.panggil("GET /users"));
}
```
</details>

---

## Soal 5 (`🟢 Mudah`) — Konsep `JoinSet`, `io_uring`, & PGO

Jawab 3 pertanyaan singkat berikut:
1. Apa keuntungan `tokio::task::JoinSet` dibanding menyimpan task di `Vec<JoinHandle<_>>` atau tidak menyimpan handle sama sekali?
2. Mengapa `tokio::fs` tidak secepat jaringan `tokio::net` di Linux tanpa `io_uring`?
3. Sebutkan urutan 3 langkah dasar melakukan optimasi dengan `cargo-pgo`.

<details><summary>💡 Petunjuk</summary>

Ingat mekanisme pembatalan saat drop, *blocking thread pool* untuk file POSIX, serta fase `build` -> `run workload` -> `optimize`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

1. **`JoinSet::join_next()`** langsung mengembalikan hasil task mana pun yang **selesai lebih dulu** (tidak perlu menunggu urutan indeks), serta **otomatis membatalkan (*abort*) seluruh task anak jika `JoinSet` di-*drop*** sehingga mencegah *task leak*.
2. Operasi file POSIX biasa tidak mendukung non-blocking epoll, sehingga `tokio::fs` membungkusnya di *blocking thread pool* (`spawn_blocking`), berbeda dengan `io_uring` yang benar-benar asinkron di level kernel Linux.
3. Tiga langkah PGO: (1) `cargo pgo build` untuk menghasilkan binary berinstrumentasi, (2) jalankan binary tersebut dengan skenario beban kerja nyata untuk merekam `.profdata`, (3) `cargo pgo optimize` untuk mengompilasi binary final memakai profil eksekusi nyata tersebut.

</details>

---

<div align="center">

⬅️ [Kembali ke Materi Bab 34](./materi.md) · [🏠 Daftar Isi](../README.md)

</div>
