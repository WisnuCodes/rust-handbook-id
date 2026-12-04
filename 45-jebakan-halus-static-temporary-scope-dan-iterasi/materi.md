[🏠 Daftar Isi](../README.md) · [⬅️ Bab 44](../44-combinator-option-result-dan-keamanan-numerik/materi.md) · [📝 Latihan Soal Bab 45](./soal.md)

# 🎯 Bab 45: Jebakan Halus Ownership — `T: 'static`, Temporary Scope, Mutasi Saat Iterasi, & *Match Ergonomics*

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi kali ini **melanjutkan [Bab 44](../44-combinator-option-result-dan-keamanan-numerik/materi.md)** sekaligus meluruskan konsep Lifetime dari [Bab 05](../05-lanjutan-lifetime-smart-pointer-async/materi.md), Mutex/RefCell di loop ([Bab 43](../43-partial-move-interior-mutability-dan-closure-capture/materi.md)), serta iterasi mutasi atas `Vec` ([Bab 03](../03-koleksi-closure-dan-iterator/materi.md)). Selanjutnya kita menutup seluruh seri di [Bab 46](../46-two-phase-borrows-apit-controlflow-dan-algoritma-slice/materi.md).
>
> **Fokus Pembahasan:**  
> Bab ini membongkar empat kesalahpahaman paling halus yang sering menjebak programmer Rust meski sudah menguasai sintaks dasar: arti sebenarnya dari **`T: 'static`**, jebakan deadlock di header **`match`/`while let`**, cara benar **memodifikasi koleksi sambil iterasi**, dan ***Match Ergonomics***.

---

## 1. Miskonsepsi #1 di Rust: `T: 'static` vs `&'static T`

Hampir semua pemula mengira syarat `T: 'static` (yang diminta `std::thread::spawn`, `tokio::spawn`, dan `std::any::Any`) berarti *"data harus hardcode di binary dan hidup selamanya sampai program mati"*. **Itu salah besar!**

Ada dua hal yang sangat berbeda:

| Bentuk | Arti Sebenarnya | Contoh yang Memenuhi |
| :--- | :--- | :--- |
| **`&'static T`** | Referensi pinjaman yang benar-benar hidup sepanjang sisa hidup program | `"literal teks"` atau referensi ke `static` |
| **`T: 'static`** *(Trait Bound)* | **Tipe `T` tidak mengandung referensi pinjaman ber-lifetime pendek (`&'a ...`)!** Boleh dibuat dinamis saat runtime dan langsung di-drop kapan saja! | `String`, `Vec<i32>`, `Box<str>`, `i32` (karena semuanya *owned*, tidak meminjam siapa pun!) |

```rust
use std::thread;

fn wajib_static_bound<T: std::fmt::Debug + Send + 'static>(nilai: T) {
    thread::spawn(move || {
        println!("Diproses di thread lain: {:?}", nilai);
    })
    .join()
    .unwrap();
}

fn main() {
    // `dinamis` dibuat di runtime dan langsung di-drop setelah thread selesai!
    // Tetap memenuhi `String: 'static` karena `String` MEMILIKI datanya sendiri (bukan `&str` sementara).
    let dinamis = format!("Pengguna-{}", 42);
    wajib_static_bound(dinamis);
}
```

---

## 2. Jebakan Deadlock di Header `match` & `while let` (*Temporary Scope*)

Perhatikan pola kode berbahaya di bawah ini:

```rust,ignore
use std::sync::Mutex;

let antrean = Mutex::new(vec![1, 2, 3]);

// ❌ DEADLOCK! `MutexGuard` sementara dari `antrean.lock()` di header `while let`
// TETAP HIDUP selama seluruh badan loop `{ ... }`!
while let Some(item) = antrean.lock().unwrap().pop() {
    println!("Item: {}", item);
    // Jika di dalam sini ada baris `antrean.lock().unwrap().push(...)` -> HANG SELAMANYA!
}
```

Mengapa? Karena di header `while let` dan `match`, **temporary guard hidup hingga akhir seluruh blok loop/`match`**! *(Catatan penting: sejak **Rust Edition 2024**, temporary scope pada **`if let`** dan tail expression telah diperpendek sehingga `if let` jauh lebih aman, namun `while let` masih menahan temporary guard di kondisi header!)*

### ✅ Cara Aman Memperpendek Scope Lock

```rust
use std::sync::Mutex;

fn main() {
    let antrean = Mutex::new(vec![10, 20]);

    // Pindahkan `antrean.lock().unwrap().pop()` ke dalam blok `{ ... }` atau helper terpisah,
    // sehingga `MutexGuard` LANGSUNG di-drop sebelum isi loop berjalan!
    loop {
        let item = {
            let mut guard = antrean.lock().unwrap();
            guard.pop()
        }; // <-- MutexGuard OTOMATIS terbuka di sini!

        let Some(nilai) = item else { break };
        println!("Memproses: {}", nilai);
        if nilai == 20 {
            antrean.lock().unwrap().push(15); // ✅ Aman, tidak deadlock!
        }
    }
}
```

---

## 3. Memodifikasi `Vec` / `HashMap` Sambil Iterasi

Pembelajar dari Python/JS sering mencoba menghapus elemen di tengah loop `for x in &mut vec`, yang selalu ditolak borrow checker untuk mencegah *iterator invalidation* (elemen bergeser saat pointer masih membaca).

### 4 Cara Idiomatis di Rust

| Kebutuhan | Solusi Idiomatis |
| :--- | :--- |
| Menghapus elemen sambil memodifikasi sisanya | **`.retain(...)`** atau **`.retain_mut(...)`** |
| Mengambil elemen yang dihapus sebagai iterator baru | **`.drain(..)`** (atau `.extract_if(...)`) |
| Mengubah **dua elemen berbeda** di satu slice bersamaan secara `&mut` | **`.split_at_mut(idx)`** |
| Menukar seluruh isi koleksi dengan koleksi baru | **`std::mem::take(&mut vec)`** lalu bangun ulang |

```rust
fn main() {
    // 1. `.retain_mut()` untuk memfilter sekaligus memodifikasi elemen `Vec` di tempat:
    let mut skor = vec![10, 45, 80, 30];
    skor.retain_mut(|x| {
        *x += 5;
        *x >= 40 // Hanya pertahankan yang >= 40 setelah ditambah 5
    });
    println!("Skor lolos setelah retain_mut: {:?}", skor);

    // 2. `.split_at_mut()` untuk meminjam dua elemen `&mut` dari slice yang sama sekaligus:
    let mut data = [1, 2, 3, 4];
    let (kiri, kanan) = data.split_at_mut(2);
    std::mem::swap(&mut kiri[0], &mut kanan[1]);
    println!("Setelah swap lintas slice: {:?}", data);
}
```

---

## 4. *Match Ergonomics* (*Default Binding Modes*) & Destructuring Parameter

Saat menulis `match &opt_teks { Some(s) => ..., None => ... }`, kenapa `s` otomatis bertipe `&String` meskipun kita tidak menulis `&Some(ref s)`?

Itulah fitur **Match Ergonomics (*Default Binding Modes*)**: setiap kali pattern matching melewati referensi `&` (atau `&mut`), compiler secara otomatis mengubah mode pengikatan variabel di dalamnya menjadi **`ref`** (atau **`ref mut`**)!

Kita juga bisa langsung men-destructure tuple/struct tepat di **parameter fungsi dan closure**:

```rust
struct Titik(i32, i32);

// Destructuring langsung di parameter fungsi!
fn jarak_manhattan(Titik(x1, y1): &Titik, Titik(x2, y2): &Titik) -> i32 {
    (x1 - x2).abs() + (y1 - y2).abs()
}

fn main() {
    let opt = Some(String::from("Match Ergonomics"));

    // `&opt` memicu Default Binding Mode `ref`, sehingga `s` bertipe `&String`:
    match &opt {
        Some(s) => println!("Dipinjam otomatis: {} (len {})", s, s.len()),
        None => println!("Kosong"),
    }
    println!("`opt` masih dimiliki di sini: {:?}", opt);

    // Destructuring langsung di closure `.map`:
    let pasangan = [(2, 5), (4, 1)];
    let jumlah: Vec<i32> = pasangan.iter().map(|&(a, b)| a + b).collect();
    println!("Jumlah pasangan: {:?}", jumlah);

    println!("Jarak: {}", jarak_manhattan(&Titik(1, 2), &Titik(4, 6)));
}
```

---

<div align="center">

⬅️ [Bab 44: Combinator `Option`/`Result` & Keamanan Numerik](../44-combinator-option-result-dan-keamanan-numerik/materi.md) · [📝 Kerjakan Soal Bab 45](./soal.md) · [Bab 46: Two-Phase Borrows, APIT, ControlFlow & Slice Cepat ➡️](../46-two-phase-borrows-apit-controlflow-dan-algoritma-slice/materi.md)

</div>
