[🏠 Daftar Isi](../README.md) · [⬅️ Bab 29](../29-dst-async-trait-macro-dan-std-tersembunyi/materi.md) · [📝 Latihan Soal Bab 30](./soal.md)

# ⚙️ Bab 30: Async Internals (`Future`, `Waker`, `Pin`) & Sinkronisasi `std` Tambahan

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini adalah **lanjutan dari [Bab 29](../29-dst-async-trait-macro-dan-std-tersembunyi/materi.md)** sekaligus **pendalaman internal dari [Bab 18 (Concurrency & Async Praktis)](../18-concurrency-lanjutan-dan-async-praktis/materi.md)** dan [Bab 15 (`LazyLock`)](../15-fitur-lanjutan-type-system-dan-unsafe/materi.md). Setelah paham cara kerja `Future`, `Waker`, `Pin`, dan `Condvar`/`OnceLock`, kita masuk ke tooling kualitas & profiling di [Bab 31](../31-fuzzing-mutation-profiling-dan-cargo-internals/materi.md).
>
> **Fokus Pembahasan:**  
> Di [Bab 18](../18-concurrency-lanjutan-dan-async-praktis/materi.md), kita menggunakan `tokio` sebagai executor siap pakai. Sekarang kita mengintip "di balik kap mesin" bagaimana `async/await` Rust sebenarnya bekerja lewat trait `Future`, `Waker`, dan `Pin`/`Unpin`, serta melengkapi primitif sinkronisasi `std::sync` (`Condvar`, `Barrier`, `OnceLock`).

---

## 1. Bagaimana `Future`, `Context`, & `Waker` Bekerja?

Di Rust, `Future` bersifat **poll-based (pasif)**: sebuah `Future` tidak berjalan sendiri sampai executor memanggil `.poll()`.

```text
Executor memanggil future.poll(cx)
   ├── Poll::Ready(nilai) ──▶ Selesai! Ambil hasilnya.
   └── Poll::Pending      ──▶ Belum siap. Simpan cx.waker().clone(), lalu
                              tidur. Saat siap, panggil waker.wake() agar
                              executor mem-poll lagi.
```

Berikut implementasi **manual `impl Future`** dan **mini single-thread executor** murni memakai `std` tanpa crate eksternal:

```rust
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::{Duration, Instant};

struct TimerFuture {
    target: Instant,
    sudah_jadwalkan: Arc<Mutex<bool>>,
}

impl TimerFuture {
    fn new(durasi: Duration) -> Self {
        Self {
            target: Instant::now() + durasi,
            sudah_jadwalkan: Arc::new(Mutex::new(false)),
        }
    }
}

impl Future for TimerFuture {
    type Output = &'static str;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if Instant::now() >= self.target {
            return Poll::Ready("Timer selesai!");
        }

        let mut dijadwalkan = self.sudah_jadwalkan.lock().unwrap();
        if !*dijadwalkan {
            *dijadwalkan = true;
            let waker = cx.waker().clone();
            let target = self.target;
            thread::spawn(move || {
                if let Some(sisa) = target.checked_duration_since(Instant::now()) {
                    thread::sleep(sisa);
                }
                waker.wake(); // Beri tahu executor bahwa future siap di-poll lagi!
            });
        }
        Poll::Pending
    }
}

// Mini Waker berbasis thread::Thread::unpark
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
            Poll::Ready(hasil) => return hasil,
            Poll::Pending => thread::park(),
        }
    }
}

fn main() {
    let hasil = block_on(async {
        println!("Menunggu timer manual 40ms...");
        TimerFuture::new(Duration::from_millis(40)).await
    });
    println!("Hasil: {}", hasil);
}
```

---

## 2. `Pin` & `Unpin` Secara Praktis

Saat `async fn` dikompilasi menjadi *state machine*, sebuah variabel lokal bisa saja menyimpan referensi ke variabel lokal lain di dalam *state machine* yang sama (**self-referential struct**). Jika struct seperti itu dipindahkan (`std::mem::swap` / move) di memori, pointer internalnya akan menunjuk alamat lama (**dangling pointer**)!

Solusinya adalah **`Pin<P>`**: pembungkus pointer yang menjamin target di memorinya **tidak bisa dipindahkan lagi** (kecuali tipe tersebut mengimplementasikan marker trait `Unpin`).

- **Mayoritas tipe biasa** (`i32`, `String`, `Vec<T>`) otomatis `impl Unpin` -> aman dipindahkan walaupun dibungkus `Pin`.
- **Tipe `async {}` block & `PhantomPinned`** bersifat **`!Unpin`** -> setelah di-pin (`Box::pin(...)` atau `std::pin::pin!(...)`), kita tidak bisa mendapatkan `&mut T` mentah secara safe.

```rust
use std::marker::PhantomPinned;
use std::pin::{Pin, pin};

struct Terkunci {
    nama: String,
    _pin: PhantomPinned, // Menjadikan struct ini !Unpin
}

impl Terkunci {
    fn baca_nama(self: Pin<&Self>) -> &str {
        &self.get_ref().nama
    }

    // Jika perlu ubah field normal yang tidak di-pin (structural unpinning manual):
    fn ubah_nama(self: Pin<&mut Self>, baru: &str) {
        // SAFETY: kita hanya mengubah `nama` dan tidak pernah memindahkan struct `Self`
        let this = unsafe { self.get_unchecked_mut() };
        this.nama = baru.to_string();
    }
}

fn main() {
    let mut item = pin!(Terkunci {
        nama: String::from("Awal"),
        _pin: PhantomPinned,
    });

    println!("Sebelum: {}", item.as_ref().baca_nama());
    item.as_mut().ubah_nama("Sesudah di-pin");
    println!("Sesudah: {}", item.as_ref().baca_nama());
}
```

> [!TIP]
> Di proyek produksi, gunakan makro **`std::pin::pin!`** (stabil sejak Rust 1.68) untuk menempelkan `!Unpin` value di stack tanpa alokasi heap, atau crate `pin-project` jika struct punya banyak field dan perlu *pin projection* otomatis tanpa menulis `unsafe`.

---

## 3. Primitif Sinkronisasi `std::sync` Lainnya (`Condvar`, `Barrier`, `OnceLock`)

Selain `Mutex`, `RwLock`, dan `Atomic*` ([Bab 18](../18-concurrency-lanjutan-dan-async-praktis/materi.md)), `std::sync` menyediakan tiga alat penting lain:

| Primitif | Fungsi Utama | Kapan Dipakai |
| :--- | :--- | :--- |
| **`Condvar`** | Menidurkan thread sampai kondisi tertentu terpenuhi tanpa *busy-waiting* | Antrean producer-consumer klasik berpasangan dengan `Mutex<T>` |
| **`Barrier`** | Menahan N thread hingga semuanya tiba di titik yang sama baru lanjut bersama | Komputasi paralel multi-fase / sinkronisasi simulasi |
| **`OnceLock<T>`** | Menyimpan nilai yang diinisialisasi **tepat satu kali** secara lazy & thread-safe | Global cache/config yang nilainya baru dihitung saat runtime (berbeda dari `LazyLock` yang pakai closure tetap saat deklarasi) |

### Contoh: `Condvar` + `Barrier` + `OnceLock`

```rust
use std::sync::{Arc, Barrier, Condvar, Mutex, OnceLock};
use std::thread;

static KONEKSI_ID: OnceLock<String> = OnceLock::new();

fn main() {
    // 1. OnceLock: inisialisasi dinamis tepat satu kali saat runtime
    let id = KONEKSI_ID.get_or_init(|| format!("srv-{}", 9001));
    println!("ID Server (OnceLock): {}", id);

    // 2. Condvar: menunggu sinyal siap dari thread pekerja
    let pasangan = Arc::new((Mutex::new(false), Condvar::new()));
    let p2 = Arc::clone(&pasangan);

    let h = thread::spawn(move || {
        let (lock, cvar) = &*p2;
        let mut siap = lock.lock().unwrap();
        *siap = true;
        cvar.notify_one();
    });

    let (lock, cvar) = &*pasangan;
    let mut siap = lock.lock().unwrap();
    while !*siap {
        // Selalu pakai `while`, bukan `if`, untuk menghindari spurious wakeup!
        siap = cvar.wait(siap).unwrap();
    }
    println!("Condvar menerima sinyal siap!");
    h.join().unwrap();

    // 3. Barrier: 3 thread menunggu di titik temu sebelum masuk Fase 2
    let barrier = Arc::new(Barrier::new(3));
    let mut handles = Vec::new();
    for tid in 0..3 {
        let b = Arc::clone(&barrier);
        handles.push(thread::spawn(move || {
            println!("Thread {} selesai Fase 1", tid);
            b.wait();
            println!("Thread {} lanjut ke Fase 2", tid);
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
}
```

> [!WARNING]
> Saat memakai `Condvar::wait`, **selalu gunakan loop `while !kondisi`**, jangan `if !kondisi`, karena sistem operasi dapat membangunkan thread secara acak (*spurious wakeup*) sebelum sinyal `notify_one()` dikirim!

---

<div align="center">

⬅️ [Bab 29: DST, Async Trait, Macro & Std Tersembunyi](../29-dst-async-trait-macro-dan-std-tersembunyi/materi.md) · [📝 Kerjakan Soal Bab 30](./soal.md) · [Bab 31: Fuzzing, Mutation Testing & Cargo Internals ➡️](../31-fuzzing-mutation-profiling-dan-cargo-internals/materi.md)

</div>
