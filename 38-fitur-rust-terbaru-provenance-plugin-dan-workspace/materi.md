[🏠 Daftar Isi](../README.md) · [⬅️ Bab 37](../37-cxx-bindgen-asm-build-speed-dan-cicd/materi.md) · [📝 Latihan Soal Bab 38](./soal.md)

# 🚀 Bab 38: Fitur Rust Terbaru (1.86–1.88+), *Strict Provenance*, Plugin Runtime, Monorepo, & AI/ML

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 37](../37-cxx-bindgen-asm-build-speed-dan-cicd/materi.md)** serta menyambung aturan *aliasing* Miri di [Bab 26](../26-unsafe-lanjutan-maybeuninit-unsafecell-dan-miri/materi.md) dan fitur Edition 2024 di [Bab 36](../36-edition-2024-cancellation-safety-dan-rustls-quic/materi.md). Seluruh fondasi industri dari Bab 16–38 kemudian kita satukan dalam **Proyek Capstone Produksi** di [Bab 39](../39-proyek-capstone-backend-produksi/materi.md).
>
> **Fokus Pembahasan:**  
> Bab ini merangkum fitur bahasa Rust modern pasca-Edition 2024 (**Trait Upcasting**, **Let Chains**, **Strict Pointer Provenance**), sistem plugin dinamis dengan `libloading`, tata kelola monorepo Cargo, serta ekosistem AI/ML & Vector Search di Rust.

---

## 1. Fitur Rust Modern (1.86–1.88+)

### A. Trait Upcasting (`dyn Subtrait` ➔ `dyn Supertrait` & `dyn Any`)
Sejak **Rust 1.86**, jika `trait Sub: Super`, referensi `&dyn Sub` (atau `Box<dyn Sub>`, `Arc<dyn Sub>`) dapat **langsung di-cast (*upcast*)** menjadi `&dyn Super` (termasuk ke `&dyn std::any::Any`) tanpa perlu menulis method boilerplate seperti `fn as_any(&self) -> &dyn Any;` lagi!

```rust
use std::any::Any;

trait Identitas: Any {
    fn id(&self) -> u32;
}

trait Pengguna: Identitas {
    fn nama(&self) -> &str;
}

struct Admin {
    kode: u32,
    username: String,
}

impl Identitas for Admin {
    fn id(&self) -> u32 {
        self.kode
    }
}

impl Pengguna for Admin {
    fn nama(&self) -> &str {
        &self.username
    }
}

fn cetak_id_saja(identitas: &dyn Identitas) {
    println!("ID dari supertrait: {}", identitas.id());
}

fn main() {
    let admin = Admin {
        kode: 77,
        username: String::from("super_admin"),
    };
    let sub: &dyn Pengguna = &admin;

    // Trait Upcasting langsung dari &dyn Pengguna -> &dyn Identitas dan &dyn Any!
    let super_ref: &dyn Identitas = sub;
    cetak_id_saja(super_ref);

    let any_ref: &dyn Any = sub;
    if let Some(a) = any_ref.downcast_ref::<Admin>() {
        println!("Berhasil downcast dari upcast Any: {}", a.nama());
    }
}
```

### B. Let Chains (`if let ... && let ...`)
Sejak **Rust 1.88** (di Edition 2024), kita bisa merangkai `let` pattern matching bersama ekspresi boolean dengan `&&` di dalam `if` dan `while`, sehingga menghindari *nested match* yang menjorok dalam (*pyramid of doom*):

```rust
struct Request<'a> {
    header_auth: Option<&'a str>,
    is_active: bool,
}

fn proses_request(req: &Request<'_>) -> Result<u64, &'static str> {
    if req.is_active
        && let Some(token) = req.header_auth
        && let Some(id_str) = token.strip_prefix("user:")
        && let Ok(user_id) = id_str.parse::<u64>()
    {
        Ok(user_id)
    } else {
        Err("Autentikasi gagal")
    }
}

fn main() {
    let req_ok = Request {
        header_auth: Some("user:4042"),
        is_active: true,
    };
    println!("Hasil Let Chains: {:?}", proses_request(&req_ok));
}
```

---

## 2. *Strict Pointer Provenance* (`std::ptr`)

Di balik aturan *Stacked Borrows* / *Tree Borrows* (Miri, [Bab 26](../26-unsafe-lanjutan-maybeuninit-unsafecell-dan-miri/materi.md)), setiap pointer di Rust membawa **provenance** (asal-usul hak akses alokasi memorinya), bukan sekadar angka alamat memori.

Mengubah pointer ke `usize` (`ptr as usize`) lalu kembali ke pointer (`addr as *const T`) membuat provenance hilang dan rawan *Undefined Behavior*. Gunakan **Strict Provenance API** (stabil sejak Rust 1.84):

| Operasi Modern | Kegunaan Aman |
| :--- | :--- |
| **`ptr.addr()`** | Membaca alamat integer `usize` tanpa membocorkan/merusak provenance |
| **`ptr.with_addr(baru)`** | Membuat pointer baru dengan alamat `baru` **sambil tetap mempertahankan provenance asli dari `ptr`** (misalnya untuk *pointer tagging* bit rendah!) |
| **`std::ptr::without_provenance::<T>(addr)`** | Membuat pointer dummy/sentinel dari alamat integer (misal `0x1000` atau penanda `NonNull::dangling`) yang memang **tidak boleh di-dereference** |

```rust
fn main() {
    let data = 42_u64;
    let ptr: *const u64 = &data;

    // Menyimpan tag 1-bit di alamat selaras (bit paling bawah pointer u64 selalu 0)
    let alamat_asli = ptr.addr();
    let ptr_bertanda = ptr.with_addr(alamat_asli | 1);
    println!("Bit tag terbaca: {}", ptr_bertanda.addr() & 1);

    // Mengembalikan alamat asli dengan provenance yang TETAP valid!
    let ptr_pulih = ptr_bertanda.with_addr(ptr_bertanda.addr() & !1);
    // SAFETY: `ptr_pulih` mewarisi provenance valid `&data` dan menunjuk tepat ke `data`
    let nilai = unsafe { *ptr_pulih };
    println!("Nilai yang dibaca kembali: {}", nilai);
}
```

---

## 3. Dynamic Linking & Sistem Plugin Runtime (`cdylib` + `libloading`)

Jika aplikasi desktop, game engine, atau CLI ingin mendukung **plugin pihak ketiga yang dimuat dinamis saat runtime** (`.dll` di Windows, `.so` di Linux, `.dylib` di macOS) tanpa me-recompile aplikasi utama:

1. **Di crate plugin (`Cargo.toml`):** set `crate-type = ["cdylib"]` dan ekspor simbol ABI C (`#[unsafe(no_mangle)] pub extern "C" fn ...`).
2. **Di aplikasi host:** gunakan crate **`libloading`** untuk membuka library dinamis dan mencari alamat fungsi:

```rust,ignore
use libloading::{Library, Symbol};

fn muat_plugin(path_so_atau_dll: &str) -> Result<i32, Box<dyn std::error::Error>> {
    // SAFETY: library eksternal harus memenuhi kontrak ABI C yang diharapkan host
    unsafe {
        let lib = Library::new(path_so_atau_dll)?;
        let hitung: Symbol<unsafe extern "C" fn(i32, i32) -> i32> = lib.get(b"hitung_plugin")?;
        Ok(hitung(10, 25))
    }
}
```

> [!WARNING]
> Plugin `cdylib` **harus berkomunikasi lewat ABI C (`#[repr(C)]`)**, bukan struct `String`/`Vec` Rust biasa, karena ABI internal Rust tidak dijamin stabil antar versi compiler!

---

## 4. Monorepo Governance & Manajemen Workspace Skala Besar

Saat proyek berkembang menjadi 10–50 crate dalam satu workspace:

```toml
# Cargo.toml di root monorepo
[workspace]
resolver = "2"
members = ["crates/*"]

[workspace.package]
version = "1.2.0"
edition = "2024"
license = "MIT OR Apache-2.0"

[workspace.dependencies]
serde = { version = "1.0", features = ["derive"] }
tokio = { version = "1.40", features = ["full"] }
```

Di setiap `crates/api/Cargo.toml`, cukup mewarisi nilai dari root:
```toml
[package]
name = "api"
version.workspace = true
edition.workspace = true

[dependencies]
serde.workspace = true
```

| Alat Monorepo | Fungsi Utama |
| :--- | :--- |
| **`cargo-semver-checks`** | Memindai diff API publik crate untuk memastikan update versi tidak diam-diam membuat *breaking change* (*SemVer violation*) |
| **`cargo-hakari`** | Menghasilkan *workspace-hack crate* agar seluruh member workspace berbagi set feature dependensi yang sama sehingga menghemat waktu kompilasi ulang |

---

## 5. Ekosistem AI / ML Inference & Vector Search di Rust

Rust kini menjadi fondasi banyak runtime AI/RAG karena kecepatan eksekusi tinggi, nol *Garbage Collector pause*, dan kemudahan binding GPU:

| Crate | Kategori | Fungsi Utama |
| :--- | :--- | :--- |
| **`candle`** (*Hugging Face*) | ML Framework murni Rust | Menjalankan inferensi model PyTorch/SafeTensors/LLM (Llama, Whisper, BERT) di CPU, CUDA, atau Metal tanpa Python runtime |
| **`ort`** | ONNX Runtime Binding | Menjalankan model terlatih apa pun (`.onnx` dari PyTorch/TensorFlow/scikit-learn) dengan akselerasi perangkat keras |
| **`qdrant-client`** | Vector Database | Menyimpan dan mencari *vector embedding* berdimensi tinggi secara ultra-cepat (Qdrant sendiri dibangun dengan Rust!) |
| **`rig`** | LLM / Agent Framework | Orkestrasi prompt, *tool calling*, dan pipeline RAG modular berbasis async Rust |

---

<div align="center">

⬅️ [Bab 37: C++ `cxx`/`bindgen`, `asm!`, Build Speed & CI/CD](../37-cxx-bindgen-asm-build-speed-dan-cicd/materi.md) · [📝 Kerjakan Soal Bab 38](./soal.md) · [Bab 39: Proyek Capstone Backend Produksi ➡️](../39-proyek-capstone-backend-produksi/materi.md)

</div>
