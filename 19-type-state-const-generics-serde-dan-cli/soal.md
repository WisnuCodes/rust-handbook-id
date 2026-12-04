[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 19](./materi.md)

# 📝 Soal Latihan Bab 19: Type-State (`PhantomData`) & Const Generics

**Daftar Progres:**
- [ ] Soal 1 — Type-State Pattern Mesin Pintu Terkunci/Terbuka (`🟡 Menengah–Susah`)
- [ ] Soal 2 — Penentu Ukuran Buffer Generik dengan Const Generics (`🟡 Menengah`)
- [ ] Soal 3 — Perkalian Dot Product Dua `Vektor<N>` Berukuran Sama (`🟡 Menengah–Susah`)

---

## Soal 1 (`🟡 Menengah–Susah`) — Type-State Pintu (`Terkunci` vs `Terbuka`)

Buat `struct Pintu<State>` menggunakan `PhantomData<State>` dan dua marker struct `Terkunci` dan `Terbuka`:
- `Pintu::baru()` menghasilkan `Pintu<Terkunci>`.
- Method `buka_kunci(self, pin: &str) -> Result<Pintu<Terbuka>, Pintu<Terkunci>>`: hanya berhasil jika `pin == "1234"`.
- Method `masuk(&self)` **hanya boleh tersedia** pada `Pintu<Terbuka>` (jika dicoba di `Pintu<Terkunci>`, harus error saat kompilasi!).

<details><summary>💡 Petunjuk</summary>

Buat dua blok `impl` terpisah: `impl Pintu<Terkunci>` untuk `baru` dan `buka_kunci`, serta `impl Pintu<Terbuka>` untuk `masuk` dan `kunci(self) -> Pintu<Terkunci>`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
use std::marker::PhantomData;

struct Terkunci;
struct Terbuka;

struct Pintu<State> {
    ruangan: String,
    _state: PhantomData<State>,
}

impl Pintu<Terkunci> {
    fn baru(ruangan: &str) -> Self {
        Self {
            ruangan: ruangan.to_string(),
            _state: PhantomData,
        }
    }

    fn buka_kunci(self, pin: &str) -> Result<Pintu<Terbuka>, Self> {
        if pin == "1234" {
            Ok(Pintu {
                ruangan: self.ruangan,
                _state: PhantomData,
            })
        } else {
            Err(self)
        }
    }
}

impl Pintu<Terbuka> {
    fn masuk(&self) {
        println!("Berhasil masuk ke ruangan {}!", self.ruangan);
    }

    fn kunci(self) -> Pintu<Terkunci> {
        Pintu {
            ruangan: self.ruangan,
            _state: PhantomData,
        }
    }
}

fn main() {
    let pintu = Pintu::baru("Server");
    // pintu.masuk(); // ❌ ERROR compile: tidak bisa masuk sebelum dibuka!

    let pintu = match pintu.buka_kunci("0000") {
        Ok(terbuka) => terbuka,
        Err(masih_terkunci) => {
            println!("PIN salah, coba lagi...");
            masih_terkunci.buka_kunci("1234").ok().unwrap()
        }
    };
    pintu.masuk();
    let _terkunci_lagi = pintu.kunci();
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Rata-rata Array dengan Const Generics (`<const N: usize>`)

Buat fungsi generik `fn rata_rata<const N: usize>(data: &[f64; N]) -> f64` yang menghitung rata-rata array `f64` dengan ukuran berapa pun (jika `N == 0`, kembalikan `0.0`). Uji dengan array panjang 3 dan panjang 5!

<details><summary>💡 Petunjuk</summary>

Gunakan `if N == 0 { return 0.0; }` lalu `data.iter().sum::<f64>() / N as f64`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
fn rata_rata<const N: usize>(data: &[f64; N]) -> f64 {
    if N == 0 {
        return 0.0;
    }
    data.iter().sum::<f64>() / N as f64
}

fn main() {
    let a = [10.0, 20.0, 30.0];
    let b = [5.0, 10.0, 15.0, 20.0, 25.0];
    let kosong: [f64; 0] = [];

    println!("Rata A: {:.2}", rata_rata(&a));
    println!("Rata B: {:.2}", rata_rata(&b));
    println!("Rata kosong: {:.2}", rata_rata(&kosong));
}
```
</details>

---

## Soal 3 (`🟡 Menengah–Susah`) — Dot Product Dua Array Berukuran Identik (`<const N: usize>`)

Buat fungsi `fn dot_product<const N: usize>(a: &[i32; N], b: &[i32; N]) -> i32` yang mengalikan elemen seletak lalu menjumlahkannya. Karena keduanya memakai `N` yang sama, compiler otomatis menolak jika panjang array `a` dan `b` berbeda!

<details><summary>💡 Petunjuk</summary>

Gunakan `a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
fn dot_product<const N: usize>(a: &[i32; N], b: &[i32; N]) -> i32 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

fn main() {
    let u = [1, 2, 3];
    let v = [4, 5, 6];
    println!("Dot product = {}", dot_product(&u, &v)); // 1*4 + 2*5 + 3*6 = 32
}
```
</details>
