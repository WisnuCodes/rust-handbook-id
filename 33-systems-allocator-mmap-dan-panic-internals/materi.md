[🏠 Daftar Isi](../README.md) · [⬅️ Bab 32](../32-observability-cache-zero-copy-dan-gui-ecs/materi.md) · [📝 Latihan Soal Bab 33](./soal.md)

# 🖥️ Bab 33: Systems Programming — Allocator (`GlobalAlloc`, Arena), `mmap`, I/O Safety, & Panic Internals

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 32](../32-observability-cache-zero-copy-dan-gui-ecs/materi.md)** serta memperdalam manajemen memori & `unsafe`/FFI dari [Bab 20](../20-custom-iterator-closure-dan-std-mem/materi.md), [Bab 26](../26-unsafe-lanjutan-maybeuninit-unsafecell-dan-miri/materi.md), dan [Bab 28](../28-binding-lintas-bahasa-docker-dan-security/materi.md). Selanjutnya kita membedah pola arsitektur middleware `tower` & compile-time evaluation di [Bab 34](../34-tower-joinset-const-eval-dan-pgo/materi.md).
>
> **Fokus Pembahasan:**  
> Bab ini membahas perangkat tingkat sistem operasi (*systems programming*) di Rust: mengkustomisasi pengelola memori (*allocator*), memetakan file besar tanpa menyalin ke heap, memegang *handle* OS secara aman, serta mengendalikan *panic* di batas aplikasi maupun FFI.

---

## 1. Custom `#[global_allocator]` & Arena Allocator (`bumpalo`)

Secara bawaan, Rust menggunakan allocator sistem OS (`malloc`/`HeapAlloc`). Untuk aplikasi ber-throughput tinggi (server API, game, compiler), kita sering menggantinya atau memantau jumlah byte yang dialokasikan:

1. **Mengganti allocator global dengan crate cepat** seperti `mimalloc` atau `tikv-jemallocator`:
   ```rust,ignore
   #[global_allocator]
   static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;
   ```
2. **Menulis wrapper `GlobalAlloc` sendiri** (misalnya untuk menghitung total alokasi di heap selama runtime):

```rust
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct TrackingAllocator;

static TOTAL_DIALOKASI: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for TrackingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        TOTAL_DIALOKASI.fetch_add(layout.size(), Ordering::Relaxed);
        // SAFETY: mendelegasikan langsung ke allocator `System`
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` dan `layout` berasal dari `System.alloc`
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOC: TrackingAllocator = TrackingAllocator;

fn main() {
    let sebelum = TOTAL_DIALOKASI.load(Ordering::Relaxed);
    let data = Vec::<u64>::with_capacity(128);
    let sesudah = TOTAL_DIALOKASI.load(Ordering::Relaxed);
    println!(
        "Kapasitas Vec: {} | Pertambahan alokasi terpantau: {} byte",
        data.capacity(),
        sesudah - sebelum
    );
}
```

### Kapan Memakai Arena / Bump Allocator (`bumpalo`)?
Jika parser atau HTTP handler membuat **ribuan objek kecil** yang semuanya berumur singkat (*request lifetime*) dan dihancurkan bersamaan di akhir request, **Arena Allocator** (`bumpalo::Bump`) jauh lebih cepat dari `malloc`:
- Alokasi cukup menggeser satu pointer (*bump*), $O(1)$ tanpa pencarian blok kosong.
- Semua objek di arena dibebaskan serentak saat `Bump` di-*drop*!

---

## 2. Memory-Mapped Files (`memmap2`) & IPC OS

Untuk membaca file log/indeks berukuran puluhan gigabyte tanpa memuat seluruh isinya ke `Vec<u8>`, gunakan **`memmap2`**: OS memetakan halaman file langsung ke ruang alamat virtual proses (*lazy paging*).

```rust,ignore
use memmap2::Mmap;
use std::fs::File;

fn cari_kata_di_file_raksasa(path: &str) -> std::io::Result<usize> {
    let file = File::open(path)?;
    // SAFETY: pastikan tidak ada proses lain yang memodifikasi/memotong file saat di-mmap
    let mmap = unsafe { Mmap::map(&file)? };
    Ok(mmap.windows(4).filter(|w| *w == b"RUST").count())
}
```

> [!WARNING]
> `Mmap::map` bersifat `unsafe` karena jika proses lain mengubah ukuran atau memotong (*truncate*) file sementara Rust memegang `&[u8]` ke halaman memori file tersebut, membaca slice itu bisa memicu *Undefined Behavior* atau sinyal `SIGBUS`.

Untuk komunikasi antar-proses (*Inter-Process Communication* / IPC) di mesin yang sama dengan latensi rendah tanpa melewati stack TCP jaringan, gunakan **Unix Domain Socket** (`std::os::unix::net::UnixStream` di Linux/macOS) atau **Named Pipes** di Windows.

---

## 3. I/O Safety (`OwnedFd` / `BorrowedFd`) & OS Signals

Dulu, kode sistem sering mengoper `RawFd` (`i32`) atau `RawHandle` antar fungsi. Masalahnya: `i32` tidak punya *ownership*, sehingga sangat rawan bug **use-after-close** atau *double close*!

Sejak **Rust 1.63**, `std::os::fd` (dan `std::os::windows::io`) memperkenalkan tipe ber-ownership dan ber-lifetime:

| Tipe Lama (Tidak Aman) | Tipe Modern (I/O Safe) | Makna Ownership |
| :--- | :--- | :--- |
| `RawFd` / `RawHandle` | **`OwnedFd` / `OwnedHandle`** | Memilik descriptor dan **otomatis menutupnya (`close`) saat `Drop`** |
| `RawFd` yang dipinjam | **`BorrowedFd<'a>` / `BorrowedHandle<'a>`** | Meminjam descriptor dengan lifetime `'a` yang dijamin borrow checker belum ditutup |

Untuk menangani sinyal OS (`SIGINT` / `Ctrl+C`, `SIGTERM` container shutdown, atau `SIGHUP` reload konfigurasi tanpa restart), gunakan **`tokio::signal`** pada aplikasi async atau crate **`signal-hook`** pada aplikasi sinkron.

---

## 4. Panic Internals: `set_hook`, `catch_unwind`, & `panic = "abort"`

Secara default, ketika thread Rust mengalami `panic!`, runtime melakukan **stack unwinding** (membersihkan setiap frame stack dan memanggil `Drop` satu per satu). Namun kita bisa mengkustomisasi perilaku ini:

1. **`std::panic::set_hook`:** mencegat informasi panic (pesan, file, baris kode) untuk dikirim ke sistem logging/alert sebelum program berhenti.
2. **`std::panic::catch_unwind`:** menangkap panic di batas modul (misal **di perbatasan FFI `extern "C"`** atau worker thread pool), karena **panic tidak boleh unwind melintasi batas FFI ke C** (itu *Undefined Behavior*!).

```rust
use std::panic;

fn fungsi_berisiko(bagi: i32) -> i32 {
    if bagi == 0 {
        panic!("Pembagi tidak boleh nol!");
    }
    100 / bagi
}

fn main() {
    // Pasang hook global agar setiap panic tercetak dengan format khusus
    panic::set_hook(Box::new(|info| {
        println!("[PANIC HOOK] Terdeteksi panic: {}", info);
    }));

    // Tangkap panic (seperti batas FFI atau sandbox worker)
    let hasil = panic::catch_unwind(|| fungsi_berisiko(0));
    match hasil {
        Ok(nilai) => println!("Sukses: {}", nilai),
        Err(_) => println!("Panic berhasil ditangkap dengan aman, program tetap berjalan!"),
    }

    println!("Hasil aman berikutnya: {:?}", panic::catch_unwind(|| fungsi_berisiko(4)));
}
```

> [!NOTE]
> `catch_unwind` **bukan** pengganti `Result` (`try/catch`), dan **tidak bekerja** jika `Cargo.toml` mengatur `panic = "abort"` di `[profile.release]` (yang sering dipakai untuk mengecilkan binary Docker/embedded karena menghilangkan tabel unwinding).

---

<div align="center">

⬅️ [Bab 32: Observability, Cache/Broker, Zero-Copy & GUI/ECS](../32-observability-cache-zero-copy-dan-gui-ecs/materi.md) · [📝 Kerjakan Soal Bab 33](./soal.md) · [Bab 34: Tower Service, JoinSet, Const Eval & PGO ➡️](../34-tower-joinset-const-eval-dan-pgo/materi.md)

</div>
