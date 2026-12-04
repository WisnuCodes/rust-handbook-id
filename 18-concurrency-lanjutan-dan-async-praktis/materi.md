[🏠 Daftar Isi](../README.md) · [⬅️ Bab 17](../17-error-handling-industri-waktu-dan-os/materi.md) · [📝 Latihan Soal Bab 18](./soal.md)

# 🔴 Bab 18: Concurrency Lanjutan (`thread::scope`, `RwLock`, `Atomic`) & Async Praktis

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini adalah **lanjutan dari [Bab 17](../17-error-handling-industri-waktu-dan-os/materi.md)** yang memperdalam Smart Pointer, Thread, & Async dasar dari [Bab 05](../05-lanjutan-lifetime-smart-pointer-async/materi.md). Kita mempelajari `thread::scope`, `Weak<T>`, `Cell`, `RwLock`, `Atomic*`, dan pola produksi `tokio` (`join!`, `select!`, anti-blocking, `Pin`) sebelum masuk ke Type-State & ekosistem `serde`/`clap` di [Bab 19](../19-type-state-const-generics-serde-dan-cli/materi.md).
>
> **Target Belajar Bab Ini:**
> - Meminjam variabel lokal di banyak thread tanpa `Arc` menggunakan **`std::thread::scope`**.
> - Memahami **`Cell<T>`**, **`Weak<T>`** (mencegah *memory leak* akibat siklus referensi), **`RwLock<T>`**, dan **Atomics (`AtomicUsize`, `AtomicBool`)**.
> - Menguasai pola nyata **Async Rust (`tokio`)**: `spawn`, `join!`, `select!`, async channel, aturan anti-blocking, dan peran **`Pin`**.

---

## 1. Scoped Threads (`std::thread::scope`) — Meminjam Data Tanpa `Arc`!

Pada `std::thread::spawn` biasa (Bab 05), thread bisa hidup lebih lama dari fungsi pembuatnya — sehingga kamu terpaksa memindahkan *ownership* dengan `move` atau membungkus data dengan `Arc`.

**`std::thread::scope`** (resmi sejak Rust 1.63) menjamin **semua thread di dalam blok `scope` pasti selesai sebelum `scope` berakhir**. Karena jaminan itu, thread di dalam `scope` boleh **langsung meminjam (`&` atau `&mut`) variabel lokal** tanpa `Arc` maupun `.clone()`!

```rust
use std::thread;

fn main() {
    let angka = vec![10, 20, 30, 40, 50, 60];
    let (kiri, kanan) = angka.split_at(angka.len() / 2);

    let (sum_kiri, sum_kanan) = thread::scope(|s| {
        let h1 = s.spawn(|| kiri.iter().sum::<i32>());   // Pinjam `kiri` langsung!
        let h2 = s.spawn(|| kanan.iter().sum::<i32>()); // Pinjam `kanan` langsung!
        (h1.join().unwrap(), h2.join().unwrap())
    });

    // `angka` tetap utuh dan bisa langsung dipakai setelah scope!
    println!("Data: {:?}, Total paralel: {}", angka, sum_kiri + sum_kanan);
}
```

---

## 2. `Weak<T>` (Mencegah Memory Leak pada `Rc` / `Arc`)

Meskipun Rust sangat aman dari *memory leak* umum, kebocoran memori tetap bisa terjadi jika dua `Rc` atau `Arc` **saling menunjuk satu sama lain** (*reference cycle*), sehingga penghitung referensinya tidak pernah turun ke `0`.

Solusinya adalah **`Weak<T>`** (`Rc::downgrade(&rc)` atau `Arc::downgrade(&arc)`):
- `Weak<T>` memegang referensi **lemah** (tidak menaikkan *strong count*, tidak menahan memori tetap hidup).
- Sebelum mengakses nilainya, panggil **`.upgrade()`** yang mengembalikan `Option<Rc<T>>` (`None` jika datanya sudah dihapus!).
- Contoh klasik: node **anak** menunjuk ke **induk** memakai `Weak`, sedangkan **induk** memiliki anak memakai `Rc`.

```rust
use std::rc::{Rc, Weak};

fn main() {
    let data_kuat = Rc::new(String::from("Konfigurasi Utama"));
    let ref_lemah: Weak<String> = Rc::downgrade(&data_kuat);

    println!("Strong count: {}, Weak count: {}", Rc::strong_count(&data_kuat), Rc::weak_count(&data_kuat));

    // Data masih hidup -> upgrade() menghasilkan Some(...)
    if let Some(d) = ref_lemah.upgrade() {
        println!("Berhasil baca via Weak: {d}");
    }

    drop(data_kuat); // Pemilik kuat terakhir dihapus!

    // Sekarang data sudah di-drop -> upgrade() menghasilkan None!
    println!("Setelah drop, masih ada? {:?}", ref_lemah.upgrade());
}
```

---

## 3. Memilih Alat Mutabilitas & Sinkronisasi yang Tepat

```mermaid
flowchart TD
    Q{"Butuh ubah data di balik &T\natau berbagi antar thread?"} -->|"1 Thread saja"| S1{"Tipenya Copy (angka/bool)\natau Struct/Vec besar?"}
    S1 -->|"Copy (ringan, tanpa borrow panic)"| CELL["Cell"]
    S1 -->|"Struct / Vec / String"| REFCELL["RefCell (cek borrow runtime)"]
    Q -->|"Multi-Thread"| MT{"Polanya seperti apa?"}
    MT -->|"Counter / Flag sederhana"| ATOM["AtomicUsize / AtomicBool\n(Lock-free, super cepat)"]
    MT -->|"Sering baca, jarang tulis"| RW["RwLock\n(Banyak reader bersamaan)"]
    MT -->|"Sering tulis / umum"| MTX["Mutex\n(1 thread sekaligus)"]
```

### A. `Cell<T>` (1 Thread, Khusus Tipe `Copy`)
`Cell<T>` lebih ringan dari `RefCell<T>` dan **tidak pernah *panic*** karena ia menyalin nilai keluar/masuk lewat `.get()` dan `.set()`, bukan meminjamkan referensi!

### B. `RwLock<T>` (Multi-Thread: Banyak Pembaca atau 1 Penulis)
- `.read().unwrap()`: **banyak thread** boleh membaca bersamaan selama tidak ada yang menulis.
- `.write().unwrap()`: akses **eksklusif** untuk mengubah data.

### C. `AtomicUsize` & `AtomicBool` (*Lock-Free*)
Untuk penghitung atau sinyal berhenti antar thread, operasi atomik CPU jauh lebih cepat dari `Mutex` karena tidak perlu mengunci OS thread. Parameter `Ordering::SeqCst` / `Ordering::Relaxed` mengatur aturan urutan memori CPU (`Ordering::SeqCst` paling aman dan mudah dipahami untuk pemula).

```rust
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};
use std::thread;

fn main() {
    // 1. Cell (1 thread, tipe Copy)
    let counter_lokal = Cell::new(0);
    counter_lokal.set(counter_lokal.get() + 5);
    println!("Cell: {}", counter_lokal.get());

    // 2. RwLock (banyak reader sekaligus, 1 writer)
    let konfig = Arc::new(RwLock::new(String::from("v1")));
    {
        let r1 = konfig.read().unwrap();
        let r2 = konfig.read().unwrap(); // ✅ Boleh 2 pembaca bersamaan!
        println!("Reader 1: {}, Reader 2: {}", *r1, *r2);
    }
    *konfig.write().unwrap() = String::from("v2");
    println!("Setelah write: {}", *konfig.read().unwrap());

    // 3. AtomicUsize (lock-free counter lintas thread)
    let total_req = Arc::new(AtomicUsize::new(0));
    thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                for _ in 0..1_000 {
                    total_req.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!("Total request atomik: {}", total_req.load(Ordering::SeqCst)); // 4000
}
```

---

## 4. Async Rust Praktis dengan `tokio` & Konsep `Pin`

> [!NOTE]
> Bagian berikut memakai crate eksternal **`tokio`** (`tokio = { version = "1", features = ["full"] }` di `Cargo.toml`) sehingga diberi penanda `ignore` agar tidak gagal jika disalin ke proyek tanpa `tokio`.

Empat primitif terpenting saat menulis backend/CLI async dengan `tokio`:
1. **`tokio::spawn(async { ... })`**: menjalankan task async secara konkuren di *thread pool* Tokio (syarat: data yang dipindahkan ke dalamnya harus `'static` + `Send`).
2. **`tokio::join!(f1, f2)`**: menjalankan beberapa `Future` **bersamaan** dan menunggu **semuanya** selesai.
3. **`tokio::select!`**: membalapkan beberapa `Future` — mana yang selesai duluan diproses, sisanya **otomatis dibatalkan (*cancelled*)**! Sangat ideal untuk membuat **timeout**.
4. **`tokio::sync::mpsc` / `tokio::sync::Mutex`**: versi async yang bisa `.await` tanpa mengunci thread OS.

```rust,ignore
use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn ambil_profil() -> &'static str {
    sleep(Duration::from_millis(100)).await;
    "Profil Budi"
}

async fn ambil_notifikasi() -> usize {
    sleep(Duration::from_millis(150)).await;
    3
}

#[tokio::main]
async fn main() {
    // 1. Jalankan paralel dengan tokio::join! (~150ms total, bukan 250ms!)
    let (profil, notif) = tokio::join!(ambil_profil(), ambil_notifikasi());
    println!("{profil} punya {notif} notifikasi");

    // 2. Timeout otomatis dengan tokio::time::timeout (atau tokio::select!)
    let hasil = timeout(Duration::from_millis(50), ambil_notifikasi()).await;
    println!("Hasil timeout 50ms: {:?}", hasil); // Err(Elapsed)
}
```

> [!CAUTION]
> **Aturan Emas Async Rust — Jangan Pernah Memblokir Executor!**
> Di dalam `async fn`, **JANGAN** memanggil `std::thread::sleep(...)` atau `std::fs::read(...)` untuk file besar, dan **JANGAN** menahan `std::sync::MutexGuard` melewati titik `.await`. Itu akan membekukan thread executor sehingga ribuan task async lain ikut macet! Gunakan **`tokio::time::sleep`**, **`tokio::fs`**, atau **`tokio::task::spawn_blocking`** untuk tugas CPU berat/blocking.

**Apa itu `Pin` (Sekilas)?**
Ketika fungsi `async fn` dikompilasi, Rust mengubahnya menjadi *state machine* yang kadang menyimpan referensi ke field-nya sendiri (*self-referential struct*). Jika struct semacam itu dipindahkan alamat memorinya di tengah `.await`, pointer internalnya bisa rusak! Tipe pembungkus **`Pin<P>`** menjamin data di dalamnya **tidak akan dipindahkan lokasinya di memori** selama di-poll.

---

<div align="center">

⬅️ [Bab 17: Error Handling Industri, Waktu & OS](../17-error-handling-industri-waktu-dan-os/materi.md) · [📝 Kerjakan Soal Bab 18](./soal.md) · ➡️ [Bab 19: Type-State, Const Generics & Ekosistem](../19-type-state-const-generics-serde-dan-cli/materi.md)

</div>
