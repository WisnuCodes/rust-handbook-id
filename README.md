<div align="center">

<a href="./01-dasar-dan-sintaks/materi.md">
  <img src="./.github/banner.svg" alt="rust-handbook-id — Kurikulum Pemrograman Rust Berbahasa Indonesia" width="100%" />
</a>

<br><br>

[Cheatsheet Bab 00](./00-cheatsheet-sintaks-dan-fungsi-rust.md) &nbsp;&middot;&nbsp;
[Mulai Belajar (Bab 01)](./01-dasar-dan-sintaks/materi.md) &nbsp;&middot;&nbsp;
[Jalur Belajar](#jalur-belajar) &nbsp;&middot;&nbsp;
[Kurikulum](#kurikulum-lengkap) &nbsp;&middot;&nbsp;
[Indeks A–Z](#indeks-topik) &nbsp;&middot;&nbsp;
[Setup Lokal](#setup-dan-menjalankan-kode)

</div>

---

## Ringkasan Arsitektur Materi

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="#fase-1--fondasi-bahasa-dan-latihan-awal-bab-0012"><strong>01 &middot; Fondasi Bahasa &amp; Latihan Awal</strong></a> &nbsp;<code>Bab 00–12</code>
      <p>Sintaks dasar, ownership, borrowing, struct/enum, seluruh fungsi <code>Iterator</code>, penanganan error, generics, file I/O, Cargo, 3 proyek mini, serta 24 soal campuran.</p>
    </td>
    <td width="50%" valign="top">
      <a href="#fase-2--standard-library-concurrency-dan-backend-bab-1323"><strong>02 &middot; Industri, Concurrency &amp; Backend</strong></a> &nbsp;<code>Bab 13–23</code>
      <p>Struktur data lengkap, trait standar, arsitektur multi-file, <code>thiserror</code>/<code>anyhow</code>, <code>tokio</code>, Type-State, lifetime lanjutan, REST API <code>axum</code>, SQL, dan mocking test.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="#fase-3--systems-unsafe-edition-2024-dan-capstone-bab-2439"><strong>03 &middot; Systems, Edition 2024 &amp; Capstone</strong></a> &nbsp;<code>Bab 24–39</code>
      <p><code>build.rs</code>, proc-macro, <code>#![no_std]</code>, WASM, <code>Send</code>/<code>Sync</code>, <code>rayon</code>, <code>unsafe</code>/Miri, kriptografi, FFI (Python/Node/C++), PGO, Edition 2024, dan proyek produksi.</p>
    </td>
    <td width="50%" valign="top">
      <a href="#fase-4--klinik-error-compiler-desain-api-dan-penguasaan-inti-bab-4046"><strong>04 &middot; Klinik Error &amp; Penguasaan Inti</strong></a> &nbsp;<code>Bab 40–46</code>
      <p>Bedah error <code>rustc</code> (<code>E0382</code>/<code>E0507</code>/<code>E0502</code>/<code>E0716</code>), split borrowing, Tree/Graph arena, <i>auto-deref</i>, membaca <code>docs.rs</code>, keamanan angka, dan <i>two-phase borrows</i>.</p>
    </td>
  </tr>
</table>

<br>

<table>
  <tr>
    <td width="52%" valign="top">
      <strong>Cara Menggunakan Repositori</strong>
      <ol>
        <li>Baca <code>materi.md</code> per bab dan jalankan contoh kodenya di lokal atau <a href="https://play.rust-lang.org/">Rust Playground</a>.</li>
        <li>Kerjakan <code>soal.md</code> mandiri sebelum membuka bagian <strong>Petunjuk</strong> dan <strong>Kunci Jawaban</strong>.</li>
        <li>Gunakan <a href="./00-cheatsheet-sintaks-dan-fungsi-rust.md">Bab 00</a> dan <a href="./40-klinik-error-compiler-split-borrowing-dan-struktur-rekursif/materi.md">Bab 40</a> saat menafsirkan error compiler.</li>
      </ol>
    </td>
    <td width="48%" valign="top">
      <strong>Anatomi Tiap Bab</strong>
      <pre lang="text">XX-nama-topik/
├── materi.md   # Jembatan bab, teori, tabel &amp; contoh
└── soal.md     # 5+ latihan, petunjuk &amp; pembahasan
jawaban/
├── Cargo.toml  # default-run = "jawaban"
└── src/bin/    # Ruang praktik per soal</pre>
    </td>
  </tr>
</table>

---

## Jalur Belajar

Materi tidak wajib dibaca secara linear dari Bab 01 ke Bab 46 sebelum membuat proyek. Pilih jalur sesuai target belajarmu:

| Jalur | Urutan Bab yang Disarankan | Fokus Utama |
| :--- | :--- | :--- |
| **Inti Bahasa** *(Rekomendasi)* | [Bab 00](./00-cheatsheet-sintaks-dan-fungsi-rust.md) &rarr; **01–05** &rarr; [Bab 06](./06-proyek-mini-dan-tantangan/tantangan-akhir.md) &rarr; **07–12** &rarr; **[Bab 40–46](./40-klinik-error-compiler-split-borrowing-dan-struktur-rekursif/materi.md)** | Menguasai borrow checker, membaca `docs.rs`, mengatasi error compiler, dan menulis kode idiomatis |
| **Backend, CLI & Aplikasi** | Selesaikan Jalur Inti &rarr; **13–17**, **19**, **22–23**, **27**, **32**, **36**, [Capstone Bab 39](./39-proyek-capstone-backend-produksi/materi.md) | REST API (`axum`), SQL (`sqlx`), Redis, CLI (`clap`), gRPC, observability, dan Docker `musl` |
| **Systems & Internals** | Selesaikan Jalur Inti &rarr; **18**, **20–21**, **24–26**, **28–31**, **33–35**, **37–38** | `unsafe`/Miri, *strict provenance*, internal `Future`/`Pin`, FFI C/C++, `#![no_std]`, dan `loom` |

### Peta Alur Pembelajaran

```mermaid
%%{init: {'theme': 'base', 'themeVariables': { 'primaryColor': '#161B22', 'primaryTextColor': '#F0F6FC', 'primaryBorderColor': '#CE422B', 'lineColor': '#57606A', 'secondaryColor': '#F6F8FA', 'tertiaryColor': '#FFFFFF' }}}%%
flowchart LR
    A["Fondasi\nBab 01 & 08"] --> B["Memori & Teks\nBab 02 & 07"]
    B --> C["Data & Iterator\nBab 03 & 13"]
    C --> D["Trait & Abstraksi\nBab 04, 09 & 14"]
    D --> E["Proyek & Cargo\nBab 10 & 11"]
    E --> F["Lanjutan Inti\nBab 05 & 15"]
    F --> G["Skala Produksi\nBab 16 - 38"]
    G --> H["Capstone & Klinik Inti\nBab 06, 12, 39 & 40 - 46"]
```

---

## Kurikulum Lengkap

### Fase 1 · Fondasi Bahasa dan Latihan Awal (Bab 00–12)

<details open>
<summary><strong>Bab 00–12</strong> &mdash; Sintaks dasar, ownership, iterator, file I/O, Cargo, 3 proyek mini, dan 24 soal bank latihan</summary>

<br>

| Bab | Topik & Cakupan Materi | Tingkat | Tautan |
| :---: | :--- | :---: | :--- |
| **00** | **Cheatsheet Utama:** Sintaks inti, peta lengkap method `Iterator`, combinator error, matriks smart pointer, & klinik error kilat | Referensi | [Cheatsheet](./00-cheatsheet-sintaks-dan-fungsi-rust.md) |
| **01** | **Dasar & Sintaks:** `fn main`, `let`/`mut`/`const`, shadowing, tipe skalar/compound, ekspresi vs pernyataan, kontrol alur, `&str` vs `String` | Dasar | [Materi](./01-dasar-dan-sintaks/materi.md) &middot; [Soal](./01-dasar-dan-sintaks/soal.md) |
| **02** | **Ownership, Borrowing, Struct & Enum:** Stack vs Heap, Move vs Copy, `&T` vs `&mut T`, Slice, `struct`, `impl`, `enum`, `match`, `if let` | Dasar–Menengah | [Materi](./02-ownership-borrowing-dan-struct/materi.md) &middot; [Soal](./02-ownership-borrowing-dan-struct/soal.md) |
| **03** | **Koleksi, Closure & Fungsi Iterator:** `Vec`, `HashMap`, `HashSet`, `Fn`/`FnMut`/`FnOnce`, seluruh *Generator, Adapter, & Consumer* `std::iter` | Menengah | [Materi](./03-koleksi-closure-dan-iterator/materi.md) &middot; [Soal](./03-koleksi-closure-dan-iterator/soal.md) |
| **04** | **Error Handling, Generics, Trait & Modul:** `Option`, `Result`, `?`, `panic!`, `<T>`, `Trait`, `#[derive]`, visibilitas `mod`/`pub`/`use` | Menengah–Lanjut | [Materi](./04-error-handling-generics-dan-trait/materi.md) &middot; [Soal](./04-error-handling-generics-dan-trait/soal.md) |
| **05** | **Lifetimes, Smart Pointers, Concurrency & Async:** `'a`, `Box`, `Rc`, `Arc`, `RefCell`, `thread`, `mpsc::channel`, `Mutex`, `async`/`await` | Lanjut | [Materi](./05-lanjutan-lifetime-smart-pointer-async/materi.md) &middot; [Soal](./05-lanjutan-lifetime-smart-pointer-async/soal.md) |
| **06** | **Proyek Mini & Tantangan Tahap Awal:** Query Engine Pegawai, Parser Log Server, dan In-Memory Cache Generik | Proyek | [Tantangan](./06-proyek-mini-dan-tantangan/tantangan-akhir.md) |
| **07** | **Manipulasi String & Parsing Teks:** UTF-8, `char`, `format!`, `trim`, `replace`, `split_once`, `lines`, dan `with_capacity` | Menengah | [Materi](./07-string-slice-dan-manipulasi-teks/materi.md) &middot; [Soal](./07-string-slice-dan-manipulasi-teks/soal.md) |
| **08** | **Kompilasi, Literal, Operator & Format Specifier:** `rustc`, doc comments `///`, hex/biner/oktal, raw string, `const`/`static`, Bitwise, Format Specifier | Dasar–Menengah | [Materi](./08-kompilasi-komentar-literal-operator-dan-format/materi.md) &middot; [Soal](./08-kompilasi-komentar-literal-operator-dan-format/soal.md) |
| **09** | **Pattern Matching Lanjutan & Parsing:** `\|`, `..=`, guard `if`, `@` binding, slice pattern, `while let`, `let ... else`, labeled `loop`, `FromStr` | Menengah–Lanjut | [Materi](./09-pattern-matching-lanjutan-dan-parsing/materi.md) &middot; [Soal](./09-pattern-matching-lanjutan-dan-parsing/soal.md) |
| **10** | **File I/O, CLI & Unit Testing:** `std::fs`, `OpenOptions`, `BufReader`/`BufWriter`, `PathBuf`, `env::args`, `stdin`, `#[test]` | Menengah–Lanjut | [Materi](./10-file-io-cli-dan-testing/materi.md) &middot; [Soal](./10-file-io-cli-dan-testing/soal.md) |
| **11** | **Cargo, Macro & Ekosistem Crates:** `Cargo.toml`, perintah Cargo, workspace, `macro_rules!`, `dbg!`, `serde`, `itertools`, `tokio`, `axum` | Menengah–Lanjut | [Materi](./11-cargo-crates-macro-dan-ekosistem/materi.md) &middot; [Soal](./11-cargo-crates-macro-dan-ekosistem/soal.md) |
| **12** | **Bank Soal Komprehensif:** Soal campuran lintas bab beserta pembahasan lengkap | Evaluasi | [Mudah](./12-bank-soal-komprehensif/level-1-mudah.md) &middot; [Menengah](./12-bank-soal-komprehensif/level-2-menengah.md) &middot; [Susah](./12-bank-soal-komprehensif/level-3-susah.md) |

</details>

---

### Fase 2 · Standard Library, Concurrency, dan Backend (Bab 13–23)

<details>
<summary><strong>Bab 13–23</strong> &mdash; Struktur data lengkap, trait standar, <code>thiserror</code>/<code>anyhow</code>, <code>tokio</code>, Type-State, <code>axum</code>, SQL, dan mocking test</summary>

<br>

| Bab | Topik & Cakupan Materi | Tingkat | Tautan |
| :---: | :--- | :---: | :--- |
| **13** | **Method Koleksi & Struktur Data:** `Vec`, `VecDeque`, `HashMap`, `BTreeMap`, `HashSet`, `BTreeSet`, `BinaryHeap` | Menengah–Lanjut | [Materi](./13-semua-method-koleksi-dan-struktur-data/materi.md) &middot; [Soal](./13-semua-method-koleksi-dan-struktur-data/soal.md) |
| **14** | **Standard Library Traits & Operator Overloading:** `Default`, `TryFrom`/`TryInto`, `AsRef`, `Deref`, `Drop`, `std::ops` (`+`, `-`, `+=`, `[]`) | Menengah–Lanjut | [Materi](./14-trait-standar-dan-operator-overloading/materi.md) &middot; [Soal](./14-trait-standar-dan-operator-overloading/soal.md) |
| **15** | **Type System Lanjutan, `Cow`, `LazyLock` & `unsafe`:** Newtype, `Cow`, `LazyLock`, `!`, `PhantomData`, raw pointer & `unsafe` | Lanjut | [Materi](./15-fitur-lanjutan-type-system-dan-unsafe/materi.md) &middot; [Soal](./15-fitur-lanjutan-type-system-dan-unsafe/soal.md) |
| **16** | **Trait Lanjutan, `Deref` & Arsitektur Multi-File:** `Display`, `Deref`, `dyn Trait`, Associated Types, Supertrait, `lib.rs`, Integration & Doc Test | Menengah–Lanjut | [Materi](./16-trait-lanjutan-deref-dan-arsitektur-modul/materi.md) &middot; [Soal](./16-trait-lanjutan-deref-dan-arsitektur-modul/soal.md) |
| **17** | **Error Handling Industri, Waktu & OS Command:** `std::error::Error`, `thiserror`, `anyhow`, `Instant`/`Duration`, `env::var`, `process::Command` | Menengah–Lanjut | [Materi](./17-error-handling-industri-waktu-dan-os/materi.md) &middot; [Soal](./17-error-handling-industri-waktu-dan-os/soal.md) |
| **18** | **Concurrency Lanjutan & Async Praktis:** `thread::scope`, `Weak`, `Cell`, `RwLock`, `AtomicUsize`, `tokio` (`join!`, `select!`), & `Pin` | Lanjut | [Materi](./18-concurrency-lanjutan-dan-async-praktis/materi.md) &middot; [Soal](./18-concurrency-lanjutan-dan-async-praktis/soal.md) |
| **19** | **Type-State (`PhantomData`), Const Generics & Crates:** Type-State, `<const N: usize>`, `serde`, `clap`, Proc Macro, FFI & `clippy` | Lanjut | [Materi](./19-type-state-const-generics-serde-dan-cli/materi.md) &middot; [Soal](./19-type-state-const-generics-serde-dan-cli/soal.md) |
| **20** | **Custom `Iterator`, Closure Return & `std::mem`:** `Iterator`, `IntoIterator`, `FromIterator`, `impl Fn`/`fn()`, `mem::take`/`replace`/`swap`, `#[repr(C)]` | Menengah | [Materi](./20-custom-iterator-closure-dan-std-mem/materi.md) &middot; [Soal](./20-custom-iterator-closure-dan-std-mem/soal.md) |
| **21** | **Lifetime Lanjutan & Manual `Eq`/`Ord`/`Hash`/`Borrow`:** Elision rules, `<'a, 'b>`, HRTB `for<'a>`, `total_cmp`, `Borrow<Q>` | Lanjut | [Materi](./21-lifetime-lanjutan-dan-trait-eq-ord-hash-borrow/materi.md) &middot; [Soal](./21-lifetime-lanjutan-dan-trait-eq-ord-hash-borrow/soal.md) |
| **22** | **Networking, Web API, Database SQL & Logging:** `std::net` (`TcpListener`), `axum`, `reqwest`, `sqlx`/`rusqlite`, `tracing` | Menengah–Lanjut | [Materi](./22-networking-web-api-database-dan-logging/materi.md) &middot; [Soal](./22-networking-web-api-database-dan-logging/soal.md) |
| **23** | **Testing Lanjutan & Async Ekosistem:** Trait DI Mocking, `proptest`, `criterion`, `Semaphore`, `oneshot`, `broadcast`, `Stream`, Graceful Shutdown | Lanjut | [Materi](./23-testing-lanjutan-dan-async-ekosistem/materi.md) &middot; [Soal](./23-testing-lanjutan-dan-async-ekosistem/soal.md) |

</details>

---

### Fase 3 · Systems, `unsafe`, Edition 2024, dan Capstone (Bab 24–39)

<details>
<summary><strong>Bab 24–39</strong> &mdash; <code>build.rs</code>, proc-macro, <code>no_std</code>, <code>Send</code>/<code>Sync</code>, Miri, FFI, <code>loom</code>/<code>kani</code>, Edition 2024, dan proyek Capstone</summary>

<br>

| Bab | Topik & Cakupan Materi | Tingkat | Tautan |
| :---: | :--- | :---: | :--- |
| **24** | **`build.rs`, Proc Macro, `#![no_std]`, WASM & GUI/Game:** Build script, `syn`/`quote`, `core`, `wasm-bindgen`, `tauri`, `egui`, `bevy` | Lanjut | [Materi](./24-proc-macro-build-script-no-std-dan-wasm/materi.md) &middot; [Soal](./24-proc-macro-build-script-no-std-dan-wasm/soal.md) |
| **25** | **`Send`/`Sync`, `rayon`, Sealed Trait, GATs & Variance:** Auto-trait keamanan thread, `.par_iter()`, Sealed trait, Lending iterator | Lanjut | [Materi](./25-send-sync-rayon-dan-type-system-ekstrem/materi.md) &middot; [Soal](./25-send-sync-rayon-dan-type-system-ekstrem/soal.md) |
| **26** | **`unsafe` Lanjutan & Miri:** `UnsafeCell`, `MaybeUninit`, `NonNull`, `ManuallyDrop` & deteksi UB dengan `cargo miri test` | Lanjut | [Materi](./26-unsafe-lanjutan-maybeuninit-unsafecell-dan-miri/materi.md) &middot; [Soal](./26-unsafe-lanjutan-maybeuninit-unsafecell-dan-miri/soal.md) |
| **27** | **Regex, Parsing, Kriptografi & Real-Time:** Parser combinator, `regex`/`csv`/`toml`, `argon2`, JWT, `zeroize`, WebSocket & gRPC `tonic` | Menengah–Lanjut | [Materi](./27-regex-parsing-kriptografi-dan-realtime/materi.md) &middot; [Soal](./27-regex-parsing-kriptografi-dan-realtime/soal.md) |
| **28** | **Binding Lintas Bahasa, Docker & Security Audit:** `PyO3`, `napi-rs`, ABI `extern "C"`, `musl` Docker ~15MB, `cargo audit` & `cargo deny` | Lanjut | [Materi](./28-binding-lintas-bahasa-docker-dan-security/materi.md) &middot; [Soal](./28-binding-lintas-bahasa-docker-dan-security/soal.md) |
| **29** | **DST (`?Sized`), Async Trait, `macro_rules!` & Fitur `std`:** `Box<str>`, AFIT, `PhantomData` dropck, TT muncher, `Any`, `Cursor`/`Seek`, `NonZero*` | Lanjut | [Materi](./29-dst-async-trait-macro-dan-std-tersembunyi/materi.md) &middot; [Soal](./29-dst-async-trait-macro-dan-std-tersembunyi/soal.md) |
| **30** | **Async Internals (`Future`, `Pin`) & Sinkronisasi `std`:** Manual `Future`/`Waker`/executor, `Pin`/`Unpin`, `Condvar`, `Barrier`, `OnceLock` | Lanjut | [Materi](./30-async-internals-pin-dan-sinkronisasi-std/materi.md) &middot; [Soal](./30-async-internals-pin-dan-sinkronisasi-std/soal.md) |
| **31** | **Fuzzing, Mutation Testing, Profiling & Cargo Internals:** `cargo-fuzz`, `cargo-mutants`, `cargo-llvm-cov`, `cargo-expand`, `flamegraph`, `dep:` features | Menengah–Lanjut | [Materi](./31-fuzzing-mutation-profiling-dan-cargo-internals/materi.md) &middot; [Soal](./31-fuzzing-mutation-profiling-dan-cargo-internals/soal.md) |
| **32** | **Observability, Cache/Broker, Zero-Copy, SIMD & GUI/ECS:** Prometheus, OpenTelemetry, Redis, `rkyv`, `postcard`, SIMD, `egui` & `bevy` | Lanjut | [Materi](./32-observability-cache-zero-copy-dan-gui-ecs/materi.md) &middot; [Soal](./32-observability-cache-zero-copy-dan-gui-ecs/soal.md) |
| **33** | **Systems — Allocator, `mmap`, I/O Safety & Panic Internals:** `GlobalAlloc`, `bumpalo`, `memmap2`, `OwnedFd`/`BorrowedFd`, `set_hook` & `catch_unwind` | Lanjut | [Materi](./33-systems-allocator-mmap-dan-panic-internals/materi.md) &middot; [Soal](./33-systems-allocator-mmap-dan-panic-internals/soal.md) |
| **34** | **`tower::Service`, `JoinSet`, `const` Eval, Orphan Rule & PGO:** Middleware Layer, `JoinSet`, `io_uring`, `const fn`/`const {}`, Newtype & `cargo-pgo` | Lanjut | [Materi](./34-tower-joinset-const-eval-dan-pgo/materi.md) &middot; [Soal](./34-tower-joinset-const-eval-dan-pgo/soal.md) |
| **35** | **Verifikasi Formal, Embedded, Data & GPU:** `loom`, `kani`, `embassy`/`heapless`/`defmt`, `polars`/Arrow & `wgpu` Compute Shader | Lanjut | [Materi](./35-verifikasi-loom-kani-embedded-polars-dan-wgpu/materi.md) &middot; [Soal](./35-verifikasi-loom-kani-embedded-polars-dan-wgpu/soal.md) |
| **36** | **Edition 2024, Cancellation Safety & `rustls`/QUIC:** `AsyncFn`, `+ use<'a>`, `#[expect]`, `CancellationToken`, `rustls` & `quinn` | Lanjut | [Materi](./36-edition-2024-cancellation-safety-dan-rustls-quic/materi.md) &middot; [Soal](./36-edition-2024-cancellation-safety-dan-rustls-quic/soal.md) |
| **37** | **`bindgen`/`cxx`, `asm!`, Build Speed & CI/CD:** Interop C/C++, `asm!`, `lld`/`sccache`/`nextest`, `cargo-zigbuild` & `cargo-dist` | Menengah–Lanjut | [Materi](./37-cxx-bindgen-asm-build-speed-dan-cicd/materi.md) &middot; [Soal](./37-cxx-bindgen-asm-build-speed-dan-cicd/soal.md) |
| **38** | **Fitur Rust 1.86–1.88+, Provenance, Plugin & AI/ML:** Trait Upcasting, Let Chains, *Strict Provenance*, `libloading`, Monorepo & `candle` | Lanjut | [Materi](./38-fitur-rust-terbaru-provenance-plugin-dan-workspace/materi.md) &middot; [Soal](./38-fitur-rust-terbaru-provenance-plugin-dan-workspace/soal.md) |
| **39** | **Proyek Capstone Backend Produksi:** Clean Workspace `domain` + `server` (`axum`, `sqlx`, `redis`, Prometheus, `musl` Docker) | Capstone | [Materi](./39-proyek-capstone-backend-produksi/materi.md) &middot; [Tantangan](./39-proyek-capstone-backend-produksi/soal.md) |

</details>

---

### Fase 4 · Klinik Error Compiler, Desain API, dan Penguasaan Inti (Bab 40–46)

<details open>
<summary><strong>Bab 40–46</strong> &mdash; Membedah pesan error <code>rustc</code>, split borrowing, tree/graph arena, membaca <code>docs.rs</code>, dan jebakan halus ownership</summary>

<br>

| Bab | Topik & Cakupan Materi | Tingkat | Tautan |
| :---: | :--- | :---: | :--- |
| **40** | **Klinik Error Compiler, *Split Borrowing* & Tree/Graph:** `E0382`, `E0507`, `E0502`, `E0716`, `Box<Node>` & *Index-Based Arena* | Menengah | [Materi](./40-klinik-error-compiler-split-borrowing-dan-struktur-rekursif/materi.md) &middot; [Soal](./40-klinik-error-compiler-split-borrowing-dan-struktur-rekursif/soal.md) |
| **41** | ***Method Resolution*, Konversi Tipe & Desain API:** *Auto-Deref*, `AsRef`/`Into`/`ToOwned`, *Builder Pattern*, `#[non_exhaustive]` & RAII Guard | Menengah | [Materi](./41-method-resolution-konversi-tipe-dan-api-design/materi.md) &middot; [Soal](./41-method-resolution-konversi-tipe-dan-api-design/soal.md) |
| **42** | **Membaca `docs.rs`, Debugging & *Rust Mindset*:** Signature panjang, *Blanket Impl*, `RUST_BACKTRACE`, `dbg!`, & Transisi OOP ke Rust | Dasar–Menengah | [Materi](./42-membaca-docs-rs-debugging-dan-rust-mindset/materi.md) &middot; [Soal](./42-membaca-docs-rs-debugging-dan-rust-mindset/soal.md) |
| **43** | ***Partial Move*, *Interior Mutability* & *Closure Capture*:** `ref` destructuring, `mem::drop`, `Cell`/`RefCell` (`try_borrow_mut`) & *Disjoint Capture* | Menengah | [Materi](./43-partial-move-interior-mutability-dan-closure-capture/materi.md) &middot; [Soal](./43-partial-move-interior-mutability-dan-closure-capture/soal.md) |
| **44** | **Combinator `Option`/`Result` & Keamanan Numerik:** `.transpose()`, `.and_then()`, `.or_else()`, jebakan `as` vs `try_from`, & `f64` vs integer sen | Dasar–Menengah | [Materi](./44-combinator-option-result-dan-keamanan-numerik/materi.md) &middot; [Soal](./44-combinator-option-result-dan-keamanan-numerik/soal.md) |
| **45** | **Jebakan Halus Ownership & Iterasi:** Miskonsepsi `T: 'static`, Temporary Scope `match`/`while let`, `.retain_mut()`, `.split_at_mut()`, & *Match Ergonomics* | Menengah | [Materi](./45-jebakan-halus-static-temporary-scope-dan-iterasi/materi.md) &middot; [Soal](./45-jebakan-halus-static-temporary-scope-dan-iterasi/soal.md) |
| **46** | ***Two-Phase Borrows*, APIT, `ControlFlow` & Slice Cepat:** `v.push(v.len())`, `impl Trait` vs `<T>`, `ControlFlow`, `.partition_point()` & `sort_unstable` | Menengah | [Materi](./46-two-phase-borrows-apit-controlflow-dan-algoritma-slice/materi.md) &middot; [Soal](./46-two-phase-borrows-apit-controlflow-dan-algoritma-slice/soal.md) |

</details>

---

## Indeks Topik

<details>
<summary>Buka daftar lengkap topik A–Z beserta tautan langsung ke bagian materi</summary>

<br>

| Topik | Lokasi Materi |
| :--- | :--- |
| Hello World & `println!` | [Bab 01](./01-dasar-dan-sintaks/materi.md#1-program-pertama--macro-println) |
| Proses Kompilasi (`rustc` & `cargo`) | [Bab 08](./08-kompilasi-komentar-literal-operator-dan-format/materi.md#1-proses-kompilasi-di-rust-rustc--cargo) |
| Komentar Kode (`//`, `/* */`, `///`, `//!`) | [Bab 08](./08-kompilasi-komentar-literal-operator-dan-format/materi.md#2-komentar-kode) |
| Literal Angka (`0xff`, `0b`, `0o`, `b'A'`) & String (`r#"..."#`) | [Bab 08](./08-kompilasi-komentar-literal-operator-dan-format/materi.md#3-literal-angka-karakter--string) |
| Variabel (`let`, `let mut`, shadowing) & Semua Tipe Data | [Bab 01 — Variabel](./01-dasar-dan-sintaks/materi.md#2-variabel-let-mut-const-dan-shadowing) &middot; [Semua Tipe Data](./01-dasar-dan-sintaks/materi.md#3-semua-tipe-data-di-rust-penjelasan-lengkap--detail) |
| Konstanta (`const` & `static`) | [Bab 08](./08-kompilasi-komentar-literal-operator-dan-format/materi.md#4-konstanta-const-vs-static) |
| Operator Aritmatika, Relasional, Logika & Bitwise | [Bab 08](./08-kompilasi-komentar-literal-operator-dan-format/materi.md#5-semua-operator-di-rust) |
| Format Specifier (`{}`, `{:?}`, `{:b}`, `{:x}`, `{:.2}`, `{:>10}`) | [Bab 08](./08-kompilasi-komentar-literal-operator-dan-format/materi.md#6-format-specifier-lengkap-println--format) |
| Kontrol Alur (`if`, `loop`, `while`, `for`) & Labeled Loop | [Bab 01](./01-dasar-dan-sintaks/materi.md#5-kontrol-alur-ifelse-loop-while-for) &middot; [Bab 09](./09-pattern-matching-lanjutan-dan-parsing/materi.md#3-labeled-loop-outer-loop) |
| Array, Tuple, Slice, & Fungsi (`fn`) | [Bab 01 — Tipe Compound](./01-dasar-dan-sintaks/materi.md#b-tipe-compound-gabungan-beberapa-nilai) &middot; [Fungsi](./01-dasar-dan-sintaks/materi.md#4-fungsi-fn--konsep-expression-vs-statement) |
| Ownership, Borrowing (`&` / `&mut`), & Slice | [Bab 02](./02-ownership-borrowing-dan-struct/materi.md) |
| `struct`, `impl`, `enum`, & `match` | [Bab 02](./02-ownership-borrowing-dan-struct/materi.md#3-struct-dan-method-impl) &middot; [Bab 09](./09-pattern-matching-lanjutan-dan-parsing/materi.md) |
| Manipulasi String (`&str`, `String`, UTF-8, `split_once`) | [Bab 07](./07-string-slice-dan-manipulasi-teks/materi.md) |
| Semua Fungsi Iterator (`std::iter`, Adapters, Consumers) | [Bab 03](./03-koleksi-closure-dan-iterator/materi.md) &middot; [Cheatsheet](./00-cheatsheet-sintaks-dan-fungsi-rust.md) |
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
| Membaca `docs.rs`, *Blanket Impl*, `RUST_BACKTRACE`, `dbg!` & Transisi Mindset OOP ke Rust | [Bab 42](./42-membaca-docs-rs-debugging-dan-rust-mindset/materi.md) |
| *Partial Move*, `mem::drop`, Matriks `Cell`/`RefCell`/`Mutex`, & *Closure Disjoint Capture* | [Bab 43](./43-partial-move-interior-mutability-dan-closure-capture/materi.md) |
| Combinator `Option`/`Result` (`.transpose()`, `.and_then()`) & Keamanan Numerik (`as` vs `try_from`, `f64`) | [Bab 44](./44-combinator-option-result-dan-keamanan-numerik/materi.md) |
| `T: 'static` vs `&'static T`, Temporary Scope `while let`, `.retain_mut()`, `.split_at_mut()` & *Match Ergonomics* | [Bab 45](./45-jebakan-halus-static-temporary-scope-dan-iterasi/materi.md) |
| *Two-Phase Borrows*, `impl Trait` vs `<T>` Turbofish, `ControlFlow`, `.partition_point()` & `sort_unstable` | [Bab 46](./46-two-phase-borrows-apit-controlflow-dan-algoritma-slice/materi.md) |

</details>

---

## Setup dan Menjalankan Kode

<table>
  <tr>
    <td width="50%" valign="top">
      <strong>Opsi 1 &middot; Browser (Tanpa Instalasi)</strong><br><br>
      Gunakan <a href="https://play.rust-lang.org/">Rust Playground</a>, tempel contoh kode dari <code>materi.md</code> atau <code>soal.md</code>, lalu jalankan dengan <code>Ctrl + Enter</code>.
    </td>
    <td width="50%" valign="top">
      <strong>Opsi 2 &middot; Toolchain Lokal (Direkomendasikan)</strong><br><br>
      Pasang Rust lewat <a href="https://rustup.rs/">rustup.rs</a>, lalu verifikasi instalasi:
      <pre lang="bash">rustc --version
cargo --version</pre>
    </td>
  </tr>
</table>

### Menjalankan Proyek Latihan dengan Cargo

```bash
cargo new latihan
cd latihan
cargo run
```

Untuk mengerjakan banyak soal dalam satu proyek tanpa membuat banyak folder terpisah, simpan tiap file soal di `src/bin/`:

```text
latihan/
├── Cargo.toml
└── src/
    ├── main.rs
    └── bin/
        ├── soal_1.rs   # Berisi fn main() sendiri
        └── soal_2.rs   # Berisi fn main() sendiri
```

```bash
cargo run --bin soal_1
cargo run --bin soal_2
```

Jika sudah terdapat file di `src/bin/`, menjalankan `cargo run` tanpa `--bin` dapat memicu pesan *"could not determine which binary to run"*. Solusinya, sertakan `--bin <nama_binary>` atau tambahkan `default-run = "jawaban"` di bawah `[package]` pada `Cargo.toml`.

<details>
<summary>Daftar perintah Cargo dan penyelesaian masalah umum</summary>

<br>

| Perintah | Kegunaan |
| :--- | :--- |
| `cargo run` | Compile dan langsung menjalankan program |
| `cargo check` | Mengecek error sintaks & tipe dengan cepat tanpa menghasilkan binary |
| `cargo build` / `cargo build --release` | Compile mode debug / mode rilis teroptimasi |
| `cargo test` | Menjalankan seluruh unit test (`#[test]`) |
| `cargo fmt` | Merapikan format penulisan kode otomatis |
| `cargo clippy` | Linter untuk mendeteksi pola kurang idiomatik |

- **Kompilasi satu file lepas:** `rustc coba.rs` menghasilkan executable (`.\coba.exe` di PowerShell atau `./coba` di Linux/macOS).
- **`rustc` / `cargo` tidak dikenali setelah instalasi:** Tutup penuh editor/terminal lalu buka ulang, atau refresh `PATH` di PowerShell:
  ```powershell
  $env:Path = [System.Environment]::GetEnvironmentVariable("Path","Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path","User")
  ```
- **`rust-analyzer failed to fetch workspace`:** Arahkan `.vscode/settings.json` ke `Cargo.toml` subfolder:
  ```json
  {
    "rust-analyzer.linkedProjects": ["./latihan/Cargo.toml"]
  }
  ```
- **Menjaga repositori bersih sebelum commit:** Tambahkan `target/`, `*.exe`, dan `*.pdb` ke `.gitignore`.

</details>

---

## Lima Prinsip Inti Rust

| Prinsip | Penjelasan Singkat |
| :--- | :--- |
| **Immutable secara default** | `let x = 10;` tidak dapat diubah; gunakan `let mut x = 10;` hanya saat mutasi memang diperlukan. |
| **Tidak ada `null`** | Nilai opsional direpresentasikan dengan `Option<T>` (`Some(val)` atau `None`) sehingga kasus kosong ditangani saat kompilasi. |
| **Ekspresi vs Pernyataan** | Baris terakhir di dalam blok `{ ... }` tanpa titik koma (`;`) otomatis menjadi nilai kembalian fungsi atau blok. |
| **Compiler sebagai pembimbing** | Pesan error `rustc` dirancang rinci beserta baris kesalahan dan saran perbaikan yang dapat langsung diikuti. |
| **Iterator bersifat lazy** | Rangkaian `.iter().filter(...).map(...)` baru dieksekusi saat bertemu consumer (`.collect()`, `.find()`, `.sum()`, `.fold()`, atau `for`). |
