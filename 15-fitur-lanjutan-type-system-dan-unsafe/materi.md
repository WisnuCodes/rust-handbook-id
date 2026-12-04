[🏠 Daftar Isi](../README.md) · [⬅️ Bab 14](../14-trait-standar-dan-operator-overloading/materi.md) · [📝 Latihan Soal Bab 15](./soal.md)

# 🔴 Bab 15: Fitur Lanjutan Type System, `Cow`, `LazyLock`, dan `unsafe` Rust

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 14 (Trait Standar & Operator Overloading)](../14-trait-standar-dan-operator-overloading/materi.md)** serta konsep memori dari [Bab 05](../05-lanjutan-lifetime-smart-pointer-async/materi.md). Kita membahas idiom type system modern (**Newtype, `Cow`, `LazyLock`, `!`, `PhantomData`**) dan fondasi `unsafe` Rust sebelum memasuki modul arsitektur & skala produksi mulai [Bab 16](../16-trait-lanjutan-deref-dan-arsitektur-modul/materi.md).
>
> **Target Belajar Bab Ini:**
> - Mencegah bug tertukarnya nilai bertipe dasar sama menggunakan **Newtype Pattern**.
> - Menghemat alokasi memori Heap dengan **`Cow<'a, str>`** (*Clone-on-Write*).
> - Menginisialisasi data global secara aman dan *thread-safe* dengan **`LazyLock`**.
> - Mengenal **Never Type (`!`)**, **Type-State Pattern (`PhantomData`)**, atribut compiler, dan aturan **`unsafe` Rust**.

---

## 1. `type` Alias & Newtype Pattern

- **`type` Alias:** Sekadar nama panggilan lain untuk tipe yang panjang agar mudah dibaca (contoh: `type Hasil<T> = Result<T, Box<dyn std::error::Error>>;`). Catatan: `type` alias **bukan** tipe baru — compiler tetap menganggapnya sama dengan tipe aslinya.
- **Newtype Pattern (`struct Kilometer(f64);`):** Membungkus satu nilai ke dalam *tuple struct* agar menjadi **tipe yang benar-benar berbeda di mata compiler**! Ini teknik klasik Rust untuk mencegah bug fatal seperti tertukarnya satuan (`Kilometer` vs `Mil`, `UserId` vs `OrderId`) dengan **biaya performa nol** (*zero-cost abstraction* saat kompilasi).

```rust
struct Kilometer(f64);
struct Mil(f64);

fn jarak_tempuh(km: Kilometer) {
    println!("Jarak: {} km", km.0);
}

fn main() {
    let jarak_km = Kilometer(12.5);
    let jarak_mil = Mil(12.5);
    jarak_tempuh(jarak_km);
    println!("Jarak lain dalam mil: {} mi", jarak_mil.0);
    // jarak_tempuh(jarak_mil); // ❌ ERROR compile! Mencegah tertukarnya satuan jarak!
}
```

---

## 2. `Cow<'a, str>` (*Clone-on-Write*)

Bayangkan sebuah fungsi pembersih teks yang sebagian besar inputnya **sudah bersih** (tidak perlu diubah) dan hanya sesekali perlu dimodifikasi:
- Jika fungsi mengembalikan `&str`, kamu tidak bisa mengembalikan string baru hasil modifikasi.
- Jika fungsi selalu mengembalikan `String`, input yang tidak berubah pun terpaksa dialokasikan ke Heap (boros!).

**`Cow<'a, str>`** (*Clone-on-Write*) menyelesaikan dilema ini: ia adalah `enum` berisi `Cow::Borrowed(&str)` (hanya meminjam, **0 alokasi memori**) atau `Cow::Owned(String)` (alokasi baru **hanya saat data memang perlu diubah**).

```mermaid
flowchart LR
    IN["Input &str"] --> CHK{"Perlu modifikasi teks?"}
    CHK -->|"Tidak"| B["Cow::Borrowed(&str)\n✅ Zero Allocation!"]
    CHK -->|"Ya"| O["Cow::Owned(String)\nAlokasi hanya jika perlu"]
```

```rust
use std::borrow::Cow;

fn hapus_spasi_jika_ada(teks: &str) -> Cow<'_, str> {
    if teks.contains(' ') {
        Cow::Owned(teks.replace(' ', "_")) // Alokasi String baru hanya saat perlu
    } else {
        Cow::Borrowed(teks)               // Tidak mengalokasikan memori!
    }
}

fn main() {
    println!("{}", hapus_spasi_jika_ada("rust"));         // Borrowed
    println!("{}", hapus_spasi_jika_ada("belajar rust")); // Owned
}
```

---

## 3. Global State Aman: `LazyLock`

Di Rust, variabel `static` biasa harus sudah diketahui nilainya saat kompilasi — jadi kamu **tidak bisa** langsung membuat `static MAP: HashMap<...> = HashMap::from([...]);` karena `HashMap` butuh alokasi Heap saat runtime.

**`std::sync::LazyLock`** (tersedia bawaan sejak Rust 1.80) memecahkan masalah ini secara aman & *thread-safe*: nilai di dalamnya baru diinisialisasi **tepat 1 kali** saat pertama kali dibaca!

```rust
use std::collections::HashMap;
use std::sync::LazyLock;

static KODE_NEGARA: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    HashMap::from([("ID", "Indonesia"), ("JP", "Jepang")])
});

fn main() {
    println!("ID = {:?}", KODE_NEGARA.get("ID"));
}
```

---

## 4. Never Type (`!`) & Atribut Compiler

- **Never Type (`!`):** Menandakan fungsi tidak pernah kembali secara normal (`panic!`, `loop` tanpa `break`, `std::process::exit(1)`).
- **Atribut Penting:**
  - `#[must_use]` -> compiler memberi warning jika nilai kembalian fungsi diabaikan.
  - `#[inline]` -> menyarankan compiler meng-inline fungsi kecil.
  - `#[allow(dead_code)]` -> mematikan warning untuk kode yang belum terpakai.
  - `#[cfg(target_os = "windows")]` -> kompilasi kondisional per OS.

---

## 5. `unsafe` Rust

Rust aman karena compiler memverifikasi aturan memori (*Borrow Checker*). Namun saat berinteraksi langsung dengan hardware, sistem operasi, bahasa C (FFI), atau membangun struktur data tingkat rendah, ada hal-hal yang compiler tidak bisa buktikan sendiri keamanannya — di sinilah blok **`unsafe { ... }`** dipakai.

> [!CAUTION]
> `unsafe` **tidak** mematikan Borrow Checker untuk variabel biasa! Blok `unsafe` hanya membuka **5 kemampuan khusus** di mana **programmer** (bukan compiler) yang wajib memastikan keamanannya secara manual:
> 1. Dereference *raw pointer* (`*const T` / `*mut T`).
> 2. Memanggil `unsafe fn` atau fungsi FFI bahasa lain (`extern "C"`).
> 3. Mengakses/mengubah `static mut`.
> 4. Mengimplementasikan `unsafe trait`.
> 5. Mengakses field dari sebuah `union`.

Perhatikan contoh di bawah: membuat raw pointer (`let ptr_baca: *const i32 = &angka;`) sebenarnya **boleh di kode Rust aman**, tetapi **membaca atau menulis isi alamat yang ditunjuk (`*ptr_ubah += 5`, `*ptr_baca`)** wajib berada di dalam `unsafe { ... }`.

```rust
fn main() {
    let mut angka = 10;
    let ptr_baca: *const i32 = &angka;
    let ptr_ubah: *mut i32 = &mut angka;

    unsafe {
        *ptr_ubah += 5;
        println!("Nilai via raw pointer: {}", *ptr_baca); // 15
    }
}
```

---

<div align="center">

⬅️ [Bab 14: Standard Library Traits](../14-trait-standar-dan-operator-overloading/materi.md) · [📝 Kerjakan Soal Bab 15](./soal.md) · ➡️ [Bab 16: Trait Lanjutan & Arsitektur Modul](../16-trait-lanjutan-deref-dan-arsitektur-modul/materi.md)

</div>
