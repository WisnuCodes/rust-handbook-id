[🏠 Daftar Isi](../README.md) · [⬅️ Bab 42](../42-membaca-docs-rs-debugging-dan-rust-mindset/materi.md) · [📝 Latihan Soal Bab 43](./soal.md)

# 🔐 Bab 43: *Partial Move*, Matriks *Interior Mutability*, & *Closure Capture Rules*

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 42](../42-membaca-docs-rs-debugging-dan-rust-mindset/materi.md)** sekaligus memperdalam aturan Ownership dari [Bab 02](../02-ownership-borrowing-dan-struct/materi.md), Closure dari [Bab 03](../03-koleksi-closure-dan-iterator/materi.md), & Smart Pointer dari [Bab 05](../05-lanjutan-lifetime-smart-pointer-async/materi.md) & [Bab 18](../18-concurrency-lanjutan-dan-async-praktis/materi.md). Berikutnya di [Bab 44](../44-combinator-option-result-dan-keamanan-numerik/materi.md), kita merapikan alur `Option`/`Result` & keamanan angka.
>
> **Fokus Pembahasan:**  
> Bab ini membedah tiga detail penting *ownership* dan *borrowing* yang sering membuat kode terasa "aneh" bagi pembelajar: **mengapa satu field struct bisa pindah sementara field lain tetap aman (*Partial Move*)**, **kapan harus memakai `Cell`/`RefCell`/`Mutex` beserta jebakan panic `RefCell`**, serta **aturan nyata di balik *closure capture***.

---

## 1. *Partial Move* & Rahasia `std::mem::drop`

Di Rust, kepemilikan dilacak **per field** di dalam sebuah struct atau tuple! Jika kamu memindahkan **satu field non-`Copy`** keluar dari sebuah variabel, terjadilah **Partial Move**:
- Field yang bertipe `Copy` (seperti `u32`, `bool`) **tetap boleh dibaca**!
- Namun variabel struct secara utuh **tidak boleh dipakai lagi** (`E0382`), karena sebagian datanya sudah hilang.

```rust
struct Akun {
    username: String, // Non-Copy (di Heap)
    level: u32,       // Copy (di Stack)
}

fn main() {
    let akun = Akun {
        username: String::from("rudi_rust"),
        level: 12,
    };

    // Partial Move: hanya field `username` yang pindah ke `nama`!
    let nama = akun.username;

    // `akun.level` masih sah diakses karena tidak ikut pindah dan bertipe `Copy`:
    println!("Nama: {}, Level tersisa: {}", nama, akun.level);

    // Catatan: `println!("{}", akun.username)` atau melempar `akun` utuh ke fungsi lain -> ERROR E0382!
}
```

### Pola `ref` Saat Destructuring Tanpa Memindahkan
Jika kamu ingin men-destructure struct/enum **tanpa memindahkan** field `String`-nya:

```rust
struct Dokumen {
    judul: String,
    halaman: u32,
}

fn main() {
    let dok = Dokumen {
        judul: String::from("Panduan Ownership"),
        halaman: 45,
    };

    // Dengan `&dok` atau kata kunci `ref`, `judul` hanya dipinjam (&String):
    let Dokumen { ref judul, halaman } = dok;
    println!("{} ({} hal) — `dok.judul` masih utuh: {}", judul, halaman, dok.judul);
}
```

### Rahasia di Balik `std::mem::drop(x)`
Banyak pemula mengira `drop(x)` adalah keyword spesial compiler. Sebenarnya di `std::mem`, definisinya hanyalah:
```rust,ignore
pub fn drop<T>(_x: T) {}
```
Karena `_x: T` menerima **ownership by value** lalu fungsi langsung berakhir `}`, nilai `x` otomatis keluar scope dan destructor `Drop::drop(&mut self)` dipanggil! (Kita dilarang memanggil `x.drop()` secara langsung karena bisa menyebabkan *double-free* saat akhir scope).

---

## 2. Matriks Keputusan *Interior Mutability* & Jebakan `RefCell` Panic

Kapan kita perlu mengubah nilai di balik referensi `&T` yang seharusnya *immutable*?

| Primitif | Thread-Safe? | Cek Borrow | Jenis Data | Kapan Dipakai |
| :--- | :---: | :---: | :--- | :--- |
| **`Cell<T>`** | ❌ 1 thread | Tidak perlu lock (nol panic!) | Ideal untuk `Copy` (`i32`, `bool`) | Penghitung / flag kecil di dalam struct `&self` (via `.get()` / `.set()`) |
| **`RefCell<T>`** | ❌ 1 thread | **Runtime check** (bisa **PANIC!**) | Bebas (`Vec`, `String`, struct) | Graph/mock test single-thread, sering dipasangkan dengan `Rc<RefCell<T>>` |
| **`OnceLock<T>`** | ✅ Multi-thread | Tulis sekali saja | Bebas | Konfigurasi global yang diinisialisasi 1x saat runtime |
| **`AtomicUsize` / `AtomicBool`** | ✅ Multi-thread | Lock-free CPU | Primitif angka/bool | Counter global / flag shutdown super cepat |
| **`Mutex<T>`** | ✅ Multi-thread | Blocking lock | Bebas | Data bersama yang sering ditulis lintas thread |
| **`RwLock<T>`** | ✅ Multi-thread | Banyak reader / 1 writer | Bebas | Cache yang sangat sering dibaca dan jarang diubah |

### Jebakan Terbesar `RefCell`: *Compile Lolos, Runtime Panic!* (`BorrowMutError`)

```rust
use std::cell::RefCell;

fn tambah_jika_aman(data: &RefCell<Vec<i32>>, nilai: i32) {
    // Gunakan `try_borrow_mut()` jika ada risiko pemanggil masih memegang `.borrow()`!
    match data.try_borrow_mut() {
        Ok(mut guard) => guard.push(nilai),
        Err(_) => println!("[AMAN] Dilewati karena RefCell sedang dipinjam!"),
    }
}

fn main() {
    let daftar = RefCell::new(vec![1, 2, 3]);

    {
        let baca = daftar.borrow(); // Pinjaman read aktif hingga akhir blok `{ ... }`!
        println!("Isi sementara: {:?}", *baca);

        // Jika memakai `daftar.borrow_mut()` di sini -> RUNTIME PANIC (`BorrowMutError`)!
        tambah_jika_aman(&daftar, 4);
    } // `baca` di-drop di sini

    tambah_jika_aman(&daftar, 4); // Sekarang berhasil!
    println!("Isi akhir: {:?}", daftar.borrow());
}
```

---

## 3. Aturan *Closure Capture* (Rust 2021+ *Disjoint Capture* & `move` + `Copy`)

Ada dua kesalahpahaman terbesar tentang closure:
1. **Kesalahpahaman #1:** *"Kata kunci `move ||` selalu memindahkan semua variabel sehingga tak bisa dipakai lagi."*  
   **Faktanya:** Untuk tipe **`Copy`** (`i32`, `bool`, `&str`), `move ||` hanya **menyalin** nilainya ke dalam closure, sehingga variabel aslinya di luar **tetap valid dipakai!** Hanya tipe non-`Copy` (`String`, `Vec`) yang benar-benar berpindah kepemilikannya.
2. **Kesalahpahaman #2 (*Disjoint Capture* sejak Rust 2021):**  
   Jika closure hanya membaca `konfig.host`, compiler **hanya meng-capture field `konfig.host`**, bukan seluruh struct `konfig`. Jadi `konfig.port` di luar closure tetap boleh dimutasi!

```rust
struct Konfig {
    host: String,
    port: u16,
}

fn main() {
    // 1. `move ||` pada tipe Copy vs non-Copy
    let angka = 10_i32;            // Copy
    let teks = String::from("Hi"); // Non-Copy
    let cetak = move || println!("angka = {}, teks = {}", angka, teks);
    cetak();
    println!("`angka` tetap bisa dipakai setelah move: {}", angka);
    // Catatan: `teks` sudah pindah ke dalam closure `cetak` -> tidak bisa dipakai di luar lagi.

    // 2. Disjoint Field Capture (Rust 2021+)
    let mut cfg = Konfig {
        host: String::from("localhost"),
        port: 8080,
    };
    let baca_host = || println!("Host aktif: {}", cfg.host); // Hanya meminjam `cfg.host`!
    cfg.port = 9090; // ✅ Sah! `cfg.port` tidak ikut terpinjam oleh `baca_host`.
    baca_host();
    println!("Port baru: {}", cfg.port);
}
```

---

<div align="center">

⬅️ [Bab 42: Membaca `docs.rs`, Debugging & Rust Mindset](../42-membaca-docs-rs-debugging-dan-rust-mindset/materi.md) · [📝 Kerjakan Soal Bab 43](./soal.md) · [Bab 44: Combinator `Option`/`Result` & Keamanan Numerik ➡️](../44-combinator-option-result-dan-keamanan-numerik/materi.md)

</div>
