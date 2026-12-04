[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 37](./materi.md)

# 📝 Soal Latihan Bab 37: `cxx`/`bindgen`, `asm!`, Akselerasi Build, & CI/CD

**Daftar Progres:**
- [ ] Soal 1 — Memilih Alat Interop C/C++ (`bindgen`, `cbindgen`, `cxx`) (`🟢 Mudah`)
- [ ] Soal 2 — Konfigurasi `.cargo/config.toml` untuk Linker Cepat & Target Build (`🟢 Mudah`)
- [ ] Soal 3 — Menyusun Simulator Evaluasi Gerbang CI Matrix Lintas Platform (`🟡 Menengah`)
- [ ] Soal 4 — Parsing Target Triple Cross-Compile (`arch-vendor-os-abi`) (`🟡 Menengah`)
- [ ] Soal 5 — Menjaga Portabilitas Inline Assembly dengan `#[cfg(target_arch)]` (`🟡 Menengah`)

---

## Soal 1 (`🟢 Mudah`) — Menentukan Generator Interop yang Tepat

Cocokkan 3 skenario berikut dengan alat yang tepat (`bindgen`, `cbindgen`, atau `cxx`):
1. Kamu membuat library kriptografi di Rust dan ingin tim C++ memanggilnya memakai file `.h` yang selalu sinkron.
2. Kamu perlu membungkus library C sistem (`libsqlite3.h`) agar fungsinya tersedia di Rust tanpa mengetik ulang 500 fungsi `extern "C"`.
3. Proyek Rust dan C++ modern saling bertukar `std::string` dan `std::vector` secara *type-safe*.

<details><summary>💡 Petunjuk</summary>

Perhatikan arah panahnya: Rust ➔ C, C ➔ Rust, atau jembatan aman dua arah C++.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

1. Rust ➔ Header `.h` untuk C/C++ -> **`cbindgen`**
2. Header `.h` C ➔ Kode FFI Rust -> **`bindgen`**
3. Jembatan aman dua arah Rust ↔ C++ modern -> **`cxx`**

</details>

---

## Soal 2 (`🟢 Mudah`) — Konfigurasi `.cargo/config.toml` untuk Build Cepat

Tuliskan contoh isi file `.cargo/config.toml` untuk mengaktifkan `RUSTC_WRAPPER = "sccache"` di bagian `[build]` serta menambahkan flag linker `-fuse-ld=lld` untuk target `x86_64-unknown-linux-gnu`.

<details><summary>💡 Petunjuk</summary>

Gunakan `[build] rustc-wrapper = "sccache"` dan `[target.x86_64-unknown-linux-gnu] rustflags = ["-C", "link-arg=-fuse-ld=lld"]`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```toml
[build]
rustc-wrapper = "sccache"

[target.x86_64-unknown-linux-gnu]
rustflags = ["-C", "link-arg=-fuse-ld=lld"]
```
</details>

---

## Soal 3 (`🟡 Menengah`) — Simulator Ringkasan Matrix CI (`cargo nextest` & `clippy`)

Buat struct `JobCi { os: &'static str, lolos_fmt: bool, lolos_clippy: bool, lolos_test: bool }`. Buat fungsi `fn semua_job_siap_merge(jobs: &[JobCi]) -> bool` yang memastikan seluruh OS (`ubuntu-latest`, `windows-latest`, `macos-latest`) lulus ketiga pemeriksaan, dan cetak OS mana saja yang gagal jika ada yang false!

<details><summary>💡 Petunjuk</summary>

Gunakan `.iter().all(...)` untuk status akhir, dan cetak detail job yang gagal sebelum mengembalikan `false`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
struct JobCi {
    os: &'static str,
    lolos_fmt: bool,
    lolos_clippy: bool,
    lolos_test: bool,
}

impl JobCi {
    fn sukses(&self) -> bool {
        self.lolos_fmt && self.lolos_clippy && self.lolos_test
    }
}

fn semua_job_siap_merge(jobs: &[JobCi]) -> bool {
    let mut semua_ok = true;
    for job in jobs {
        if !job.sukses() {
            println!("[GAGAL] Pipeline bermasalah di OS: {}", job.os);
            semua_ok = false;
        }
    }
    semua_ok
}

fn main() {
    let matrix = [
        JobCi { os: "ubuntu-latest", lolos_fmt: true, lolos_clippy: true, lolos_test: true },
        JobCi { os: "windows-latest", lolos_fmt: true, lolos_clippy: true, lolos_test: true },
        JobCi { os: "macos-latest", lolos_fmt: true, lolos_clippy: false, lolos_test: true },
    ];

    let siap = semua_job_siap_merge(&matrix);
    println!("Status akhir PR boleh di-merge: {}", siap);
    assert!(!siap);
}
```
</details>

---

## Soal 4 (`🟡 Menengah`) — Parser Target Triple Cross-Compile Cargo

Target cross-compile di Cargo ditulis seperti `"aarch64-unknown-linux-gnu"` atau `"x86_64-pc-windows-msvc"`. Buat fungsi `fn urai_target(triple: &str) -> Option<(&str, &str, &str)>` yang memisahkan `(arch, vendor, sisanya_os_abi)` berdasarkan tanda `-` pertama dan kedua (misal `"aarch64"`, `"unknown"`, `"linux-gnu"`).

<details><summary>💡 Petunjuk</summary>

Panggil `.split_once('-')` dua kali berturut-turut!

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
fn urai_target(triple: &str) -> Option<(&str, &str, &str)> {
    let (arch, sisa1) = triple.split_once('-')?;
    let (vendor, os_abi) = sisa1.split_once('-')?;
    Some((arch, vendor, os_abi))
}

fn main() {
    for t in [
        "aarch64-unknown-linux-gnu",
        "x86_64-pc-windows-msvc",
        "wasm32-unknown-unknown",
    ] {
        println!("{} -> {:?}", t, urai_target(t));
    }
}
```
</details>

---

## Soal 5 (`🟡 Menengah`) — Fallback Portabel untuk Optimasi Khusus Arsitektur

Karena `core::arch::asm!` hanya berjalan pada arsitektur CPU tertentu, best practice di Rust adalah selalu menyediakan **fallback portabel murni Rust** dengan `#[cfg(...)]`.
Buat fungsi `fn hitung_bit_satu(n: u32) -> u32` yang memiliki cabang khusus `#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]` dan fallback `#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]` (keduanya memakai `n.count_ones()` agar portabel dan aman di semua mesin!).

<details><summary>💡 Petunjuk</summary>

Kamu bisa meletakkan dua definisi `fn hitung_bit_satu` dengan atribut `#[cfg(...)]` yang saling meniadakan.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

```rust
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
fn hitung_bit_satu(n: u32) -> u32 {
    // Pada CPU modern, .count_ones() otomatis terkompilasi ke instruksi POPCNT/CNT!
    n.count_ones()
}

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
fn hitung_bit_satu(n: u32) -> u32 {
    n.count_ones()
}

fn main() {
    let angka = 0b1011_0100_u32;
    println!("Jumlah bit 1 di {:b} = {}", angka, hitung_bit_satu(angka));
    assert_eq!(hitung_bit_satu(angka), 4);
}
```
</details>

---

<div align="center">

⬅️ [Kembali ke Materi Bab 37](./materi.md) · [🏠 Daftar Isi](../README.md)

</div>
