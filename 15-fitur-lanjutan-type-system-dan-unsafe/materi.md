[🏠 Daftar Isi](../README.md) · [⬅️ Bab 14](../14-trait-standar-dan-operator-overloading/materi.md) · [📝 Latihan Soal Bab 15](./soal.md)

# 🔴 Bab 15: Fitur Lanjutan Type System, `Cow`, `LazyLock`, dan `unsafe` Rust

> [!NOTE]
> **Target Belajar Bab Ini:**
> - Mencegah bug tertukarnya nilai bertipe dasar sama menggunakan **Newtype Pattern**.
> - Menghemat alokasi memori Heap dengan **`Cow<'a, str>`** (*Clone-on-Write*).
> - Menginisialisasi data global secara aman dan *thread-safe* dengan **`LazyLock`**.
> - Mengenal **Never Type (`!`)**, **Type-State Pattern (`PhantomData`)**, atribut compiler, dan aturan **`unsafe` Rust**.

---

## 1. `type` Alias & Newtype Pattern

- **`type` Alias:** Sekadar nama lain untuk tipe yang panjang (`type Hasil<T> = Result<T, Box<dyn std::error::Error>>;`).
- **Newtype Pattern:** Membungkus tipe menjadi `struct` baru agar dicek ketat oleh compiler:

```rust
struct Kilometer(f64);
struct Mil(f64);

fn jarak_tempuh(km: Kilometer) {
    println!("Jarak: {} km", km.0);
}

fn main() {
    jarak_tempuh(Kilometer(12.5));
    // jarak_tempuh(Mil(12.5)); // ❌ ERROR compile! Mencegah tertukarnya satuan jarak!
}
```

---

## 2. `Cow<'a, str>` (*Clone-on-Write*)

```mermaid
flowchart LR
    IN["Input &amp;str"] --> CHK{"Perlu modifikasi teks?"}
    CHK -->|"Tidak"| B["Cow::Borrowed(&amp;str)\n✅ Zero Allocation!"]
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
```

---

## 3. Global State Aman: `LazyLock`

`std::sync::LazyLock` menginisialisasi data global tepat **satu kali** saat pertama kali diakses secara *thread-safe*:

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

> [!CAUTION]
> `unsafe` **tidak** mematikan Borrow Checker untuk variabel biasa, melainkan hanya membuka 5 kemampuan khusus di mana programmer bertanggung jawab penuh atas keamanan memori:
> 1. Dereference *raw pointer* (`*const T` / `*mut T`).
> 2. Memanggil `unsafe fn` atau fungsi FFI bahasa lain (`extern "C"`).
> 3. Mengakses/mengubah `static mut`.
> 4. Mengimplementasikan `unsafe trait`.
> 5. Mengakses field dari sebuah `union`.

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

⬅️ [Bab 14: Standard Library Traits](../14-trait-standar-dan-operator-overloading/materi.md) · [📝 Kerjakan Soal Bab 15](./soal.md) · [🏠 Kembali ke Daftar Isi](../README.md)

</div>
