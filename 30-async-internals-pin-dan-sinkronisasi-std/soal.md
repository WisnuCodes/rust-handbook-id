[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 30](./materi.md)

# 📝 Soal Latihan Bab 30: Async Internals (`Future`, `Pin`) & Sinkronisasi `std`

**Daftar Progres:**
- [ ] Soal 1 — Implementasi Manual `Future` Penghitung Mundur (`🟡 Menengah`)
- [ ] Soal 2 — `std::pin::pin!` & Proteksi `!Unpin` dengan `PhantomPinned` (`🟡 Menengah`)
- [ ] Soal 3 — Producer-Consumer Sinyal Sederhana Menggunakan `Condvar` (`🟡 Menengah`)
- [ ] Soal 4 — Sinkronisasi Multi-Fase Worker Menggunakan `Barrier` (`🟢 Mudah–Menengah`)
- [ ] Soal 5 — Konfigurasi Global Thread-Safe dengan `OnceLock` (`🟢 Mudah`)

---

## Soal 1 (`🟡 Menengah`) — Manual `Future` `HitungMundur`

Buat struct `HitungMundur { sisa: u8 }` yang mengimplementasikan `std::future::Future<Output = &'static str>`:
- Setiap kali `poll()` dipanggil: jika `sisa == 0`, kembalikan `Poll::Ready("Meluncur!")`.
- Jika `sisa > 0`, kurangi `sisa -= 1`, panggil `cx.waker().wake_by_ref()` agar executor langsung men-jadwalkan ulang poll berikutnya, dan kembalikan `Poll::Pending`.

Jalankan memakai helper `block_on` sederhana di `main()`.

<details><summary>💡 Petunjuk</summary>

`HitungMundur` hanya berisi `u8` sehingga otomatis `Unpin`, jadi kamu bisa langsung memodifikasi `self.get_mut().sisa`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread;

struct HitungMundur {
    sisa: u8,
}

impl Future for HitungMundur {
    type Output = &'static str;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        if this.sisa == 0 {
            Poll::Ready("Meluncur!")
        } else {
            println!("T-{}", this.sisa);
            this.sisa -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

struct ThreadWaker(thread::Thread);
impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = std::pin::pin!(fut);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => thread::park(),
        }
    }
}

fn main() {
    let status = block_on(HitungMundur { sisa: 3 });
    println!("Status: {}", status);
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Membaca & Memperbarui Struct `!Unpin` dengan `Pin`

Buat struct `CatatanTerpin { isi: String, _pin: std::marker::PhantomPinned }`. Buat method `fn baca(self: Pin<&Self>) -> &str` dan `fn tambah_teks(self: Pin<&mut Self>, tambahan: &str)`. Uji dengan `std::pin::pin!` di stack `main()`.

<details><summary>💡 Petunjuk</summary>

Karena `PhantomPinned` membuat struct `!Unpin`, akses mutasi di `tambah_teks` dilakukan via `unsafe { self.get_unchecked_mut() }` dan hanya mengubah field `isi` tanpa memindahkan struct.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::marker::PhantomPinned;
use std::pin::{Pin, pin};

struct CatatanTerpin {
    isi: String,
    _pin: PhantomPinned,
}

impl CatatanTerpin {
    fn baca(self: Pin<&Self>) -> &str {
        &self.get_ref().isi
    }

    fn tambah_teks(self: Pin<&mut Self>, tambahan: &str) {
        // SAFETY: hanya memodifikasi `isi`, tidak memindahkan struct `Self`.
        let this = unsafe { self.get_unchecked_mut() };
        this.isi.push_str(tambahan);
    }
}

fn main() {
    let mut catatan = pin!(CatatanTerpin {
        isi: String::from("Pin "),
        _pin: PhantomPinned,
    });

    catatan.as_mut().tambah_teks("stabil di memori!");
    println!("{}", catatan.as_ref().baca());
}
```
</details>

---

## Soal 3 (`🟡 Menengah`) — Antrean Pesan Sederhana dengan `Condvar`

Buat thread producer yang mengisi `Option<String>` menjadi `Some("Paket #1".into())` lalu memanggil `notify_one()`. Thread utama menunggu dengan `Condvar::wait` di dalam loop `while` sampai pesan tersedia, lalu mencetaknya.

<details><summary>💡 Petunjuk</summary>

Simpan `Arc<(Mutex<Option<String>>, Condvar)>`. Di main thread: `while kotak.is_none() { kotak = cvar.wait(kotak).unwrap(); }`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

fn main() {
    let kanal = Arc::new((Mutex::new(None::<String>), Condvar::new()));
    let pengirim = Arc::clone(&kanal);

    let h = thread::spawn(move || {
        let (lock, cvar) = &*pengirim;
        let mut kotak = lock.lock().unwrap();
        *kotak = Some(String::from("Paket #1"));
        cvar.notify_one();
    });

    let (lock, cvar) = &*kanal;
    let mut kotak = lock.lock().unwrap();
    while kotak.is_none() {
        kotak = cvar.wait(kotak).unwrap();
    }
    println!("Diterima: {}", kotak.take().unwrap());
    h.join().unwrap();
}
```
</details>

---

## Soal 4 (`🟢 Mudah–Menengah`) — Sinkronisasi 4 Worker Menggunakan `Barrier`

Buat 4 thread menggunakan `std::sync::Barrier::new(4)`. Setiap thread mencatat string `"T{id} persiapan"` dan setelah `barrier.wait()` mencatat `"T{id} mulai bersama"`. Pastikan di akhir `main()` semua thread berhasil menyelesaikan tugasnya dengan `.join()`.

<details><summary>💡 Petunjuk</summary>

Gunakan `let info = barrier.wait();` — kamu juga bisa memeriksa `info.is_leader()` untuk memilih tepat 1 thread sebagai koordinator!

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
use std::sync::{Arc, Barrier};
use std::thread;

fn main() {
    let barrier = Arc::new(Barrier::new(4));
    let mut handles = Vec::new();

    for id in 0..4 {
        let b = Arc::clone(&barrier);
        handles.push(thread::spawn(move || {
            println!("Worker {} menyelesaikan persiapan", id);
            let hasil = b.wait();
            if hasil.is_leader() {
                println!(">> Worker {} terpilih sebagai leader fase berikutnya!", id);
            }
            println!("Worker {} mulai bersama", id);
        }));
    }

    for h in handles {
        h.join().unwrap();
    }
}
```
</details>

---

## Soal 5 (`🟢 Mudah`) — Inisialisasi Satu Kali Menggunakan `OnceLock`

Buat struct `AppConfig { app_name: String, port: u16 }` di dalam `static CONFIG: OnceLock<AppConfig> = OnceLock::new();`. Buat fungsi `init_config(name: &str, port: u16)` menggunakan `CONFIG.get_or_init(...)`, panggil dua kali dengan argumen berbeda, dan buktikan nilai kedua tetap memakai hasil inisialisasi pertama!

<details><summary>💡 Petunjuk</summary>

`OnceLock::get_or_init` hanya menjalankan closure pada pemanggilan pertama saja; pemanggilan selanjutnya langsung mengembalikan referensi `&AppConfig` yang sudah tersimpan.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

```rust
use std::sync::OnceLock;

#[derive(Debug)]
struct AppConfig {
    app_name: String,
    port: u16,
}

static CONFIG: OnceLock<AppConfig> = OnceLock::new();

fn ambil_atau_init(name: &str, port: u16) -> &'static AppConfig {
    CONFIG.get_or_init(|| AppConfig {
        app_name: name.to_string(),
        port,
    })
}

fn main() {
    let cfg1 = ambil_atau_init("RustAPI", 8080);
    let cfg2 = ambil_atau_init("Diabaikan", 9999);

    println!("cfg1: {} port {}", cfg1.app_name, cfg1.port);
    println!("cfg2: {} port {}", cfg2.app_name, cfg2.port);
    assert_eq!(cfg1.port, cfg2.port);
}
```
</details>

---

<div align="center">

⬅️ [Kembali ke Materi Bab 30](./materi.md) · [🏠 Daftar Isi](../README.md)

</div>
