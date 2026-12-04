[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 36](./materi.md)

# 📝 Soal Latihan Bab 36: Edition 2024, Cancellation Safety, & `rustls` / QUIC

**Daftar Progres:**
- [ ] Soal 1 — Menggunakan `AsyncFn` Closure di Rust Edition 2024 (`🟡 Menengah`)
- [ ] Soal 2 — Memperbaiki Error Lifetime Return dengan `+ use<'a>` (`🟡 Menengah`)
- [ ] Soal 3 — Menggunakan `#[expect(...)]` dan `Waker::noop()` (`🟢 Mudah`)
- [ ] Soal 4 — Identifikasi Operasi *Cancel-Safe* vs *Non-Cancel-Safe* (`🟡 Menengah`)
- [ ] Soal 5 — Konfigurasi `rustls` Bebas OpenSSL & Keunggulan QUIC (`🟢 Mudah`)

---

## Soal 1 (`🟡 Menengah`) — Fungsi Generik Penerima `AsyncFn`

Buat fungsi `async fn hitung_dengan<F: AsyncFn(i32, i32) -> i32>(a: i32, b: i32, op: F) -> i32` yang memanggil `op(a, b).await`. Di `main()`, panggil menggunakan `async |x, y| x + y + offset` (menangkap `let offset = 5;` dari lingkungan luar!) dan jalankan dengan helper polling `Waker::noop()`.

<details><summary>💡 Petunjuk</summary>

`Waker::noop()` (stabil sejak Rust 1.85) menyediakan waker tanpa alokasi untuk future sinkron/instan di unit test!

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn hitung_dengan<F: AsyncFn(i32, i32) -> i32>(a: i32, b: i32, op: F) -> i32 {
    op(a, b).await
}

fn jalankan_instan<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    match fut.as_mut().poll(&mut cx) {
        Poll::Ready(hasil) => hasil,
        Poll::Pending => panic!("Future harus langsung Ready"),
    }
}

fn main() {
    let offset = 5;
    let total = jalankan_instan(hitung_dengan(10, 20, async |x, y| x + y + offset));
    println!("Total AsyncFn: {}", total);
    assert_eq!(total, 35);
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — *Precise Capturing* `+ use<'a>` untuk Menghindari Pinjaman Berlebih

Fungsi di bawah ini akan meminjam `keyword` jika tidak diberi `+ use<'a>`:
Buat `fn cari_kata<'a>(kalimat: &'a [&'a str], keyword: &str) -> impl Iterator<Item = &'a str> + use<'a>` yang menyalin `keyword.to_string()` ke dalam closure `filter(move |...| ...)` sehingga variabel lokal `keyword` dapat langsung dihapus (*drop*) setelah memanggil `cari_kata`, sementara iterator-nya tetap dipakai!

<details><summary>💡 Petunjuk</summary>

Di Edition 2024, menambahkan `+ use<'a>` pada return type memberi tahu compiler bahwa iterator hasil hanya bergantung pada `'a` (`kalimat`), bukan lifetime milik `keyword`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
fn cari_kata<'a>(
    kalimat: &'a [&'a str],
    keyword: &str,
) -> impl Iterator<Item = &'a str> + use<'a> {
    let kunci = keyword.to_string();
    kalimat.iter().copied().filter(move |baris| baris.contains(&kunci))
}

fn main() {
    let log = ["INFO ok", "ERR timeout", "INFO ready", "ERR disk"];
    let iter = {
        let cari = String::from("ERR");
        cari_kata(&log, &cari)
    }; // `cari` sudah di-drop di sini!

    let errors: Vec<_> = iter.collect();
    println!("Baris error: {:?}", errors);
    assert_eq!(errors, vec!["ERR timeout", "ERR disk"]);
}
```
</details>

---

## Soal 3 (`🟢 Mudah`) — Penggunaan `#[expect(unused_mut)]` dengan Tepat

Tulis fungsi `main()` dengan sebuah variabel `#[expect(unused_mut)] let mut nilai = 100;` lalu cetak `nilai` tanpa memutasinya, sehingga compiler mengonfirmasi bahwa ekspektasi lint tersebut benar-benar terpenuhi tanpa menghasilkan warning build.

<details><summary>💡 Petunjuk</summary>

Berbeda dengan `#[allow]`, `#[expect]` akan gagal dengan warning *unfulfilled lint expectation* jika nanti kamu mengubah `nilai` (menjadikannya tidak lagi `unused_mut`).

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
fn main() {
    #[expect(unused_mut)]
    let mut nilai = 100;
    println!("Nilai: {}", nilai);
}
```
</details>

---

## Soal 4 (`🟡 Menengah`) — Evaluasi *Cancellation Safety* di `tokio::select!`

Perhatikan skenario berikut di dalam loop `tokio::select!`:
```rust,ignore
tokio::select! {
    Ok(()) = socket.read_exact(&mut header_4_byte) => { /* proses */ }
    _ = shutdown.cancelled() => break,
}
```
Mengapa `socket.read_exact(&mut header_4_byte)` **berbahaya** langsung diletakkan di cabang `tokio::select!`, dan bagaimana cara memperbaikinya?

<details><summary>💡 Petunjuk</summary>

Pikirkan apa yang terjadi jika `read_exact` baru menerima 2 dari 4 byte tepat sebelum `shutdown.cancelled()` aktif dan cabang `read_exact` ter-drop.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

1. **`read_exact` TIDAK *cancel-safe*:** jika sudah membaca 2 byte pertama lalu `shutdown` atau cabang lain di `select!` selesai lebih dulu, future `read_exact` langsung di-drop sehingga 2 byte tersebut **hilang permanen** dan aliran paket menjadi korup jika koneksi dilanjutkan.
2. **Perbaikan:** simpan buffer (`BytesMut` / `Vec<u8>`) **di luar `select!`** dan gunakan metode yang cancel-safe seperti `socket.read_buf(&mut buffer)` di dalam cabang `select!`, baru cek apakah `buffer.len() >= 4` setelah `read_buf` selesai.

</details>

---

## Soal 5 (`🟢 Mudah`) — Keuntungan `rustls` & QUIC (`quinn`)

Sebutkan:
1. Dua keuntungan menggunakan **`rustls`** dibanding OpenSSL C (`native-tls`) saat melakukan cross-compile & containerize binary Rust.
2. Satu masalah TCP klasik yang berhasil diselesaikan oleh **QUIC** (`quinn`).

<details><summary>💡 Petunjuk</summary>

Ingat masalah dependensi sistem `.so` / `libssl-dev` saat build Docker `musl`, serta masalah *Head-of-Line Blocking* di TCP.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

1. **`rustls`** ditulis 100% dalam Rust yang *memory-safe* (mengurangi risiko kerentanan memori seperti OpenSSL C) dan **tidak membutuhkan library C eksternal (`libssl-dev` / `openssl`)**, sehingga sangat mudah di-cross-compile ke binary statis `musl` atau Alpine/scratch Docker image.
2. **QUIC** menghilangkan masalah **TCP Head-of-Line Blocking** antar-stream (hilangnya 1 paket di satu stream tidak menghentikan stream independen lain) sekaligus mendukung enkripsi bawaan dan *0-RTT reconnect*.

</details>

---

<div align="center">

⬅️ [Kembali ke Materi Bab 36](./materi.md) · [🏠 Daftar Isi](../README.md)

</div>
