[🏠 Daftar Isi](../README.md) · [⬅️ Bab 45](../45-jebakan-halus-static-temporary-scope-dan-iterasi/materi.md) · [📝 Latihan Soal Bab 46](./soal.md)

# ⚡ Bab 46: *Two-Phase Borrows*, `impl Trait` vs Generics, `ControlFlow`, & Algoritma Slice Cepat

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Materi ini adalah **bab penutup setelah [Bab 45](../45-jebakan-halus-static-temporary-scope-dan-iterasi/materi.md)** yang menyatukan detail halus *Two-Phase Borrows*, perbedaan parameter `impl Trait` vs `<T>` ([Bab 04](../04-error-handling-generics-dan-trait/materi.md)), `ControlFlow` di iterator ([Bab 03](../03-koleksi-closure-dan-iterator/materi.md)), & algoritma slice ([Cheatsheet](../00-cheatsheet-sintaks-dan-fungsi-rust.md)). Setelah menuntaskan seluruh bab 00–46, saatnya mempraktikkannya lewat proyek nyata!
>
> **Fokus Pembahasan:**  
> Bab ini melengkapi 4 detail penting perilaku `rustc` dan `std` agar pemahaman bahasamu benar-benar bulat: **mengapa `vec.push(vec.len())` diperbolehkan**, **kapan `fn(x: impl Trait)` berbeda dengan `fn<T: Trait>(x: T)`**, **penggunaan `std::ops::ControlFlow`**, serta **algoritma pencarian/sorting cepat pada slice**.

---

## 1. *Two-Phase Borrows* (`vec.push(vec.len())`)

Di Rust modern (NLL), ekspresi berikut **berhasil compile** meski terlihat meminjam `&mut v` dan `&v` di satu baris yang sama:

```rust
use std::collections::HashMap;

fn main() {
    let mut v = vec![10, 20, 30];
    // Fase 1: Reservasi `&mut v` untuk `.push(...)` (belum aktif menulis!)
    // Fase 2: Evaluasi argumen `v.len()` sebagai `&v` yang aman!
    // Fase 3: Aktivasi `&mut v` untuk benar-benar menjalankan `push`
    v.push(v.len());
    println!("Vec setelah v.push(v.len()): {:?}", v);

    let mut peta = HashMap::new();
    peta.insert("item_0", peta.len());
    peta.insert("item_1", peta.len());
    println!("Map: {:?}", peta);
}
```

> [!NOTE]
> **Two-Phase Borrows** hanya berlaku otomatis untuk *method receiver* `&mut self` saat mengevaluasi argumen method tersebut, dan **tidak berlaku** jika kamu memisahkan variabel pinjaman `&mut` ke `let` terpisah sebelum evaluasi argumen!

---

## 2. Parameter `impl Trait` (APIT) vs Generic `<T: Trait>` & Turbofish

Sekilas dua deklarasi fungsi berikut tampak identik, padahal punya perbedaan penting bagi pemanggil (*caller*):

```rust
use std::fmt::Display;

// 1. Explicit Generic <T: Display> -> Pemanggil BOLEH memakai turbofish `::<i32>`!
fn cetak_generic<T: Display>(nilai: T) {
    println!("Generic: {}", nilai);
}

// 2. Argument-Position impl Trait (APIT) -> Pemanggil TIDAK BISA memakai turbofish!
fn cetak_apit(nilai: impl Display) {
    println!("APIT: {}", nilai);
}

fn main() {
    cetak_generic::<i32>(42); // ✅ Sah!
    cetak_apit("Halo Rust");  // ✅ Sah, tapi `cetak_apit::<&str>("...")` -> ERROR compile!
}
```

> [!TIP]
> Gunakan `impl Trait` di parameter hanya jika pemanggil **tidak akan pernah perlu menentukan tipe secara eksplisit** lewat turbofish `::<T>`. Di library publik, generic bernama `<T: Trait>` lebih fleksibel jika pengguna sewaktu-waktu butuh turbofish.

---

## 3. `std::ops::ControlFlow`: Berhenti Lebih Awal Tanpa `Err` Palsu

Ketika memakai `.try_fold()` atau menelusuri tree/rekursi, terkadang kita ingin **berhenti lebih awal karena target ketemu** — bukan karena error! Menggunakan `Result::Err(ketemu)` terasa terbalik secara makna. Untuk itulah ada **`ControlFlow<B, C>`** (`Break(B)` / `Continue(C)`):

```rust
use std::ops::ControlFlow;

fn cari_pasangan_pertama(angka: &[i32], batas: i32) -> ControlFlow<i32, i32> {
    angka.iter().try_fold(0_i32, |acc, &x| {
        let baru = acc + x;
        if baru >= batas {
            ControlFlow::Break(baru) // Berhenti di tengah iterator secara semantik!
        } else {
            ControlFlow::Continue(baru)
        }
    })
}

fn main() {
    match cari_pasangan_pertama(&[10, 25, 40, 50], 50) {
        ControlFlow::Break(nilai) => println!("Target tercapai lebih awal di: {}", nilai),
        ControlFlow::Continue(total) => println!("Habis sampai akhir, total: {}", total),
    }
}
```

---

## 4. Algoritma Slice Cepat (`partition_point`, `binary_search`, `sort_unstable`)

Untuk slice yang sudah terurut, Rust menyediakan dua alat $O(\log n)$ dan dua alat sorting cepat bawaan di `[T]`:

| Method Slice | Kompleksitas | Kegunaan |
| :--- | :---: | :--- |
| **`.binary_search(&x)`** | $O(\log n)$ | Mengembalikan `Ok(idx)` jika ketemu, atau `Err(insert_idx)` posisi sisip agar tetap terurut! |
| **`.partition_point(\|x\| pred)`** | $O(\log n)$ | Mencari **indeks batas pertama** di mana predikat menjadi `false` (*lower_bound* / *bisect*!) |
| **`.sort()`** | $O(n \log n)$ | **Stable sort** (mempertahankan urutan asli elemen bernilai sama; memakai sedikit alokasi sementara) |
| **`.sort_unstable()` / `.sort_unstable_by_key(...)`** | $O(n \log n)$ | **Lebih cepat & nol alokasi heap**, cocok untuk angka/skor saat urutan item yang sama tidak penting |

```rust
fn main() {
    let data = [10, 20, 20, 35, 50, 80];

    // 1. binary_search: Ok(idx) jika ada, Err(posisi_sisip) jika tidak ada
    println!("Cari 35 -> {:?}", data.binary_search(&35));
    println!("Cari 25 -> {:?}", data.binary_search(&25));

    // 2. partition_point: temukan indeks pertama yang `>= 20` (*lower bound*)
    let awal_20 = data.partition_point(|&x| x < 20);
    let setelah_20 = data.partition_point(|&x| x <= 20);
    println!("Elemen == 20 berada pada range {}..{}", awal_20, setelah_20);

    // 3. sort_unstable_by_key: mengurutkan tuple tanpa alokasi heap tambahan
    let mut tugas = [("C", 3), ("A", 1), ("B", 2)];
    tugas.sort_unstable_by_key(|t| t.1);
    println!("Tugas terurut cepat: {:?}", tugas);
}
```

---

<div align="center">

⬅️ [Bab 45: Jebakan Halus `T: 'static`, Temporary Scope & Iterasi](../45-jebakan-halus-static-temporary-scope-dan-iterasi/materi.md) · [📝 Kerjakan Soal Bab 46](./soal.md) · [🏠 Kembali ke Daftar Isi](../README.md)

</div>
