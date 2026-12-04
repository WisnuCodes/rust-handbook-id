[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 31](./materi.md)

# 📝 Soal Latihan Bab 31: Fuzzing, Mutation Testing, Profiling, & Cargo Internals

**Daftar Progres:**
- [ ] Soal 1 — Mengubah Fungsi Rawan Panic Menjadi Fuzz-Safe (`🟢 Mudah–Menengah`)
- [ ] Soal 2 — Menulis Unit Test Anti-Mutant (Membunuh Mutant Logika) (`🟡 Menengah`)
- [ ] Soal 3 — Conditional Compilation dengan `#[cfg(...)]` (`🟢 Mudah`)
- [ ] Soal 4 — Perbandingan Alat Tooling Kualitas & Performa (`🟢 Mudah`)
- [ ] Soal 5 — Konfigurasi `[features]` Aditif dengan `dep:` di `Cargo.toml` (`🟡 Menengah`)

---

## Soal 1 (`🟢 Mudah–Menengah`) — Perbaiki Fungsi Rawan Panic Agar Siap Di-Fuzz

Fungsi berikut mudah *panic* saat di-fuzz dengan slice pendek atau angka batas:
```rust,ignore
fn ambil_rata2_dua_byte(data: &[u8]) -> u8 {
    (data[0] + data[1]) / 2
}
```
Tulis ulang menjadi `fn ambil_rata2_aman(data: &[u8]) -> Option<u8>` yang:
- Mengembalikan `None` jika `data.len() < 2`.
- Tidak mengalami *integer overflow panic* meski `data` berisi `[255, 255]`!

<details><summary>💡 Petunjuk</summary>

Gunakan `.first()` / `.get(0..2)` atau `let [a, b, ..] = data else { return None; };`, lalu jumlahkan dengan tipe lebih besar `u16` sebelum dibagi 2.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
fn ambil_rata2_aman(data: &[u8]) -> Option<u8> {
    let [a, b, ..] = data else {
        return None;
    };
    let jumlah = u16::from(*a) + u16::from(*b);
    Some((jumlah / 2) as u8)
}

fn main() {
    assert_eq!(ambil_rata2_aman(&[]), None);
    assert_eq!(ambil_rata2_aman(&[100]), None);
    assert_eq!(ambil_rata2_aman(&[255, 255]), Some(255));
    assert_eq!(ambil_rata2_aman(&[10, 20, 99]), Some(15));
    println!("Semua kasus fuzz-safe lulus tanpa panic!");
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Tes yang Membunuh Mutant (`cargo-mutants`)

Perhatikan fungsi berikut:
```rust,ignore
fn lolos_passing_grade(nilai: u8, hadir: bool) -> bool {
    nilai >= 75 && hadir
}
```
Jika `cargo-mutants` memutasi `>=` menjadi `>`, atau mengubah `&&` menjadi `||`, buat fungsi `uji_passing_grade()` di `main()` yang memverifikasi kasus batas (*boundary*) sehingga **semua** mutant tersebut tertangkap (`assert_eq!` gagal).

<details><summary>💡 Petunjuk</summary>

Uji minimal 3 kondisi batas: `(75, true) -> true` (membunuh `>=` jadi `>`), `(74, true) -> false`, dan `(90, false) -> false` (membunuh `&&` jadi `||`).

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
fn lolos_passing_grade(nilai: u8, hadir: bool) -> bool {
    nilai >= 75 && hadir
}

fn uji_passing_grade() {
    assert!(lolos_passing_grade(75, true), "Batas tepat 75 harus lulus");
    assert!(!lolos_passing_grade(74, true), "Nilai 74 harus gagal");
    assert!(!lolos_passing_grade(90, false), "Tidak hadir harus gagal");
}

fn main() {
    uji_passing_grade();
    println!("Test boundary cukup kuat untuk membunuh mutant umum!");
}
```
</details>

---

## Soal 3 (`🟢 Mudah`) — Conditional Compilation Berbasis `target_os` & `debug_assertions`

Buat fungsi `fn info_build()` yang mencetak `"Mode: DEBUG"` saat `#[cfg(debug_assertions)]` aktif dan `"Mode: RELEASE"` saat `#[cfg(not(debug_assertions))]`, serta menampilkan platform menggunakan `std::env::consts::OS`.

<details><summary>💡 Petunjuk</summary>

Kamu bisa menaruh `#[cfg(debug_assertions)]` langsung pada `let mode = ...;` atau memakai helper `const fn`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
fn mode_kompilasi() -> &'static str {
    if cfg!(debug_assertions) {
        "DEBUG"
    } else {
        "RELEASE"
    }
}

fn main() {
    println!(
        "Mode: {} | OS: {} | Arch: {}",
        mode_kompilasi(),
        std::env::consts::OS,
        std::env::consts::ARCH
    );
}
```
</details>

---

## Soal 4 (`🟢 Mudah`) — Memilih Alat Inspeksi yang Tepat

Cocokkan 4 skenario di bawah dengan perintah Cargo yang paling tepat:
1. Ingin melihat kode Rust asli yang dihasilkan `#[derive(Debug, Clone)]`.
2. Ingin mencari input byte acak yang memicu *panic* pada fungsi parser.
3. Ingin melihat baris mana di fungsi mana yang menghabiskan 80% waktu CPU.
4. Ingin menguji apakah unit test masih lulus jika operator `+` diam-diam diganti `-`.

<details><summary>💡 Petunjuk</summary>

Cocokkan dengan 4 alat utama dari Bab 31: `cargo expand`, `cargo fuzz`, `cargo flamegraph`, `cargo mutants`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

1. Melihat ekspansi `#[derive(...)]` -> **`cargo expand`**
2. Mencari *panic* dengan input acak -> **`cargo fuzz run <target>`**
3. Profiling *hotspot* CPU -> **`cargo flamegraph`**
4. Menguji ketahanan unit test terhadap mutasi kode -> **`cargo mutants`**

</details>

---

## Soal 5 (`🟡 Menengah`) — Merancang `[features]` Cargo yang Benar

Susun cuplikan `[package]`, `[dependencies]`, dan `[features]` di `Cargo.toml` untuk library `klien-ku` dengan aturan:
- Punya dependensi opsional `reqwest` dan `tokio`.
- Fitur default adalah `["http"]` yang mengaktifkan `dep:reqwest`.
- Fitur opsional `"async-runtime"` mengaktifkan `dep:tokio`.
- Fitur `"lengkap"` mengaktifkan `"http"` dan `"async-runtime"`.

<details><summary>💡 Petunjuk</summary>

Gunakan prefiks `dep:` agar Cargo tidak mengekspos nama `reqwest` atau `tokio` secara otomatis sebagai nama feature publik.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

```toml
[package]
name = "klien-ku"
version = "0.1.0"
edition = "2024"

[features]
default = ["http"]
http = ["dep:reqwest"]
async-runtime = ["dep:tokio"]
lengkap = ["http", "async-runtime"]

[dependencies]
reqwest = { version = "0.12", optional = true }
tokio = { version = "1", features = ["full"], optional = true }
```
</details>

---

<div align="center">

⬅️ [Kembali ke Materi Bab 31](./materi.md) · [🏠 Daftar Isi](../README.md)

</div>
