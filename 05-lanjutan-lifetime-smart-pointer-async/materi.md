[🏠 Daftar Isi](../README.md) · [⬅️ Bab 04](../04-error-handling-generics-dan-trait/materi.md) · [📝 Latihan Soal Bab 05](./soal.md)

# 🔴 Bab 05: Lifetimes, Smart Pointers, Concurrency, dan Async

> [!NOTE]
> **Target Belajar Bab Ini:**
> - Memahami anotasi **Lifetime (`'a`)** pada fungsi dan `struct` agar referensi selalu valid.
> - Memilih **Smart Pointer** yang tepat (`Box`, `Rc`, `RefCell`, `Arc`, `Mutex`) sesuai skenario.
> - Membangun pemrosesan paralel aman dengan `std::thread`, `mpsc::channel`, dan `Arc<Mutex<T>>`.
> - Memahami cara kerja `async`/`await` dan `Future` di Rust.

---

## 1. Lifetimes (`'a`)

Setiap referensi di Rust memiliki **lifetime** (jangka waktu valid di memori). Sebagian besar waktu compiler menebaknya otomatis (*lifetime elision*), namun ketika sebuah fungsi menerima lebih dari 1 referensi dan mengembalikan referensi, compiler butuh kejelasan: **referensi hasil ini terikat dengan umur input yang mana?**

```rust
// 'a menyatakan: referensi yang dikembalikan dijamin tetap hidup
// setidaknya selama irisan masa hidup `x` dan `y`.
fn terpanjang<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

**Lifetime pada `struct`:** Jika sebuah struct menyimpan referensi (`&str`), ia wajib menulis parameter lifetime `'a`:
```rust
struct Kutipan<'a> {
    teks: &'a str,
}
```
- **`'static` lifetime:** Referensi yang hidup sepanjang seluruh eksekusi program (misalnya string literal `let s: &'static str = "Halo";`).

---

## 2. Smart Pointers (Panduan Memilih Pointer yang Tepat)

```mermaid
flowchart TD
    Q1{"Butuh tipe rekursif / ukuran\ntidak diketahui saat compile?"} -->|Ya| BOX["Box&lt;T&gt;\n(Pemilik tunggal di Heap)"]
    Q1 -->|Tidak| Q2{"Butuh banyak pemilik\nuntuk 1 data yang sama?"}
    Q2 -->|Tidak| REF["Pakai referensi biasa\n&amp;T / &amp;mut T"]
    Q2 -->|Ya| Q3{"Dipakai di 1 thread\natau multi-thread?"}
    Q3 -->|"1 Thread"| RC["Rc&lt;T&gt;\n(+ RefCell&lt;T&gt; jika perlu diubah)"]
    Q3 -->|"Multi-Thread"| ARC["Arc&lt;T&gt;\n(+ Mutex&lt;T&gt; jika perlu diubah)"]
```

### A. `Box<T>` untuk Trait Object (`dyn Trait`) & Tipe Rekursif
```rust
trait Suara {
    fn bunyi(&self);
}

struct Kucing;
struct Anjing;

impl Suara for Kucing { fn bunyi(&self) { println!("Meong!"); } }
impl Suara for Anjing { fn bunyi(&self) { println!("Guk!"); } }

fn main() {
    // Menyimpan tipe berbeda dalam 1 Vec menggunakan Box<dyn Trait>
    let hewan: Vec<Box<dyn Suara>> = vec![Box::new(Kucing), Box::new(Anjing)];
    for h in hewan {
        h.bunyi();
    }
}
```

### B. `Rc<RefCell<T>>` (Multi-pemilik yang bisa diubah pada 1 Thread)
```rust
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let skor = Rc::new(RefCell::new(0));
    let pemain1 = Rc::clone(&skor);
    let pemain2 = Rc::clone(&skor);

    *pemain1.borrow_mut() += 10;
    *pemain2.borrow_mut() += 20;

    println!("Total skor bersama: {}", skor.borrow()); // 30
}
```

> [!WARNING]
> Pada `RefCell<T>`, aturan borrow dicek saat **runtime** (bukan compile). Jika ada dua `.borrow_mut()` aktif bersamaan, program akan **panic**!

---

## 3. Concurrency: Thread, Channel, dan `Arc<Mutex<T>>`

Rust mencegah *data race* sejak waktu kompilasi (**Fearless Concurrency**).

### A. `std::thread::spawn` & `move`
```rust
use std::thread;

fn main() {
    let data = vec![1, 2, 3];

    // `move` memindahkan ownership `data` ke dalam thread baru
    let handle = thread::spawn(move || {
        println!("Dari thread baru: {:?}", data);
    });

    handle.join().unwrap(); // Tunggu thread selesai
}
```

### B. Channel (`mpsc` — *Multiple Producer, Single Consumer*)
```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        tx.send("Pesan dari worker thread").unwrap();
    });

    println!("Diterima: {}", rx.recv().unwrap());
}
```

### C. Berbagi State Antar Thread: `Arc<Mutex<T>>`
```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..5 {
        let c = Arc::clone(&counter);
        let h = thread::spawn(move || {
            let mut num = c.lock().unwrap();
            *num += 1;
        }); // Lock otomatis terbuka saat `num` keluar dari scope!
        handles.push(h);
    }

    for h in handles {
        h.join().unwrap();
    }
    println!("Hasil counter: {}", *counter.lock().unwrap()); // 5
}
```

---

## 4. Pengenalan `async / await`

Di Rust, `async fn` mengembalikan sebuah **`Future`**. Berbeda dengan bahasa lain yang langsung mengeksekusi tugas asinkron saat dipanggil, **`Future` di Rust bersifat *lazy*** — ia tidak berjalan sampai di-`.await` atau dijalankan oleh sebuah *async runtime* seperti **`tokio`**.

```rust
async fn ambil_data_api() -> String {
    String::from("{\"status\": \"ok\"}")
}

// Menjalankan beberapa future secara bersamaan di tokio:
// let (a, b) = tokio::join!(f1(), f2());
```

---

<div align="center">

⬅️ [Bab 04: Error, Generics & Trait](../04-error-handling-generics-dan-trait/materi.md) · [📝 Kerjakan Soal Bab 05](./soal.md) · ➡️ [Bab 06: Proyek Mini & Tantangan](../06-proyek-mini-dan-tantangan/tantangan-akhir.md)

</div>
