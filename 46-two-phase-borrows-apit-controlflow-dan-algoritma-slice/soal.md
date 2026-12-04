[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 46](./materi.md)

# 📝 Soal Latihan Bab 46: *Two-Phase Borrows*, APIT, `ControlFlow`, & Algoritma Slice

**Daftar Progres:**
- [ ] Soal 1 — Memanfaatkan *Two-Phase Borrows* untuk Indeks Berantai pada `Vec` (`🟢 Mudah`)
- [ ] Soal 2 — Mengubah APIT `impl Trait` Menjadi Generic Turbofish-Friendly (`🟢 Mudah`)
- [ ] Soal 3 — Berhenti di Tengah Iterator Menggunakan `ControlFlow` + `.try_for_each()` (`🟡 Menengah`)
- [ ] Soal 4 — Menghitung Banyak Elemen dalam Rentang `[min..=max]` dalam $O(\log n)$ via `partition_point` (`🟡 Menengah`)
- [ ] Soal 5 — Menjaga Urutan Terurut saat Sisip Memakai `.binary_search()` (`🟢 Mudah–Menengah`)

---

## Soal 1 (`🟢 Mudah`) — *Two-Phase Borrows* pada `Vec::push`

Buat `let mut log = vec![0_usize];`. Jalankan loop 3 kali yang memanggil `log.push(log.len() * 10);` di satu baris (*two-phase borrow*), lalu buktikan isi akhir `log` adalah `[0, 10, 20, 30]`.

<details><summary>💡 Petunjuk</summary>

`log.push(...)` mereservasi `&mut log`, mengevaluasi argumen `log.len() * 10` secara aman, lalu menjalankan mutasi `push`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
fn main() {
    let mut log = vec![0_usize];
    for _ in 0..3 {
        log.push(log.len() * 10);
    }
    println!("Isi log: {:?}", log);
    assert_eq!(log, vec![0, 10, 20, 30]);
}
```
</details>

---

## Soal 2 (`🟢 Mudah`) — Mengaktifkan Dukungan Turbofish `::<T>`

Fungsi `fn ubah_ke_string(x: impl std::fmt::Display) -> String { x.to_string() }` tidak bisa dipanggil sebagai `ubah_ke_string::<u64>(10)`. Ubahlah signature fungsi tersebut menjadi `<T: std::fmt::Display>` sehingga `ubah_ke_string::<u64>(10)` berhasil dikompilasi!

<details><summary>💡 Petunjuk</summary>

Ganti `x: impl Display` dengan generic bernama `<T: std::fmt::Display>(x: T)`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
fn ubah_ke_string<T: std::fmt::Display>(x: T) -> String {
    x.to_string()
}

fn main() {
    let hasil = ubah_ke_string::<u64>(10);
    println!("Hasil turbofish: {}", hasil);
    assert_eq!(hasil, "10");
}
```
</details>

---

## Soal 3 (`🟡 Menengah`) — Pencarian Berhenti Cepat Menggunakan `ControlFlow` + `.try_for_each()`

Gunakan `.iter().try_for_each(...)` dengan `std::ops::ControlFlow<usize, ()>` untuk mencari **indeks pertama** dari angka negatif di slice `&[i32]`. Kembalikan `Option<usize>` (mengembalikan `Some(idx)` begitu ketemu tanpa melanjutkan sisa slice!).

<details><summary>💡 Petunjuk</summary>

Panggil `data.iter().enumerate().try_for_each(|(i, &v)| if v < 0 { ControlFlow::Break(i) } else { ControlFlow::Continue(()) })` lalu cocokkan hasilnya dengan `.break_value()`!

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
use std::ops::ControlFlow;

fn cari_negatif_pertama(data: &[i32]) -> Option<usize> {
    data.iter()
        .enumerate()
        .try_for_each(|(i, &v)| {
            if v < 0 {
                ControlFlow::Break(i)
            } else {
                ControlFlow::Continue(())
            }
        })
        .break_value()
}

fn main() {
    let angka = [5, 12, -3, 9, -8];
    assert_eq!(cari_negatif_pertama(&angka), Some(2));
    assert_eq!(cari_negatif_pertama(&[1, 2, 3]), None);
    println!("Indeks negatif pertama: {:?}", cari_negatif_pertama(&angka));
}
```
</details>

---

## Soal 4 (`🟡 Menengah`) — Menghitung Elemen dalam Rentang `[bawah..=atas]` dalam $O(\log n)$

Diberikan slice terurut `let data = [2, 5, 8, 12, 15, 18, 25, 30];`. Buat fungsi `fn hitung_rentang(terurut: &[i32], bawah: i32, atas: i32) -> usize` hanya menggunakan dua panggilan `.partition_point(...)` tanpa loop linear!

<details><summary>💡 Petunjuk</summary>

- `mulai = terurut.partition_point(|&x| x < bawah)` (indeks pertama `>= bawah`)
- `akhir = terurut.partition_point(|&x| x <= atas)` (indeks pertama `> atas`)
- Banyak elemen = `akhir.saturating_sub(mulai)`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
fn hitung_rentang(terurut: &[i32], bawah: i32, atas: i32) -> usize {
    if bawah > atas {
        return 0;
    }
    let mulai = terurut.partition_point(|&x| x < bawah);
    let akhir = terurut.partition_point(|&x| x <= atas);
    akhir.saturating_sub(mulai)
}

fn main() {
    let data = [2, 5, 8, 12, 15, 18, 25, 30];
    let jumlah = hitung_rentang(&data, 8, 20); // 8, 12, 15, 18 -> 4 elemen
    println!("Jumlah elemen antara 8..=20: {}", jumlah);
    assert_eq!(jumlah, 4);
}
```
</details>

---

## Soal 5 (`🟢 Mudah–Menengah`) — Menyisipkan Elemen Agar `Vec` Tetap Terurut via `binary_search`

Buat fungsi `fn sisip_terurut(vec: &mut Vec<i32>, nilai: i32)` menggunakan `match vec.binary_search(&nilai)`:
- Jika `Ok(_)` (sudah ada), jangan duplikasi.
- Jika `Err(pos)`, panggil `vec.insert(pos, nilai)`.

<details><summary>💡 Petunjuk</summary>

`if let Err(pos) = vec.binary_search(&nilai) { vec.insert(pos, nilai); }`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

```rust
fn sisip_terurut(vec: &mut Vec<i32>, nilai: i32) {
    if let Err(pos) = vec.binary_search(&nilai) {
        vec.insert(pos, nilai);
    }
}

fn main() {
    let mut angka = vec![10, 30, 50];
    sisip_terurut(&mut angka, 20);
    sisip_terurut(&mut angka, 30); // Tidak terduplikasi
    sisip_terurut(&mut angka, 5);
    println!("Tetap terurut unik: {:?}", angka);
    assert_eq!(angka, vec![5, 10, 20, 30, 50]);
}
```
</details>

---

<div align="center">

⬅️ [Kembali ke Materi Bab 46](./materi.md) · [🏠 Daftar Isi](../README.md)

</div>
