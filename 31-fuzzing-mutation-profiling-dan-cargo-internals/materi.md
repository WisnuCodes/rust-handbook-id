[🏠 Daftar Isi](../README.md) · [⬅️ Bab 30](../30-async-internals-pin-dan-sinkronisasi-std/materi.md) · [📝 Latihan Soal Bab 31](./soal.md)

# 🔬 Bab 31: Fuzzing, Mutation Testing, Profiling, & Cargo Internals

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 30](../30-async-internals-pin-dan-sinkronisasi-std/materi.md)** serta melengkapi strategi pengujian dari [Bab 10](../10-file-io-cli-dan-testing/materi.md) & [Bab 23](../23-testing-lanjutan-dan-async-ekosistem/materi.md) dan manajemen Cargo dari [Bab 11](../11-cargo-crates-macro-dan-ekosistem/materi.md). Selanjutnya di [Bab 32](../32-observability-cache-zero-copy-dan-gui-ecs/materi.md), kita menerapkannya pada layanan observability, cache, & GUI/ECS.
>
> **Fokus Pembahasan:**  
> Menulis unit test biasa hanya menguji skenario yang **terpikirkan oleh manusia**. Bab ini membahas alat-alat profesional Rust untuk menemukan bug tersembunyi (*edge case*), mengukur kualitas unit test, menginspeksi kode hasil macro, memprofil CPU/memori, dan mengelola fitur Cargo di workspace besar.

---

## 1. Fuzzing dengan `cargo-fuzz` (`libFuzzer`)

Fuzzing memberi ribuan hingga jutaan input acak terarah (*coverage-guided*) ke fungsi targetmu untuk menemukan **panic**, **index out of bounds**, atau **integer overflow** secara otomatis.

```bash
cargo install cargo-fuzz
cargo fuzz init          # Membuat folder fuzz/ di proyek
cargo fuzz run fuzz_parser
```

Contoh file `fuzz/fuzz_targets/fuzz_parser.rs`:

```rust,ignore
#![no_main]
use libfuzzer_sys::fuzz_target;

// Target: fungsi parser tidak boleh PANIC untuk byte acak apa pun!
// (Mengembalikan Err(...) boleh, tetapi panic/abort = bug!)
fuzz_target!(|data: &[u8]| {
    if let Ok(teks) = std::str::from_utf8(data) {
        let _ = proyek_ku::parse_header(teks);
    }
});
```

> [!TIP]
> Aturan emas fungsi yang di-fuzz: gunakan `.get(...)`, `.checked_add(...)`, dan `Result` alih-alih indexing `slice[i]`, `.unwrap()`, atau `a + b` yang berpotensi *overflow* saat input rusak!

### Menulis Fungsi yang "Fuzz-Safe" (Anti-Panic)

```rust
pub fn parse_kv_aman(input: &str) -> Result<(&str, u16), &'static str> {
    let (kunci, angka_str) = input.split_once('=').ok_or("Format harus kunci=angka")?;
    if kunci.trim().is_empty() {
        return Err("Kunci tidak boleh kosong");
    }
    let nilai = angka_str
        .trim()
        .parse::<u16>()
        .map_err(|_| "Nilai harus angka u16 valid")?;
    Ok((kunci.trim(), nilai))
}

fn main() {
    // Input aneh sekalipun tidak pernah panic!
    for kasus in ["port=8080", "", "=123", "port=999999", "\u{0000}=abc"] {
        println!("{:?} -> {:?}", kasus, parse_kv_aman(kasus));
    }
}
```

---

## 2. Mutation Testing (`cargo-mutants`) & Code Coverage (`cargo-llvm-cov`)

Sering kali code coverage 95% menipu karena test memanggil fungsi tetapi **tidak meng-assert hasilnya dengan benar**. Di sinilah **Mutation Testing** berperan:

| Tool | Cara Kerja | Fungsi Utama |
| :--- | :--- | :--- |
| **`cargo llvm-cov`** | Menjalankan `cargo test` dengan instrumentasi LLVM | Melihat baris/cabang mana yang belum tersentuh test (`--html` / `--lcov`) |
| **`cargo mutants`** | Secara otomatis *merusak* kodemu (misal mengubah `+` jadi `-`, `==` jadi `!=`, atau mengosongkan body fungsi), lalu menjalankan `cargo test` | Memastikan setiap perubahan bug ("mutant") **tertangkap gagal** oleh unit test. Mutant yang lolos = test terlalu lemah! |

```bash
# Cek coverage berbasis LLVM
cargo install cargo-llvm-cov
cargo llvm-cov --open

# Uji kualitas test dengan mutasi kode otomatis
cargo install cargo-mutants
cargo mutants
```

---

## 3. Inspeksi Macro (`cargo-expand`) & Profiling Performa

### A. Melihat Kode Asli Hasil Macro (`cargo-expand`)
Saat bingung kenapa `#[derive(Serialize)]` atau `macro_rules!` error atau ingin belajar kode apa yang sebenarnya dihasilkan compiler:

```bash
cargo install cargo-expand
cargo expand                 # Tampilkan seluruh kode setelah macro di-expand
cargo expand modul::fungsi   # Fokus ke item tertentu saja
```

### B. CPU & Heap Profiling (`flamegraph` & `dhat`)
Jangan menebak bagian kode mana yang lambat — ukur dulu (*profile first*):

| Alat | Fokus Pengukuran | Cara Pakai Singkat |
| :--- | :--- | :--- |
| **`cargo-flamegraph`** | CPU time (*hot path* fungsi paling lama berjalan) | `cargo install flamegraph` lalu `cargo flamegraph --bin app` (menghasilkan `flamegraph.svg`) |
| **`dhat` (crate)** | Alokasi heap: total alokasi, *peak memory*, dan lokasi kode paling boros alokasi | Pasang `#[global_allocator] static ALLOC: dhat::Alloc = dhat::Alloc;` pada test/benchmark |
| **`[profile.release] debug = true`** | Simbol debug agar nama fungsi tampil jelas di flamegraph | Tambahkan `debug = true` sementara saat profiling |

---

## 4. Cargo Internals: Feature Flags, `dep:`, & Feature Unification

Di proyek multi-crate (*workspace*), fitur Cargo bekerja secara **aditif (digabung)** di seluruh graph dependensi.

```toml
[features]
default = ["json"]
json = ["dep:serde_json"]       # `dep:` mencegah crate opsional otomatis jadi fitur terpisah
metrik = ["dep:prometheus"]
full = ["json", "metrik"]

[dependencies]
serde_json = { version = "1", optional = true }
prometheus = { version = "0.13", optional = true }
```

### Aturan Penting Feature Flags (Wajib Dihindari Saat Desain Crate)

1. **Fitur harus bersifat *additive* (menambah kemampuan):** Jangan buat fitur `no_std` yang justru *menghapus* implementasi trait saat diaktifkan; buat fitur `std` yang *menambah* dukungan `std`. Mengapa? Karena jika crate A mengaktifkan fitur `foo` dan crate B tidak, Cargo mengompilasi dependensi dengan **gabungan (union)** semua fitur (`foo` aktif untuk keduanya!).
2. **Aktifkan `resolver = "2"`** (otomatis default di Edition 2021 & 2024) agar fitur dev-dependency / target OS berbeda tidak saling bocor ke build produksi.
3. **Conditional compilation `#[cfg(feature = "...")]`:**

```rust
#[cfg(feature = "mode_ketat")]
const BATAS_MAKS: usize = 10;

#[cfg(not(feature = "mode_ketat"))]
const BATAS_MAKS: usize = 100;

fn main() {
    println!("Batas aktif saat kompilasi: {}", BATAS_MAKS);
}
```

> [!TIP]
> Untuk mengetes kombinasi feature flag agar tidak ada error saat fitur tertentu dimatikan, gunakan tool **`cargo hack`** (`cargo hack check --feature-powerset`) di pipeline CI!

---

<div align="center">

⬅️ [Bab 30: Async Internals, Pin & Sinkronisasi Std](../30-async-internals-pin-dan-sinkronisasi-std/materi.md) · [📝 Kerjakan Soal Bab 31](./soal.md) · [Bab 32: Observability, Cache, Zero-Copy & GUI/ECS ➡️](../32-observability-cache-zero-copy-dan-gui-ecs/materi.md)

</div>
