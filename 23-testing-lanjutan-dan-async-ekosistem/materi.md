[🏠 Daftar Isi](../README.md) · [⬅️ Bab 22](../22-networking-web-api-database-dan-logging/materi.md) · [📝 Latihan Soal Bab 23](./soal.md)

# 🔴 Bab 23: Testing Lanjutan (Trait Mocking) & Async Ekosistem (`Semaphore`, `Stream`, Shutdown)

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini adalah **lanjutan langsung dari [Bab 22 (Networking, Web API, Database & Logging)](../22-networking-web-api-database-dan-logging/materi.md)** serta kelanjutan async dari [Bab 18](../18-concurrency-lanjutan-dan-async-praktis/materi.md) dan testing dasar di [Bab 10](../10-file-io-cli-dan-testing/materi.md). Di sini kita menguji backend tanpa DB nyata lewat **Trait DI Mocking**, `proptest`, `criterion`, `Semaphore`/`broadcast`/`Stream`, & *Graceful Shutdown* sebelum masuk ke metaprogramming & target non-standar di [Bab 24](../24-proc-macro-build-script-no-std-dan-wasm/materi.md).
>
> **Target Belajar Bab Ini:**
> - Merancang kode yang mudah diuji (*testable*) menggunakan **Trait-based Dependency Injection & Mocking** tanpa perlu database atau jaringan asli saat `cargo test`.
> - Mengenal **Property-Based Testing (`proptest`)** dan **Micro-Benchmarking (`criterion`)**.
> - Menguasai primitif sinkronisasi `tokio::sync` lanjutan: **`Semaphore`**, **`oneshot`**, **`broadcast`**, **`Stream`**, dan **Graceful Shutdown** (`Ctrl+C`).

---

## 1. Mocking di Rust Menggunakan Trait (*Dependency Injection*)

Di Rust, kamu tidak perlu memanipulasi fungsi secara paksa saat runtime seperti *monkey patching* di Python/JavaScript. Cara paling idiomatik dan super cepat di Rust adalah:
1. Definisikan kontrak ketergantungan eksternal (misal pengirim email, query DB, jam sistem) sebagai sebuah **`trait`**.
2. Di aplikasi produksi, masukkan implementasi asli (`EmailSmtp`).
3. Di unit test, masukkan implementasi palsu (`MockEmail`) yang hanya mencatat pesan ke `Vec<String>`!

```rust
use std::cell::RefCell;

// 1. Kontrak abstrak untuk pengirim notifikasi
trait PengirimPesan {
    fn kirim(&self, tujuan: &str, isi: &str) -> Result<(), String>;
}

// 2. Layanan bisnis tidak peduli apakah pengirimnya asli atau mock!
struct LayananOrder<'a, P: PengirimPesan> {
    pengirim: &'a P,
}

impl<'a, P: PengirimPesan> LayananOrder<'a, P> {
    fn selesaikan_order(&self, email: &str, order_id: u64) -> Result<(), String> {
        if email.trim().is_empty() {
            return Err(String::from("Email kosong"));
        }
        let pesan = format!("Order #{order_id} berhasil diproses!");
        self.pengirim.kirim(email, &pesan)
    }
}

// 3. Mock untuk unit test (menyimpan riwayat panggilan ke Vec lokal)
struct MockPengirim {
    terkirim: RefCell<Vec<(String, String)>>,
}

impl MockPengirim {
    fn baru() -> Self {
        Self { terkirim: RefCell::new(vec![]) }
    }
}

impl PengirimPesan for MockPengirim {
    fn kirim(&self, tujuan: &str, isi: &str) -> Result<(), String> {
        self.terkirim.borrow_mut().push((tujuan.to_string(), isi.to_string()));
        Ok(())
    }
}

fn main() {
    let mock = MockPengirim::baru();
    let layanan = LayananOrder { pengirim: &mock };
    layanan.selesaikan_order("budi@mail.id", 101).unwrap();
    println!("Catatan terkirim di mock: {:?}", mock.terkirim.borrow());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tes_order_mengirim_notifikasi() {
        let mock = MockPengirim::baru();
        let layanan = LayananOrder { pengirim: &mock };

        layanan.selesaikan_order("ani@mail.id", 55).unwrap();

        let log = mock.terkirim.borrow();
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].0, "ani@mail.id");
        assert!(log[0].1.contains("#55"));
    }
}
```

---

## 2. Property-Based Testing (`proptest`) & Benchmarking (`criterion`)

- **Unit test biasa** hanya menguji beberapa input yang kamu tebak (`2 + 2 == 4`).
- **Property-Based Testing (`proptest`)** otomatis menghasilkan **ratusan input acak** (string kosong, emoji, angka ekstrem, negatif) untuk memverifikasi *sifat/invarian* fungsi — misalnya *"encode lalu decode harus selalu kembali ke data semula"*!
- **Benchmarking (`criterion`)** mengukur performa kode dalam nanodetik secara statistik (menghilangkan *noise* OS, pemanasan cache CPU, dan membandingkan regresi performa antar commit).

> [!NOTE]
> Contoh di bawah menggunakan crate eksternal `proptest` (`[dev-dependencies]`) sehingga diberi label `ignore`.

```rust,ignore
use proptest::prelude::*;

fn balik_dua_kali(s: &str) -> String {
    let sekali: String = s.chars().rev().collect();
    sekali.chars().rev().collect()
}

proptest! {
    #[test]
    fn tes_balik_dua_kali_selalu_sama(teks in "\\PC*") {
        prop_assert_eq!(balik_dua_kali(&teks), teks);
    }
}
```

---

## 3. Async Ekosistem Lanjutan (`tokio::sync`, `Stream`, & Graceful Shutdown)

| Primitif `tokio::sync` | Kegunaan Utama |
| :--- | :--- |
| **`oneshot`** | Mengirim **tepat 1 balasan** dari worker ke pemanggil (pola *request-response* internal) |
| **`broadcast`** | 1 pengirim, **banyak penerima** (setiap subscriber mendapat salinan pesan yang sama, misal *event bus* / *shutdown signal*) |
| **`watch`** | Menyimpan 1 nilai konfigurasi terbaru dan memberi tahu subscriber tiap kali nilainya berubah |
| **`Semaphore`** | Membatasi jumlah task konkuren maksimal yang boleh berjalan bersamaan (*rate limiting* / batas koneksi!) |

**Graceful Shutdown** sangat penting di server produksi: saat server menerima `Ctrl+C` (`SIGTERM`), server **berhenti menerima koneksi baru**, tetapi **menunggu request yang sedang berjalan selesai dengan rapi** sebelum menutup proses.

```rust,ignore
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{oneshot, Semaphore};
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    // 1. Semaphore: batasi maksimal hanya 2 pekerjaan berat bersamaan
    let batas = Arc::new(Semaphore::new(2));
    let mut tasks = vec![];

    for id in 1..=5 {
        let sem = Arc::clone(&batas);
        tasks.push(tokio::spawn(async move {
            let _izin = sem.acquire().await.unwrap(); // Menunggu jika sudah 2 aktif
            println!("Task #{id} berjalan...");
            sleep(Duration::from_millis(50)).await;
        }));
    }
    for t in tasks { t.await.unwrap(); }

    // 2. oneshot: menerima 1 hasil dari background task
    let (tx, rx) = oneshot::channel();
    tokio::spawn(async move {
        let _ = tx.send("Data siap!");
    });
    println!("Dari oneshot: {}", rx.await.unwrap());

    // 3. Pola Graceful Shutdown di server (berhenti saat Ctrl+C ditekan):
    // tokio::select! {
    //     _ = jalankan_server() => {},
    //     _ = tokio::signal::ctrl_c() => {
    //         println!("Sinyal Ctrl+C diterima, menutup server dengan rapi...");
    //     }
    // }
}
```

**Mengenal `Stream` (Iterator Versi Async):**
Jika `Iterator` menghasilkan item lewat `next() -> Option<Item>` secara sinkron, **`futures::Stream`** (atau `tokio_stream`) menghasilkan item secara **asinkron dari waktu ke waktu** (`while let Some(item) = stream.next().await { ... }`), sangat ideal untuk membaca *WebSocket frames*, *SSE events*, atau baris data jaringan besar!

---

<div align="center">

⬅️ [Bab 22: Networking, Web API, Database & Tracing](../22-networking-web-api-database-dan-logging/materi.md) · [📝 Kerjakan Soal Bab 23](./soal.md) · ➡️ [Bab 24: `build.rs`, Proc Macro, `no_std`, WASM & GUI](../24-proc-macro-build-script-no-std-dan-wasm/materi.md)

</div>
