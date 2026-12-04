[🏠 Daftar Isi](../README.md) · [⬅️ Bab 35](../35-verifikasi-loom-kani-embedded-polars-dan-wgpu/materi.md) · [📝 Latihan Soal Bab 36](./soal.md)

# 🆕 Bab 36: Rust Edition 2024, Async Cancellation Safety, & `rustls` / QUIC

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 35](../35-verifikasi-loom-kani-embedded-polars-dan-wgpu/materi.md)** sekaligus memperbarui topik `tokio::select!` dari [Bab 18](../18-concurrency-lanjutan-dan-async-praktis/materi.md) & graceful shutdown di [Bab 23](../23-testing-lanjutan-dan-async-ekosistem/materi.md) ke standar **Edition 2024**. Setelah ini, kita melengkapi otomasi C/C++ interop & CI/CD di [Bab 37](../37-cxx-bindgen-asm-build-speed-dan-cicd/materi.md).
>
> **Fokus Pembahasan:**  
> Bab ini membahas fitur-fitur modern bahasa Rust di **Edition 2024** (`AsyncFn`, *Precise Capturing* `use<'a>`, `#[expect]`, `unsafe extern`), konsep krusial **Async Cancellation Safety** di `tokio::select!`, serta standar jaringan aman modern dengan **`rustls`** dan **QUIC (`quinn`)**.

---

## 1. Fitur Penting Rust Edition 2024 & Rust Modern

Selain aturan `#[unsafe(no_mangle)]` yang dibahas di [Bab 28](../28-binding-lintas-bahasa-docker-dan-security/materi.md), Edition 2024 (dan rilis Rust 1.81–1.85) membawa empat peningkatan besar yang sering muncul di codebase baru:

### A. `AsyncFn`, `AsyncFnMut`, & `AsyncFnOnce` (*Async Closures*)
Dulu, menerima closure async yang bisa meminjam dari closure-nya sendiri cukup rumit. Kini kita punya trait bawaan **`AsyncFn`**:

```rust
use std::future::Future;

async fn jalankan_async_cb<F>(cb: F)
where
    F: AsyncFn(i32) -> i32,
{
    let hasil = cb(21).await;
    println!("Hasil AsyncFn: {}", hasil);
}

// Untuk menjalankan `Future` sederhana di contoh tanpa Tokio, kita pakai polling minimal:
fn poll_siap<F: Future>(fut: F) -> F::Output {
    use std::task::{Context, Poll, Waker};
    let mut fut = std::pin::pin!(fut);
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    match fut.as_mut().poll(&mut cx) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("Contoh ini hanya untuk future langsung siap"),
    }
}

fn main() {
    let pengali = 2;
    poll_siap(jalankan_async_cb(async |x| x * pengali));
}
```

### B. *Precise Capturing* (`impl Trait + use<'a>`)
Di **Edition 2024**, setiap `-> impl Trait` secara default menangkap **semua** parameter lifetime di fungsi (`'a`, `'b`, dst.). Jika kita ingin menyatakan secara spesifik bahwa return value hanya meminjam `'a` dan *tidak* meminjam parameter `&_`, tambahkan `+ use<'a>`:

```rust
// `filter_prefix` hanya bergantung pada lifetime `'a` dari `data`,
// sehingga `prefix` sementara bisa langsung di-drop setelah pemanggilan!
fn ambil_yang_cocok<'a>(
    data: &'a [&'a str],
    prefix: &str,
) -> impl Iterator<Item = &'a str> + use<'a> {
    let cocok = prefix.to_string();
    data.iter().copied().filter(move |s| s.starts_with(&cocok))
}

fn main() {
    let kata = ["rust_core", "go_net", "rust_async"];
    let iter = {
        let sementara = String::from("rust_");
        ambil_yang_cocok(&kata, &sementara)
        // `sementara` langsung di-drop di sini, namun `iter` TETAP valid!
    };
    let hasil: Vec<_> = iter.collect();
    println!("Hasil precise capturing: {:?}", hasil);
}
```

### C. `#[expect(lint)]`, `unsafe extern`, & `std::env::set_var`
- **`#[expect(unused_variables)]`:** jauh lebih baik daripada `#[allow(...)]`. Jika suatu saat variabel yang ditandai sudah terpakai (atau lint tidak relevan lagi), compiler akan memberi peringatan agar atribut usang tersebut dibersihkan!
- **`unsafe extern "C" { ... }`:** di Edition 2024, mendeklarasikan fungsi C eksternal wajib menandai blok `extern` sebagai `unsafe extern` (dan tiap fungsi yang aman dipanggil bisa diberi `safe fn ...`, sementara lainnya dianggap `unsafe`).
- **`std::env::set_var` & `remove_var` menjadi `unsafe`:** karena di Linux/Unix memodifikasi environment variable bersamaan dengan thread lain yang memanggil `getenv` bisa memicu *data race* / segfault di libc.

```rust
fn main() {
    // Compiler memverifikasi bahwa warning `dead_code` memang terjadi dan diizinkan di sini:
    #[expect(dead_code)]
    fn fungsi_cadangan() -> i32 {
        42
    }

    println!("Kompilasi Edition 2024 dengan #[expect] bersih!");
}
```

---

## 2. Async Cancellation Safety (`tokio::select!`)

Salah satu bug tersulit di backend async terjadi saat memakai `tokio::select!` ([Bab 18](../18-concurrency-lanjutan-dan-async-praktis/materi.md)): ketika **satu cabang selesai lebih dulu**, semua cabang lain **dibatalkan (*dropped*) di titik `.await` terakhirnya**!

Pertanyaannya: *apakah status data aman jika future tersebut di-drop di tengah jalan?*

| Operasi Async | Cancel-Safe? | Penjelasan & Risiko |
| :--- | :---: | :--- |
| `tokio::sync::mpsc::Receiver::recv()` | ✅ Ya | Jika dibatalkan, pesan **tidak diambil** dari channel; masih utuh untuk panggilan berikutnya |
| `tokio::io::AsyncReadExt::read_buf(&mut buf)` | ✅ Ya | Byte yang belum terbaca tetap di socket, byte yang sudah masuk ada di `buf` |
| `tokio::time::sleep(...)` | ✅ Ya | Aman dibatalkan kapan saja |
| `AsyncReadExt::read_exact(&mut buf)` | ❌ **Tidak!** | Jika sudah membaca 5 dari 10 byte lalu di-cancel `select!`, **5 byte pertama hilang!** |
| Mengambil baris/paket bertahap di dalam branch `select!` | ❌ **Tidak!** | State lokal setengah jalan terbuang saat branch di-drop |

### Solusi: `CancellationToken` & Memindahkan Operasi di Luar `select!`

```rust,ignore
use tokio_util::sync::CancellationToken;

async fn jalankan_worker(token: CancellationToken) {
    loop {
        tokio::select! {
            _ = token.cancelled() => {
                println!("Menerima sinyal batal, worker keluar bersih!");
                break;
            }
            // Operasi di cabang select harus cancel-safe!
            _ = tokio::time::sleep(std::time::Duration::from_secs(1)) => {
                println!("Detak worker...");
            }
        }
    }
}
```

> [!TIP]
> Selalu simpan *cursor / buffer pembacaan* (`BytesMut` / `BufReader`) **di luar** macro `tokio::select!`, atau bungkus task yang tidak cancel-safe ke dalam `tokio::spawn` terpisah lalu pantau `JoinHandle`-nya di dalam `select!`.

---

## 3. Transport Aman Modern: `rustls` & QUIC / HTTP/3 (`quinn`)

Di produksi modern, Rust semakin sering meninggalkan OpenSSL C demi implementasi murni Rust:

| Crate | Peran | Keunggulan Utama |
| :--- | :--- | :--- |
| **`rustls`** | Implementasi **TLS 1.2 & TLS 1.3** murni Rust (dipakai `reqwest`, `hyper`, `tokio-tungstenite`) | Bebas kerentanan memory safety C/OpenSSL (seperti *Heartbleed*), mudah di-cross-compile ke `musl` tanpa header `libssl-dev` |
| **`quinn`** | Implementasi protokol **QUIC** (RFC 9000) murni Rust berbasis `tokio` + `rustls` | Fondasi **HTTP/3**: koneksi aman terenkripsi bawaan, *0-RTT reconnect*, migrasi jaringan Wi-Fi↔4G mulus, dan bebas *Head-of-Line Blocking* antar stream |

```rust,ignore
// Contoh ringkas mengaktifkan `rustls` murni Rust di Cargo.toml tanpa OpenSSL C:
// reqwest = { version = "0.12", default-features = false, features = ["rustls-tls", "json"] }

// Dan pola konseptual server QUIC menggunakan `quinn`:
async fn terima_koneksi_quic(endpoint: quinn::Endpoint) {
    while let Some(incoming) = endpoint.accept().await {
        tokio::spawn(async move {
            if let Ok(conn) = incoming.await {
                println!("Terhubung QUIC dengan: {}", conn.remote_address());
                // `conn.accept_bi().await` membuka banyak stream paralel dalam 1 koneksi UDP!
            }
        });
    }
}
```

---

<div align="center">

⬅️ [Bab 35: Verifikasi (`loom`/`kani`), Embedded, Polars & `wgpu`](../35-verifikasi-loom-kani-embedded-polars-dan-wgpu/materi.md) · [📝 Kerjakan Soal Bab 36](./soal.md) · [Bab 37: C++ `cxx`/`bindgen`, `asm!`, Build Speed & CI/CD ➡️](../37-cxx-bindgen-asm-build-speed-dan-cicd/materi.md)

</div>
