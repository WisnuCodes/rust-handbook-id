[🏠 Daftar Isi](../README.md) · [⬅️ Bab 04](../04-error-handling-generics-dan-trait/materi.md) · [📝 Latihan Soal Bab 05](./soal.md)

# 🔴 Bab 05: Lifetimes, Smart Pointers, Concurrency, dan Async

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 04 (Error Handling, Generics, Trait & Modul)](../04-error-handling-generics-dan-trait/materi.md)**. Setelah menguasai borrow checker dasar, generic, dan trait, sekarang kita naik ke fitur tingkat lanjut inti Rust—**Lifetime (`'a`), Smart Pointer (`Box`/`Rc`/`Arc`/`RefCell`), Multithreading, dan pengenalan `async/await`**—lalu menguji seluruh materi Bab 01–05 dalam proyek nyata di [Bab 06](../06-proyek-mini-dan-tantangan/tantangan-akhir.md).
>
> **Target Belajar Bab Ini:**
> - Memahami anotasi **Lifetime (`'a`)** pada fungsi dan `struct` agar referensi selalu valid.
> - Memilih **Smart Pointer** yang tepat (`Box`, `Rc`, `RefCell`, `Arc`, `Mutex`) sesuai skenario.
> - Membangun pemrosesan paralel aman dengan `std::thread`, `mpsc::channel`, dan `Arc<Mutex<T>>`.
> - Memahami cara kerja `async`/`await` dan `Future` di Rust.

---

## 1. Lifetimes (`'a`)

Setiap referensi (`&T`) di Rust memiliki **lifetime** — yaitu seberapa lama data aslinya masih hidup di memori sebelum di-*drop*. Rust **menjamin tidak akan pernah ada *dangling reference*** (referensi yang menunjuk ke data yang sudah dihapus).

Sebagian besar waktu compiler menebak lifetime secara otomatis (*lifetime elision*), jadi kamu tidak perlu menulis `'a` di mana-mana. Namun, saat fungsi menerima **lebih dari 1 referensi** dan **mengembalikan referensi**, compiler butuh penjelasan: *"Referensi yang dikembalikan ini umurnya bergantung pada parameter yang mana?"*

Itulah gunanya anotasi **`'a`** (dibaca: *tick a*). Penting dipahami: **`'a` TIDAK memperpanjang umur data** — ia hanya **memberi label hubungan** agar compiler bisa mengecek bahwa referensi hasil tidak hidup lebih lama daripada data input yang paling pendek umurnya.

```rust
// 'a menyatakan: referensi yang dikembalikan dijamin tetap hidup
// setidaknya selama irisan (bagian terpendek) masa hidup `x` dan `y`.
fn terpanjang<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn main() {
    let s1 = String::from("Rust");
    let s2 = "Pemrograman";
    println!("Terpanjang: {}", terpanjang(&s1, s2));
}
```

**Lifetime pada `struct`:** Jika sebuah struct menyimpan referensi (`&str`) alih-alih data milik sendiri (`String`), ia wajib menulis `<'a>` agar Rust bisa memastikan `struct` itu tidak pernah hidup lebih lama dari teks yang dipinjamnya:
```rust
struct Kutipan<'a> {
    teks: &'a str,
}

fn main() {
    let kalimat = String::from("Tetap semangat belajar Rust!");
    let k = Kutipan { teks: &kalimat };
    println!("{}", k.teks);
}
```
- **`'static` lifetime:** Referensi yang hidup sepanjang seluruh eksekusi program (misalnya string literal `let s: &'static str = "Halo";` karena teksnya ditanam langsung di dalam binary program).

---

## 2. Smart Pointers (Panduan Memilih Pointer yang Tepat)

```mermaid
flowchart TD
    Q1{"Butuh tipe rekursif / ukuran\ntidak diketahui saat compile?"} -->|Ya| BOX["Box\n(Pemilik tunggal di Heap)"]
    Q1 -->|Tidak| Q2{"Butuh banyak pemilik\nuntuk 1 data yang sama?"}
    Q2 -->|Tidak| REF["Pakai referensi biasa\n&T / &mut T"]
    Q2 -->|Ya| Q3{"Dipakai di 1 thread\natau multi-thread?"}
    Q3 -->|"1 Thread"| RC["Rc\n(+ RefCell jika perlu diubah)"]
    Q3 -->|"Multi-Thread"| ARC["Arc\n(+ Mutex jika perlu diubah)"]
```

### A. `Box<T>` untuk Trait Object (`dyn Trait`) & Tipe Rekursif
`Box<T>` adalah smart pointer paling sederhana: ia menaruh nilai `T` di Heap dan menyimpan pointer-nya di Stack, dengan tetap punya **1 pemilik tunggal**. Kapan kita butuh `Box<T>`?
1. **Tipe Rekursif** (misal *Linked List* atau *Tree*: `enum Node { Cons(i32, Box<Node>), Nil }`) — tanpa `Box`, ukuran tipe akan tak terhingga saat kompilasi.
2. **Trait Object (`Box<dyn Trait>`):** ketika kita ingin menyimpan **berbagai tipe struct berbeda** (misal `Kucing` dan `Anjing`) di dalam satu `Vec` yang sama, selama semuanya mengimplementasikan trait `Suara` (*Dynamic Dispatch*).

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
Secara default, 1 nilai hanya punya 1 pemilik. Tetapi di struktur data seperti *Graph*, UI tree, atau cache lokal, satu data kadang perlu dipegang oleh banyak bagian sekaligus.
- **`Rc<T>` (*Reference Counted*):** menghitung berapa banyak pemilik aktif lewat `Rc::clone(&data)` (ini **tidak menyalin isi data**, hanya menaikkan penghitung referensi +1!). Data baru dihapus saat penghitung turun menjadi 0. Sayangnya, `Rc<T>` hanya mengizinkan akses baca (`&T`).
- **`RefCell<T>` (*Interior Mutability*):** mengizinkan kita mengubah data di dalam meskipun pembungkus luarnya *immutable*, dengan memindahkan pengecekan aturan borrow dari waktu compile ke waktu **runtime**.
- Gabungan **`Rc<RefCell<T>>`** = banyak pemilik sekaligus + bisa diubah (khusus **1 thread**). *(Catatan: hindari siklus referensi saling tunjuk `Rc` karena memorinya tidak akan pernah turun ke 0; gunakan `Weak<T>` untuk referensi balik.)*

```rust
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let skor = Rc::new(RefCell::new(0));
    let pemain1 = Rc::clone(&skor); // Tambah reference count, bukan clone nilai!
    let pemain2 = Rc::clone(&skor);

    *pemain1.borrow_mut() += 10; // Pinjam mutabel saat runtime
    *pemain2.borrow_mut() += 20;

    println!("Total skor bersama: {}", skor.borrow()); // 30
}
```

> [!WARNING]
> Pada `RefCell<T>`, aturan borrow dicek saat **runtime** (bukan compile). Jika ada dua `.borrow_mut()` aktif bersamaan di baris yang sama, program akan **panic**!

---

## 3. Concurrency: Thread, Channel, dan `Arc<Mutex<T>>`

Rust mencegah *data race* (dua thread mengubah memori yang sama bersamaan tanpa penguncian) sejak waktu kompilasi (**Fearless Concurrency**). Compiler akan menolak kode multi-thread yang berpotensi balapan memori.

### A. `std::thread::spawn` & `move`
`thread::spawn` menjalankan closure di OS thread baru. Karena thread baru bisa hidup lebih lama daripada fungsi pembuatnya, closure biasanya memakai kata kunci **`move`** agar kepemilikan data berpindah masuk ke thread tersebut. `handle.join().unwrap()` memaksa thread utama menunggu sampai thread pekerja selesai.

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
Prinsip Go/Rust yang populer: *"Jangan berbagi memori dengan mengunci; berkomunikasilah lewat channel."*
- `tx` (*transmitter*): pengirim pesan (boleh di-`clone()` untuk banyak thread pengirim).
- `rx` (*receiver*): penerima pesan (hanya satu). `rx.recv()` memblokir sampai pesan tiba.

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
Kenapa tidak boleh pakai `Rc<RefCell<T>>` di multi-thread? Karena `Rc` tidak aman untuk di-increment bersamaan dari dua CPU thread berbeda! Untuk multi-thread, gunakan padanannya yang *thread-safe*:
- **`Arc<T>`** (*Atomic Reference Counted*): versi *thread-safe* dari `Rc<T>`.
- **`Mutex<T>`** (*Mutual Exclusion*): gembok data. Thread harus memanggil `.lock().unwrap()` untuk mendapat akses sementara. Begitu guard `num` keluar dari *scope* `}`, gembok otomatis terbuka (*RAII*), sehingga kamu tidak mungkin lupa memanggil `unlock()`!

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

Jika `thread::spawn` membuat OS thread baru (cocok untuk kerja berat CPU), **`async / await`** cocok untuk ribuan tugas **I/O** bersamaan (seperti request HTTP, query database, baca jaringan) di dalam sedikit thread tanpa boros RAM.

Di Rust, `async fn` tidak langsung jalan saat dipanggil — ia mengembalikan sebuah **`Future`** yang **bersifat *lazy***. Untuk mengeksekusi `Future` sampai selesai (memanggil `.await`), Rust memerlukan **async runtime** eksternal seperti crate **`tokio`** (karena *standard library* Rust sengaja hanya menyediakan trait `Future`, bukan runtime-nya).

```rust
async fn ambil_data_api() -> String {
    String::from("{\"status\": \"ok\"}")
}

fn main() {
    // Memanggil `async fn` hanya menghasilkan `Future` (belum dieksekusi).
    // Untuk menjalankannya (`.await`), diperlukan async runtime seperti crate `tokio`:
    //   #[tokio::main]
    //   async fn main() {
    //       let data = ambil_data_api().await;
    //       println!("{data}");
    //   }
    let _future = ambil_data_api();
    println!("Future dibuat! Tambahkan crate `tokio` dan panggil `.await` untuk menjalankannya.");
}
```

---

<div align="center">

⬅️ [Bab 04: Error, Generics & Trait](../04-error-handling-generics-dan-trait/materi.md) · [📝 Kerjakan Soal Bab 05](./soal.md) · ➡️ [Bab 06: Proyek Mini & Tantangan](../06-proyek-mini-dan-tantangan/tantangan-akhir.md)

</div>
