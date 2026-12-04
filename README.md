<div align="center">

# 🦀 Belajar Rust Lengkap — Dari Nol Hingga Mahir

**Kurikulum Pemrograman Rust Terstruktur, Detail, dan Praktis dalam Bahasa Indonesia**

[![Level](https://img.shields.io/badge/Level-Pemula%20hingga%20Mahir-orange?style=flat-square)](#peta-kurikulum-lengkap)
[![Bab](https://img.shields.io/badge/Materi-47%20Bab%20Lengkap-blue?style=flat-square)](#peta-kurikulum-lengkap)
[![Soal](https://img.shields.io/badge/Latihan-190%2B%20Soal%20%26%20Pembahasan-green?style=flat-square)](#peta-kurikulum-lengkap)
[![Bahasa](https://img.shields.io/badge/Bahasa-Indonesia-red?style=flat-square)](#cara-menggunakan-repositori-ini)

*Dilengkapi diagram visual, contoh kode siap jalan, pembahasan kesalahan umum pemula, referensi lengkap seluruh fungsi Iterator & Koleksi, serta soal bertingkat dengan kunci jawaban tersembunyi.*

</div>

---

## Cara Menggunakan Repositori Ini

> [!TIP]
> **Alur Belajar Paling Efektif:**
> 1. Buka **`materi.md`** di tiap bab — pahami konsep, lihat diagram alurnya, dan coba jalankan contoh kodenya.
> 2. Kerjakan **`soal.md`** — coba tulis kode sendiri dulu. Jika buntu, buka bagian **💡 Petunjuk**, dan baru buka **✅ Kunci Jawaban & Pembahasan** setelah selesai mencoba.
> 3. Cek kesalahan umum di tiap bab agar tidak terjebak error yang sama.

### 🧭 Rekomendasi 3 Jalur Belajar (Agar Tidak Bingung Urutan dari 47 Bab)

Tidak harus membaca Bab `01 ➔ 46` secara linear sebelum membuat proyek. Pilih jalur sesuai target belajarmu:

| Jalur | Urutan Bab yang Direkomendasikan | Cocok Untuk |
| :--- | :--- | :--- |
| **🟢 Jalur Inti (Wajib Semua Pemula)** | [Bab 00](./00-cheatsheet-sintaks-dan-fungsi-rust.md) · **01–05** ➔ [Bab 06](./06-proyek-mini-dan-tantangan/tantangan-akhir.md) ➔ **07–12** ➔ **[Bab 40–46](./40-klinik-error-compiler-split-borrowing-dan-struktur-rekursif/materi.md)** | Menguasai inti bahasa, menghindari error compiler, & siap membuat program apa pun |
| **🟡 Jalur Backend, CLI, & Aplikasi** | Selesaikan Jalur Inti ➔ **13–17**, **19**, **22–23**, **27**, **32**, **36**, & Capstone **[Bab 39](./39-proyek-capstone-backend-produksi/materi.md)** | Membuat REST API (`axum`), SQL/Redis, CLI (`clap`), gRPC, observability, & Docker |
| **🔴 Jalur Systems, Internals, & Spesialis** | Selesaikan Jalur Inti ➔ **18**, **20–21**, **24–26**, **28–31**, **33–35**, **37–38** | Mendalami `unsafe`/Miri, async internals (`Future`/`Pin`), FFI/C++, embedded, & *strict provenance* |

---

## Peta Alur Belajar Visual

```mermaid
flowchart LR
    A["🟢 Fondasi\nBab 01 & 08\nSintaks, Operator, Format"] --> B["🟢 Inti Rust\nBab 02 & 07\nOwnership, Struct, String"]
    B --> C["🟡 Olah Data\nBab 03 & 13\nIterator & Koleksi Lengkap"]
    C --> D["🟡 Abstraksi\nBab 04, 09 & 14\nError, Generics, Trait, Parsing"]
    D --> E["🟡 Proyek Nyata\nBab 10 & 11\nFile I/O, Testing, Cargo, Macro"]
    E --> F["🔴 Tingkat Lanjut\nBab 05 & 15\nLifetime, Smart Pointer, Async, Unsafe"]
    F --> G["🚀 Skala Produksi & Ekosistem\nBab 16 – 38\nTrait, Async, Edition 2024, Systems, Embedded, C++ & AI/ML"]
    G --> H["🏆 Tantangan, Penguasaan Inti & Capstone\nBab 06, 12, 39 & 40 – 46\nProyek, Klinik Error, Desain API, Ownership & Capstone"]
```

---

## Peta Kurikulum Lengkap

| Bab | Topik & Cakupan Materi | Tingkat | Materi | Latihan |
| :---: | :--- | :---: | :---: | :---: |
| **00** | **Cheatsheet Sintaks, Iterator, Combinator, Smart Pointer & Klinik Error** | 📌 Referensi | [Buka Cheatsheet](./00-cheatsheet-sintaks-dan-fungsi-rust.md) | — |
| **01** | **Dasar & Sintaks:** Hello World, `let`/`mut`, tipe data, tuple, array, fungsi `fn`, `if`, `loop`/`while`/`for`, `&str` vs `String` | 🟢 Mudah | [Materi](./01-dasar-dan-sintaks/materi.md) | [Soal](./01-dasar-dan-sintaks/soal.md) |
| **02** | **Ownership, Borrowing, Struct & Enum:** Move vs Copy, `&` vs `&mut`, Slice, `struct`, `impl`, `enum`, `match`, `if let` | 🟢 Mudah–Menengah | [Materi](./02-ownership-borrowing-dan-struct/materi.md) | [Soal](./02-ownership-borrowing-dan-struct/soal.md) |
| **03** | **Koleksi, Closure & SEMUA Fungsi Iterator:** `Vec`, `HashMap`, `HashSet`, `Fn`/`FnMut`/`FnOnce`, seluruh *Generator, Adapter, & Consumer* `std::iter` | 🟡 Menengah | [Materi](./03-koleksi-closure-dan-iterator/materi.md) | [Soal](./03-koleksi-closure-dan-iterator/soal.md) |
| **04** | **Error Handling, Generics, Trait & Modul:** `Option`, `Result`, `?`, `panic!`, `<T>`, `Trait`, `#[derive]`, `mod`/`pub`/`use` | 🟡 Menengah–Susah | [Materi](./04-error-handling-generics-dan-trait/materi.md) | [Soal](./04-error-handling-generics-dan-trait/soal.md) |
| **05** | **Lifetimes, Smart Pointers, Concurrency & Async:** `'a`, `Box`, `Rc`, `Arc`, `RefCell`, `thread`, `mpsc::channel`, `Mutex`, `async`/`await` | 🔴 Susah | [Materi](./05-lanjutan-lifetime-smart-pointer-async/materi.md) | [Soal](./05-lanjutan-lifetime-smart-pointer-async/soal.md) |
| **06** | **Proyek Mini & Tantangan Akhir:** Query Engine Pegawai, Parser Log Server, & In-Memory Cache Generik | 🏆 Proyek | — | [Tantangan](./06-proyek-mini-dan-tantangan/tantangan-akhir.md) |
| **07** | **Manipulasi String & Parsing Teks:** UTF-8, `char`, `format!`, `trim`, `replace`, `split_once`, `lines`, `with_capacity` | 🟡 Menengah | [Materi](./07-string-slice-dan-manipulasi-teks/materi.md) | [Soal](./07-string-slice-dan-manipulasi-teks/soal.md) |
| **08** | **Kompilasi, Komentar, Literal, Operator & Format Specifier:** `rustc`, `///`, hex/biner/oktal, raw string, `const`/`static`, **Bitwise**, **Format Specifier** | 🟢 Mudah–Menengah | [Materi](./08-kompilasi-komentar-literal-operator-dan-format/materi.md) | [Soal](./08-kompilasi-komentar-literal-operator-dan-format/soal.md) |
| **09** | **Pattern Matching Lanjutan & Parsing:** `\|`, `..=`, guard `if`, `@` binding, slice pattern, `while let`, `let ... else`, labeled `loop`, `FromStr` | 🟡 Menengah–Susah | [Materi](./09-pattern-matching-lanjutan-dan-parsing/materi.md) | [Soal](./09-pattern-matching-lanjutan-dan-parsing/soal.md) |
| **10** | **File I/O, CLI & Unit Testing:** `std::fs`, `OpenOptions`, `BufReader`/`BufWriter`, `PathBuf`, `env::args`, `stdin`, `#[test]` | 🟡 Menengah–Susah | [Materi](./10-file-io-cli-dan-testing/materi.md) | [Soal](./10-file-io-cli-dan-testing/soal.md) |
| **11** | **Cargo, Macro & Ekosistem Crates:** `Cargo.toml`, perintah Cargo, workspace, `macro_rules!`, `dbg!`, `serde`, `itertools`, `tokio`, `axum` | 🟡 Menengah–Susah | [Materi](./11-cargo-crates-macro-dan-ekosistem/materi.md) | [Soal](./11-cargo-crates-macro-dan-ekosistem/soal.md) |
| **12** | **Bank Soal Komprehensif:** Latihan soal campuran lintas bab beserta pembahasan lengkap | 🎯 Semua Level | — | [🟢 Mudah](./12-bank-soal-komprehensif/level-1-mudah.md) · [🟡 Menengah](./12-bank-soal-komprehensif/level-2-menengah.md) · [🔴 Susah](./12-bank-soal-komprehensif/level-3-susah.md) |
| **13** | **Semua Method Koleksi & Struktur Data:** `Vec`, `VecDeque`, `HashMap`, `BTreeMap`, `HashSet`, `BTreeSet`, `BinaryHeap` | 🟡 Menengah–Susah | [Materi](./13-semua-method-koleksi-dan-struktur-data/materi.md) | [Soal](./13-semua-method-koleksi-dan-struktur-data/soal.md) |
| **14** | **Standard Library Traits & Operator Overloading:** `Default`, `TryFrom`/`TryInto`, `AsRef`, `Deref`, `Drop`, `std::ops` (`+`, `-`, `+=`, `[]`) | 🟡 Menengah–Susah | [Materi](./14-trait-standar-dan-operator-overloading/materi.md) | [Soal](./14-trait-standar-dan-operator-overloading/soal.md) |
| **15** | **Type System Lanjutan, `Cow`, `LazyLock` & `unsafe`:** Newtype, `Cow`, `LazyLock`, `!`, `PhantomData`, raw pointer & `unsafe` | 🔴 Susah | [Materi](./15-fitur-lanjutan-type-system-dan-unsafe/materi.md) | [Soal](./15-fitur-lanjutan-type-system-dan-unsafe/soal.md) |
| **16** | **Trait Lanjutan, `Deref` & Arsitektur Multi-File:** `Display`, `Deref`, `dyn Trait`, Associated Types, Supertrait, `lib.rs`, Integration & Doc Test | 🟡 Menengah–Susah | [Materi](./16-trait-lanjutan-deref-dan-arsitektur-modul/materi.md) | [Soal](./16-trait-lanjutan-deref-dan-arsitektur-modul/soal.md) |
| **17** | **Error Handling Industri, Waktu & OS Command:** `std::error::Error`, `thiserror`, `anyhow`, `Instant`/`Duration`, `env::var`, `process::Command` | 🟡 Menengah–Susah | [Materi](./17-error-handling-industri-waktu-dan-os/materi.md) | [Soal](./17-error-handling-industri-waktu-dan-os/soal.md) |
| **18** | **Concurrency Lanjutan & Async Praktis:** `thread::scope`, `Weak`, `Cell`, `RwLock`, `AtomicUsize`, `tokio` (`join!`, `select!`), & `Pin` | 🔴 Susah | [Materi](./18-concurrency-lanjutan-dan-async-praktis/materi.md) | [Soal](./18-concurrency-lanjutan-dan-async-praktis/soal.md) |
| **19** | **Type-State (`PhantomData`), Const Generics & Crates:** Type-State, `<const N: usize>`, `serde`, `clap`, Proc Macro, FFI & `clippy` | 🔴 Susah | [Materi](./19-type-state-const-generics-serde-dan-cli/materi.md) | [Soal](./19-type-state-const-generics-serde-dan-cli/soal.md) |
| **20** | **Custom `Iterator`, Closure Return & `std::mem`:** `Iterator`, `IntoIterator`, `FromIterator`, `impl Fn`/`fn()`, `mem::take`/`replace`/`swap`, `#[repr(C)]` | 🟡 Menengah | [Materi](./20-custom-iterator-closure-dan-std-mem/materi.md) | [Soal](./20-custom-iterator-closure-dan-std-mem/soal.md) |
| **21** | **Lifetime Lanjutan & Manual `Eq`/`Ord`/`Hash`/`Borrow`:** Elision rules, `<'a, 'b>`, HRTB `for<'a>`, `total_cmp`, `Borrow<Q>` | 🔴 Susah | [Materi](./21-lifetime-lanjutan-dan-trait-eq-ord-hash-borrow/materi.md) | [Soal](./21-lifetime-lanjutan-dan-trait-eq-ord-hash-borrow/soal.md) |
| **22** | **Networking, Web API, Database SQL & Logging:** `std::net` (`TcpListener`), `axum`, `reqwest`, `sqlx`/`rusqlite`, `tracing` | 🟡 Menengah–Susah | [Materi](./22-networking-web-api-database-dan-logging/materi.md) | [Soal](./22-networking-web-api-database-dan-logging/soal.md) |
| **23** | **Testing Lanjutan & Async Ekosistem:** Trait DI Mocking, `proptest`, `criterion`, `Semaphore`, `oneshot`, `broadcast`, `Stream`, Graceful Shutdown | 🔴 Susah | [Materi](./23-testing-lanjutan-dan-async-ekosistem/materi.md) | [Soal](./23-testing-lanjutan-dan-async-ekosistem/soal.md) |
| **24** | **`build.rs`, Proc Macro, `#![no_std]`, WASM & GUI/Game:** Build script, `syn`/`quote`, `core`, `wasm-bindgen`, `tauri`, `egui`, `bevy` | 🔴 Susah | [Materi](./24-proc-macro-build-script-no-std-dan-wasm/materi.md) | [Soal](./24-proc-macro-build-script-no-std-dan-wasm/soal.md) |
| **25** | **`Send`/`Sync`, `rayon`, Sealed Trait, GATs & Variance:** Auto-trait keamanan thread, `.par_iter()`, Sealed trait, Lending iterator | 🔴 Susah | [Materi](./25-send-sync-rayon-dan-type-system-ekstrem/materi.md) | [Soal](./25-send-sync-rayon-dan-type-system-ekstrem/soal.md) |
| **26** | **`unsafe` Lanjutan & Miri:** `UnsafeCell`, `MaybeUninit`, `NonNull`, `ManuallyDrop` & deteksi UB dengan `cargo miri test` | 🔴 Susah | [Materi](./26-unsafe-lanjutan-maybeuninit-unsafecell-dan-miri/materi.md) | [Soal](./26-unsafe-lanjutan-maybeuninit-unsafecell-dan-miri/soal.md) |
| **27** | **Regex, Parsing, Kriptografi & Real-Time:** Parser combinator, `regex`/`csv`/`toml`, `argon2`, JWT, `zeroize`, WebSocket & gRPC `tonic` | 🟡 Menengah–Susah | [Materi](./27-regex-parsing-kriptografi-dan-realtime/materi.md) | [Soal](./27-regex-parsing-kriptografi-dan-realtime/soal.md) |
| **28** | **Binding Lintas Bahasa, Docker & Security Audit:** `PyO3`, `napi-rs`, ABI `extern "C"`, `musl` Docker ~15MB, `cargo audit` & `cargo deny` | 🔴 Susah | [Materi](./28-binding-lintas-bahasa-docker-dan-security/materi.md) | [Soal](./28-binding-lintas-bahasa-docker-dan-security/soal.md) |
| **29** | **DST (`?Sized`), Async Trait, `macro_rules!` & Fitur `std`:** `Box<str>`, AFIT, `PhantomData` dropck, TT muncher, `Any`, `Cursor`/`Seek`, `NonZero*` | 🔴 Susah | [Materi](./29-dst-async-trait-macro-dan-std-tersembunyi/materi.md) | [Soal](./29-dst-async-trait-macro-dan-std-tersembunyi/soal.md) |
| **30** | **Async Internals (`Future`, `Pin`) & Sinkronisasi `std`:** Manual `Future`/`Waker`/executor, `Pin`/`Unpin`, `Condvar`, `Barrier`, `OnceLock` | 🔴 Susah | [Materi](./30-async-internals-pin-dan-sinkronisasi-std/materi.md) | [Soal](./30-async-internals-pin-dan-sinkronisasi-std/soal.md) |
| **31** | **Fuzzing, Mutation Testing, Profiling & Cargo Internals:** `cargo-fuzz`, `cargo-mutants`, `cargo-llvm-cov`, `cargo-expand`, `flamegraph`, `dep:` features | 🟡 Menengah–Susah | [Materi](./31-fuzzing-mutation-profiling-dan-cargo-internals/materi.md) | [Soal](./31-fuzzing-mutation-profiling-dan-cargo-internals/soal.md) |
| **32** | **Observability, Cache/Broker, Zero-Copy, SIMD & GUI/ECS:** Prometheus, OpenTelemetry, Redis, `rkyv`, `postcard`, SIMD, `egui` & `bevy` | 🔴 Susah | [Materi](./32-observability-cache-zero-copy-dan-gui-ecs/materi.md) | [Soal](./32-observability-cache-zero-copy-dan-gui-ecs/soal.md) |
| **33** | **Systems — Allocator, `mmap`, I/O Safety & Panic Internals:** `GlobalAlloc`, `bumpalo`, `memmap2`, `OwnedFd`/`BorrowedFd`, `set_hook` & `catch_unwind` | 🔴 Susah | [Materi](./33-systems-allocator-mmap-dan-panic-internals/materi.md) | [Soal](./33-systems-allocator-mmap-dan-panic-internals/soal.md) |
| **34** | **`tower::Service`, `JoinSet`, `const` Eval, Orphan Rule & PGO:** Middleware Layer, `JoinSet`, `io_uring`, `const fn`/`const {}`, Newtype & `cargo-pgo` | 🔴 Susah | [Materi](./34-tower-joinset-const-eval-dan-pgo/materi.md) | [Soal](./34-tower-joinset-const-eval-dan-pgo/soal.md) |
| **35** | **Verifikasi Formal, Embedded, Data & GPU:** `loom`, `kani`, `embassy`/`heapless`/`defmt`, `polars`/Arrow & `wgpu` Compute Shader | 🔴 Susah | [Materi](./35-verifikasi-loom-kani-embedded-polars-dan-wgpu/materi.md) | [Soal](./35-verifikasi-loom-kani-embedded-polars-dan-wgpu/soal.md) |
| **36** | **Edition 2024, Cancellation Safety & `rustls`/QUIC:** `AsyncFn`, `+ use<'a>`, `#[expect]`, `CancellationToken`, `rustls` & `quinn` | 🔴 Susah | [Materi](./36-edition-2024-cancellation-safety-dan-rustls-quic/materi.md) | [Soal](./36-edition-2024-cancellation-safety-dan-rustls-quic/soal.md) |
| **37** | **`bindgen`/`cxx`, `asm!`, Build Speed & CI/CD:** Interop C/C++, `asm!`, `lld`/`sccache`/`nextest`, `cargo-zigbuild` & `cargo-dist` | 🟡 Menengah–Susah | [Materi](./37-cxx-bindgen-asm-build-speed-dan-cicd/materi.md) | [Soal](./37-cxx-bindgen-asm-build-speed-dan-cicd/soal.md) |
| **38** | **Fitur Rust 1.86–1.88+, Provenance, Plugin & AI/ML:** Trait Upcasting, Let Chains, *Strict Provenance*, `libloading`, Monorepo & `candle` | 🔴 Susah | [Materi](./38-fitur-rust-terbaru-provenance-plugin-dan-workspace/materi.md) | [Soal](./38-fitur-rust-terbaru-provenance-plugin-dan-workspace/soal.md) |
| **39** | **🏆 Proyek Capstone Backend Produksi:** Arsitektur Clean Workspace `domain` + `server` (`axum`, `sqlx`, `redis`, Prometheus, `musl` Docker) | 🏆 Capstone | [Materi](./39-proyek-capstone-backend-produksi/materi.md) | [Soal](./39-proyek-capstone-backend-produksi/soal.md) |
| **40** | **🩺 Klinik Error Compiler, *Split Borrowing* & Tree/Graph:** `E0382`, `E0507`, `E0502`, `E0716`, `Box<Node>` & *Index-Based Arena* | 🟡 Menengah | [Materi](./40-klinik-error-compiler-split-borrowing-dan-struktur-rekursif/materi.md) | [Soal](./40-klinik-error-compiler-split-borrowing-dan-struktur-rekursif/soal.md) |
| **41** | **🧭 *Method Resolution*, Konversi Tipe & Desain API:** *Auto-Deref*, `AsRef`/`Into`/`ToOwned`, *Builder Pattern*, `#[non_exhaustive]` & RAII Guard | 🟡 Menengah | [Materi](./41-method-resolution-konversi-tipe-dan-api-design/materi.md) | [Soal](./41-method-resolution-konversi-tipe-dan-api-design/soal.md) |
| **42** | **🔍 Membaca `docs.rs`, Debugging & *Rust Mindset*:** Signature panjang, *Blanket Impl*, `RUST_BACKTRACE`, `dbg!`, & Transisi OOP ➔ Rust | 🟢 Mudah–Menengah | [Materi](./42-membaca-docs-rs-debugging-dan-rust-mindset/materi.md) | [Soal](./42-membaca-docs-rs-debugging-dan-rust-mindset/soal.md) |
| **43** | **🔐 *Partial Move*, *Interior Mutability* & *Closure Capture*:** `ref` destructuring, `mem::drop`, `Cell`/`RefCell` (`try_borrow_mut`) & *Disjoint Capture* | 🟡 Menengah | [Materi](./43-partial-move-interior-mutability-dan-closure-capture/materi.md) | [Soal](./43-partial-move-interior-mutability-dan-closure-capture/soal.md) |
| **44** | **🔢 Combinator `Option`/`Result` & Keamanan Numerik:** `.transpose()`, `.and_then()`, `.or_else()`, jebakan `as` vs `try_from`, & `f64` vs integer sen | 🟢 Mudah–Menengah | [Materi](./44-combinator-option-result-dan-keamanan-numerik/materi.md) | [Soal](./44-combinator-option-result-dan-keamanan-numerik/soal.md) |
| **45** | **🎯 Jebakan Halus Ownership & Iterasi:** Miskonsepsi `T: 'static`, Temporary Scope `match`/`while let`, `.retain_mut()`, `.split_at_mut()`, & *Match Ergonomics* | 🟡 Menengah | [Materi](./45-jebakan-halus-static-temporary-scope-dan-iterasi/materi.md) | [Soal](./45-jebakan-halus-static-temporary-scope-dan-iterasi/soal.md) |
| **46** | **⚡ *Two-Phase Borrows*, APIT, `ControlFlow` & Slice Cepat:** `v.push(v.len())`, `impl Trait` vs `<T>`, `ControlFlow`, `.partition_point()` & `sort_unstable` | 🟡 Menengah | [Materi](./46-two-phase-borrows-apit-controlflow-dan-algoritma-slice/materi.md) | [Soal](./46-two-phase-borrows-apit-controlflow-dan-algoritma-slice/soal.md) |

---

## Indeks Cepat Topik (Cari Materi Secara Langsung)

<details>
<summary>🔎 Klik untuk membuka daftar lengkap topik A–Z beserta tautan langsung</summary>

| Topik | Lokasi Materi |
| :--- | :--- |
| Hello World & `println!` | [Bab 01](./01-dasar-dan-sintaks/materi.md#1-program-pertama--macro-println) |
| Proses Kompilasi (`rustc` & `cargo`) | [Bab 08](./08-kompilasi-komentar-literal-operator-dan-format/materi.md#1-proses-kompilasi-di-rust-rustc--cargo) |
| Komentar Kode (`//`, `/* */`, `///`, `//!`) | [Bab 08](./08-kompilasi-komentar-literal-operator-dan-format/materi.md#2-komentar-kode) |
| Literal Angka (`0xff`, `0b`, `0o`, `b'A'`) & String (`r#"..."#`) | [Bab 08](./08-kompilasi-komentar-literal-operator-dan-format/materi.md#3-literal-angka-karakter--string) |
| Variabel (`let`, `let mut`, shadowing) & Semua Tipe Data | [Bab 01 — Variabel](./01-dasar-dan-sintaks/materi.md#2-variabel-let-mut-const-dan-shadowing) & [Semua Tipe Data](./01-dasar-dan-sintaks/materi.md#3-semua-tipe-data-di-rust-penjelasan-lengkap--detail) |
| Konstanta (`const` & `static`) | [Bab 08](./08-kompilasi-komentar-literal-operator-dan-format/materi.md#4-konstanta-const-vs-static) |
| Operator Aritmatika, Relasional, Logika & Bitwise | [Bab 08](./08-kompilasi-komentar-literal-operator-dan-format/materi.md#5-semua-operator-di-rust) |
| Format Specifier (`{}`, `{:?}`, `{:b}`, `{:x}`, `{:.2}`, `{:>10}`) | [Bab 08](./08-kompilasi-komentar-literal-operator-dan-format/materi.md#6-format-specifier-lengkap-println--format) |
| Kontrol Alur (`if`, `loop`, `while`, `for`) & Labeled Loop | [Bab 01](./01-dasar-dan-sintaks/materi.md#5-kontrol-alur-ifelse-loop-while-for) & [Bab 09](./09-pattern-matching-lanjutan-dan-parsing/materi.md#3-labeled-loop-outer-loop) |
| Array, Tuple, Slice, & Fungsi (`fn`) | [Bab 01 — Tipe Compound](./01-dasar-dan-sintaks/materi.md#b-tipe-compound-gabungan-beberapa-nilai) & [Fungsi](./01-dasar-dan-sintaks/materi.md#4-fungsi-fn--konsep-expression-vs-statement) |
| Ownership, Borrowing (`&` / `&mut`), & Slice | [Bab 02](./02-ownership-borrowing-dan-struct/materi.md) |
| `struct`, `impl`, `enum`, & `match` | [Bab 02](./02-ownership-borrowing-dan-struct/materi.md#3-struct-dan-method-impl) & [Bab 09](./09-pattern-matching-lanjutan-dan-parsing/materi.md) |
| Manipulasi String (`&str`, `String`, UTF-8, `split_once`) | [Bab 07](./07-string-slice-dan-manipulasi-teks/materi.md) |
| Semua Fungsi Iterator (`std::iter`, Adapters, Consumers) | [Bab 03](./03-koleksi-closure-dan-iterator/materi.md) & [Cheatsheet](./00-cheatsheet-sintaks-dan-fungsi-rust.md) |
| Semua Struktur Data (`Vec`, `VecDeque`, `HashMap`, `BTreeMap`, `HashSet`, `BinaryHeap`) | [Bab 13](./13-semua-method-koleksi-dan-struktur-data/materi.md) |
| Error Handling (`Option`, `Result`, `?`, `panic!`) | [Bab 04](./04-error-handling-generics-dan-trait/materi.md#1-error-handling-tanpa-try--catch) |
| Parsing (`.parse()` & `FromStr`) | [Bab 09](./09-pattern-matching-lanjutan-dan-parsing/materi.md#4-parsing-di-rust-parse--trait-fromstr) |
| Generics (`<T>`), Trait, & Modul (`mod`, `pub`, `use`) | [Bab 04](./04-error-handling-generics-dan-trait/materi.md#2-generics-t) |
| Standard Library Traits (`Default`, `TryFrom`, `Deref`, `Drop`) & Operator Overloading | [Bab 14](./14-trait-standar-dan-operator-overloading/materi.md) |
| File I/O (`std::fs`, `OpenOptions`, `BufReader`) & Unit Testing (`#[test]`) | [Bab 10](./10-file-io-cli-dan-testing/materi.md) |
| Cargo (`Cargo.toml`, workspace) & Macro (`macro_rules!`, `dbg!`) | [Bab 11](./11-cargo-crates-macro-dan-ekosistem/materi.md) |
| Lifetimes (`'a`), Smart Pointers, Thread, Channel & Async | [Bab 05](./05-lanjutan-lifetime-smart-pointer-async/materi.md) |
| Newtype, `Cow`, `LazyLock`, & `unsafe` Rust | [Bab 15](./15-fitur-lanjutan-type-system-dan-unsafe/materi.md) |
| `Display`, `Deref`, `dyn Trait`, Associated Types & Proyek Multi-File | [Bab 16](./16-trait-lanjutan-deref-dan-arsitektur-modul/materi.md) |
| `std::error::Error`, `thiserror`, `anyhow`, `std::time` & `Command` | [Bab 17](./17-error-handling-industri-waktu-dan-os/materi.md) |
| `thread::scope`, `Weak`, `Cell`, `RwLock`, `Atomic` & Async `tokio` | [Bab 18](./18-concurrency-lanjutan-dan-async-praktis/materi.md) |
| Type-State (`PhantomData`), Const Generics, `serde`, `clap` & FFI | [Bab 19](./19-type-state-const-generics-serde-dan-cli/materi.md) |
| Custom `Iterator`, Returning Closure & `std::mem::take`/`replace` | [Bab 20](./20-custom-iterator-closure-dan-std-mem/materi.md) |
| Lifetime Lanjutan (`for<'a>`), `Ord`/`Hash` & `Borrow<Q>` | [Bab 21](./21-lifetime-lanjutan-dan-trait-eq-ord-hash-borrow/materi.md) |
| Networking (`std::net`), `axum`, `sqlx` & `tracing` | [Bab 22](./22-networking-web-api-database-dan-logging/materi.md) |
| Mocking Trait, `proptest`, `Semaphore`, `Stream` & Graceful Shutdown | [Bab 23](./23-testing-lanjutan-dan-async-ekosistem/materi.md) |
| `build.rs`, Proc Macro, `#![no_std]`, WebAssembly & GUI/Game | [Bab 24](./24-proc-macro-build-script-no-std-dan-wasm/materi.md) |
| `Send`/`Sync`, `rayon`, Sealed Trait, GATs & Variance | [Bab 25](./25-send-sync-rayon-dan-type-system-ekstrem/materi.md) |
| `UnsafeCell`, `MaybeUninit`, `NonNull`, `ManuallyDrop` & Miri | [Bab 26](./26-unsafe-lanjutan-maybeuninit-unsafecell-dan-miri/materi.md) |
| Regex, Parser Combinator, `argon2`, JWT, WebSocket & gRPC | [Bab 27](./27-regex-parsing-kriptografi-dan-realtime/materi.md) |
| `PyO3`, `napi-rs`, Cross-Compile `musl`, Docker & `cargo audit` | [Bab 28](./28-binding-lintas-bahasa-docker-dan-security/materi.md) |
| DST (`?Sized`), `async fn` Trait, `macro_rules!` Lanjutan, `Any`, `Cursor`, `NonZero*` | [Bab 29](./29-dst-async-trait-macro-dan-std-tersembunyi/materi.md) |
| Manual `Future`/`Waker`, `Pin`/`Unpin`, `Condvar`, `Barrier` & `OnceLock` | [Bab 30](./30-async-internals-pin-dan-sinkronisasi-std/materi.md) |
| `cargo-fuzz`, `cargo-mutants`, `cargo-llvm-cov`, `cargo-expand`, `flamegraph` & Cargo Features | [Bab 31](./31-fuzzing-mutation-profiling-dan-cargo-internals/materi.md) |
| Prometheus/OpenTelemetry, Redis, `rkyv`/`postcard`, SIMD, `egui` & `bevy` ECS | [Bab 32](./32-observability-cache-zero-copy-dan-gui-ecs/materi.md) |
| `GlobalAlloc`, `bumpalo`, `memmap2`, `OwnedFd`/`BorrowedFd`, `set_hook` & `catch_unwind` | [Bab 33](./33-systems-allocator-mmap-dan-panic-internals/materi.md) |
| `tower::Service`, `JoinSet`, `io_uring`, `const fn`/`const {}`, Orphan Rule & PGO | [Bab 34](./34-tower-joinset-const-eval-dan-pgo/materi.md) |
| `loom`, `kani`, `embassy`/`heapless`, `polars` Arrow & `wgpu` GPU Compute | [Bab 35](./35-verifikasi-loom-kani-embedded-polars-dan-wgpu/materi.md) |
| Edition 2024 (`AsyncFn`, `+ use<'a>`, `#[expect]`), Cancellation Safety, `rustls` & QUIC `quinn` | [Bab 36](./36-edition-2024-cancellation-safety-dan-rustls-quic/materi.md) |
| `bindgen`/`cbindgen`/`cxx`, `asm!`, `lld`/`sccache`/`nextest`, `cargo-zigbuild` & CI/CD | [Bab 37](./37-cxx-bindgen-asm-build-speed-dan-cicd/materi.md) |
| Trait Upcasting, Let Chains, *Strict Provenance*, `libloading`, Monorepo & `candle` | [Bab 38](./38-fitur-rust-terbaru-provenance-plugin-dan-workspace/materi.md) |
| Proyek Capstone Backend Produksi (URL Shortener Workspace + Docker `musl`) | [Bab 39](./39-proyek-capstone-backend-produksi/materi.md) |
| Klinik Error Compiler (`E0382`/`E0507`/`E0502`/`E0716`), *Split Borrowing* & Tree/Graph Arena | [Bab 40](./40-klinik-error-compiler-split-borrowing-dan-struktur-rekursif/materi.md) |
| *Method Resolution* (`Auto-Deref`), `AsRef`/`Into`/`ToOwned`, Builder Pattern, `#[non_exhaustive]` & RAII Guard | [Bab 41](./41-method-resolution-konversi-tipe-dan-api-design/materi.md) |
| Membaca `docs.rs`, *Blanket Impl*, `RUST_BACKTRACE`, `dbg!` & Transisi Mindset OOP ➔ Rust | [Bab 42](./42-membaca-docs-rs-debugging-dan-rust-mindset/materi.md) |
| *Partial Move*, `mem::drop`, Matriks `Cell`/`RefCell`/`Mutex`, & *Closure Disjoint Capture* | [Bab 43](./43-partial-move-interior-mutability-dan-closure-capture/materi.md) |
| Combinator `Option`/`Result` (`.transpose()`, `.and_then()`) & Keamanan Numerik (`as` vs `try_from`, `f64`) | [Bab 44](./44-combinator-option-result-dan-keamanan-numerik/materi.md) |
| `T: 'static` vs `&'static T`, Temporary Scope `while let`, `.retain_mut()`, `.split_at_mut()` & *Match Ergonomics* | [Bab 45](./45-jebakan-halus-static-temporary-scope-dan-iterasi/materi.md) |
| *Two-Phase Borrows*, `impl Trait` vs `<T>` Turbofish, `ControlFlow`, `.partition_point()` & `sort_unstable` | [Bab 46](./46-two-phase-borrows-apit-controlflow-dan-algoritma-slice/materi.md) |

</details>

---

## Panduan Setup & Menjalankan Kode Latihan

### Opsi 1: Langsung di Browser (Tanpa Install Apa Pun)
Buka **[Rust Playground](https://play.rust-lang.org/)**, tempel contoh kode dari `materi.md` atau `soal.md`, lalu tekan **Run** (`Ctrl + Enter`).

### Opsi 2: Menjalankan di Komputer Lokal (Direkomendasikan)

1. **Install Rust** melalui **[rustup.rs](https://rustup.rs/)**. Setelah selesai, tutup dan buka ulang terminal/editor, lalu cek versi:
   ```bash
   rustc --version
   cargo --version
   ```
2. **Buat 1 proyek Cargo untuk latihan:**
   ```bash
   cargo new latihan
   cd latihan
   cargo run
   ```
   > [!IMPORTANT]
   > Secara default, `cargo run` menjalankan fungsi `fn main()` yang berada di dalam file `src/main.rs`.
3. **Cara paling praktis mengerjakan banyak soal (`src/bin/`):**
   Buat folder `src/bin/` di dalam proyek `latihan`, lalu simpan tiap soal sebagai file sendiri yang punya `fn main()`:
   ```text
   latihan/
   ├── Cargo.toml
   └── src/
       ├── main.rs
       └── bin/
           ├── soal_1.rs   # Berisi fn main() sendiri
           └── soal_2.rs   # Berisi fn main() sendiri
   ```
   Jalankan file yang diinginkan kapan saja:
   ```bash
   cargo run --bin soal_1
   cargo run --bin soal_2
   ```
   > [!NOTE]
   > Jika kamu sudah punya file di `src/bin/`, perintah `cargo run` polos tanpa `--bin` bisa menampilkan error *"could not determine which binary to run"*. Solusinya: jalankan `cargo run --bin <nama_binary>` (misal `cargo run --bin jawaban`), **atau** tambahkan `default-run = "jawaban"` di bawah `[package]` pada `Cargo.toml` agar `cargo run` otomatis menjalankan `src/main.rs`.

<details>
<summary>🛠️ Troubleshooting Umum & Daftar Perintah Cargo</summary>

#### Perintah Cargo Penting
| Perintah | Kegunaan |
| :--- | :--- |
| `cargo run` | Compile dan langsung menjalankan program |
| `cargo check` | Mengecek error sintaks & tipe super cepat tanpa menghasilkan binary |
| `cargo build` / `cargo build --release` | Compile mode debug / mode produksi teroptimasi |
| `cargo test` | Menjalankan seluruh unit test (`#[test]`) |
| `cargo fmt` | Merapikan format penulisan kode otomatis |
| `cargo clippy` | Linter pintar yang memberi saran kode lebih idiomatik & bersih |

#### Menjalankan 1 File Lepas dengan `rustc`
`rustc coba.rs` **hanya meng-compile** file menjadi executable (`coba.exe` di Windows atau `./coba` di Linux/macOS). Jalankan file hasilnya dengan `.\coba.exe` (PowerShell) atau `./coba` (Linux/macOS).

#### Masalah Umum Pemula
1. **`rustc` / `cargo` tidak dikenali setelah install:** Tutup penuh aplikasi editor/IDE lalu buka ulang. Di Windows PowerShell, kamu juga bisa me-refresh `PATH` sesi aktif dengan:
   ```powershell
   $env:Path = [System.Environment]::GetEnvironmentVariable("Path","Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path","User")
   ```
2. **`rust-analyzer failed to fetch workspace`:** `rust-analyzer` memerlukan `Cargo.toml`. Jika proyek latihan berada di subfolder (misal `latihan/Cargo.toml`), buat `.vscode/settings.json`:
   ```json
   {
     "rust-analyzer.linkedProjects": ["./latihan/Cargo.toml"]
   }
   ```
3. **Menjaga repo bersih sebelum push ke GitHub:** Buat `.gitignore` berisi:
   ```gitignore
   target/
   *.exe
   *.pdb
   ```

</details>

---

## 5 Prinsip Emas Saat Mulai Belajar Rust

> [!NOTE]
> 1. **Immutable secara default:** `let x = 10;` tidak dapat diubah; gunakan `let mut x = 10;` hanya saat benar-benar perlu diubah.
> 2. **Tidak ada `null`:** Nilai opsional direpresentasikan dengan `Option<T>` (`Some(val)` atau `None`) sehingga kasus kosong ditangani aman saat kompilasi.
> 3. **Ekspresi vs Pernyataan:** Baris terakhir di dalam blok `{ ... }` **tanpa `;`** otomatis menjadi nilai kembalian (`return`).
> 4. **Compiler adalah pembimbingmu:** Pesan error `rustc` dirancang sangat jelas lengkap dengan baris kesalahan dan saran perbaikannya.
> 5. **Iterator bersifat *lazy*:** Rangkaian `.iter().filter(...).map(...)` baru dieksekusi saat bertemu consumer (`.collect()`, `.find()`, `.sum()`, `.fold()`, atau `for`).

---

<div align="center">

Selamat belajar! Jika repositori ini membantu perjalanan belajarmu, silakan berikan **Star ⭐** atau **Fork** untuk mendukung materi pemrograman Rust berbahasa Indonesia.

</div>
