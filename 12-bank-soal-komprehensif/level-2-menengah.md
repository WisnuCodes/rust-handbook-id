[🏠 Daftar Isi](../README.md) · [🟢 Level 1: Mudah](./level-1-mudah.md) · [🔴 Level 3: Susah](./level-3-susah.md)

# 🟡 Bank Soal Komprehensif — Level 2: Menengah

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Halaman ini adalah **lanjutan langsung dari [Bank Soal Level 1: Mudah](./level-1-mudah.md)** (merangkum inti [Bab 02](../02-ownership-borrowing-dan-struct/materi.md), [Bab 03](../03-koleksi-closure-dan-iterator/materi.md), [Bab 07](../07-string-slice-dan-manipulasi-teks/materi.md), & [Bab 09](../09-pattern-matching-lanjutan-dan-parsing/materi.md)). Setelah menyelesaikan Level 2, lanjutkan ke [Level 3: Susah](./level-3-susah.md).
>
> Kumpulan **8 soal level menengah** untuk melatih algoritma slice, iterator (`chunks`, `windows`), `HashMap`, `HashSet`, `FromStr`, dan Builder Pattern.

**Daftar Progres:**
- [ ] #1 Gabung Dua Array Terurut ($O(n+m)$)
- [ ] #2 Rata-Rata Per Potongan (`chunks` + `map`)
- [ ] #3 Pencarian Anagram (`HashMap`)
- [ ] #4 Selisih Dua Koleksi (`filter` + `HashSet`)
- [ ] #5 Kalkulator Ekspresi Mini (`enum` + `FromStr`)
- [ ] #6 Mengubah `Vec<Barang>` ke `HashMap` by ID
- [ ] #7 Deteksi Kenaikan Harga (`windows(2)`)
- [ ] #8 Builder Pattern pada `struct`

---

### 1. Gabung Dua Array Terurut (*Merge*)
Buat fungsi `gabung_terurut(a: &[i32], b: &[i32]) -> Vec<i32>` yang menggabungkan dua slice terurut menjadi satu `Vec<i32>` terurut dalam waktu $O(n + m)$ tanpa memanggil `.sort()`.

<details><summary>💡 Petunjuk</summary>

Gunakan dua indeks `i` dan `j`. Bandingkan `a[i]` dan `b[j]`, masukkan yang lebih kecil, lalu tambahkan sisa elemen yang belum habis dengan `hasil.extend_from_slice(&a[i..])` dan `&b[j..]`.

</details>
<details><summary>✅ Kunci Jawaban #1</summary>

```rust
fn gabung_terurut(a: &[i32], b: &[i32]) -> Vec<i32> {
    let mut hasil = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);

    while i < a.len() && j < b.len() {
        if a[i] <= b[j] {
            hasil.push(a[i]);
            i += 1;
        } else {
            hasil.push(b[j]);
            j += 1;
        }
    }
    hasil.extend_from_slice(&a[i..]);
    hasil.extend_from_slice(&b[j..]);
    hasil
}

fn main() {
    println!("{:?}", gabung_terurut(&[1, 4, 7], &[2, 3, 8, 9]));
}
```
</details>

---

### 2. Rata-Rata Per Kelompok (`chunks` + `map`)
Diberikan `data = [10, 20, 30, 40, 50]` dan `ukuran = 2`. Hitung rata-rata tiap potongan memakai `.chunks(ukuran)` sehingga menghasilkan `[15.0, 35.0, 50.0]`.

<details><summary>💡 Petunjuk</summary>

Di dalam `.map(|potongan| ...)`, jumlahkan elemen dengan `.iter().sum::<i32>()` lalu bagi dengan `potongan.len() as f64`.

</details>
<details><summary>✅ Kunci Jawaban #2</summary>

```rust
fn rata_per_chunk(data: &[i32], ukuran: usize) -> Vec<f64> {
    data.chunks(ukuran)
        .map(|potongan| {
            let sum: i32 = potongan.iter().sum();
            sum as f64 / potongan.len() as f64
        })
        .collect()
}

fn main() {
    println!("{:?}", rata_per_chunk(&[10, 20, 30, 40, 50], 2));
}
```
</details>

---

### 3. Pencarian Anagram dengan `HashMap`
Buat fungsi `apakah_anagram(a: &str, b: &str) -> bool` yang memeriksa apakah dua teks tersusun dari huruf yang sama persis (abaikan spasi & besar/kecil huruf).

<details><summary>💡 Petunjuk</summary>

Buat helper `peta_huruf(s: &str) -> HashMap<char, usize>` lalu cukup bandingkan `peta_huruf(a) == peta_huruf(b)`.

</details>
<details><summary>✅ Kunci Jawaban #3</summary>

```rust
use std::collections::HashMap;

fn peta_huruf(s: &str) -> HashMap<char, usize> {
    let mut map = HashMap::new();
    for c in s.chars().filter(|c| !c.is_whitespace()) {
        for lc in c.to_lowercase() {
            *map.entry(lc).or_insert(0) += 1;
        }
    }
    map
}

fn apakah_anagram(a: &str, b: &str) -> bool {
    peta_huruf(a) == peta_huruf(b)
}

fn main() {
    println!("{}", apakah_anagram("Dormitory", "Dirty room")); // true
    println!("{}", apakah_anagram("Rust", "Cargo"));           // false
}
```
</details>

---

### 4. Mencari Selisih Dua Koleksi (`filter` + `HashSet`)
Buat fungsi `selisih(a: &[i32], b: &[i32]) -> Vec<i32>` yang mengembalikan semua elemen di `a` yang **tidak ada** di `b` sambil mempertahankan urutan `a`.

<details><summary>💡 Petunjuk</summary>

Ubah `b` menjadi `HashSet<i32>` terlebih dahulu agar pengecekan `!set_b.contains(x)` berjalan dalam $O(1)$.

</details>
<details><summary>✅ Kunci Jawaban #4</summary>

```rust
use std::collections::HashSet;

fn selisih(a: &[i32], b: &[i32]) -> Vec<i32> {
    let set_b: HashSet<i32> = b.iter().copied().collect();
    a.iter().copied().filter(|x| !set_b.contains(x)).collect()
}

fn main() {
    println!("{:?}", selisih(&[1, 2, 3, 4, 5], &[2, 4])); // [1, 3, 5]
}
```
</details>

---

### 5. Kalkulator Ekspresi Mini (`enum Operasi` + `FromStr`)
Buat `enum Operasi { Tambah(f64, f64), Kurang(f64, f64), Kali(f64, f64), Bagi(f64, f64) }` yang bisa di-parse dari string `"10 + 5"` memakai `FromStr`, lalu punya method `hitung(&self) -> Result<f64, &'static str>`.

<details><summary>💡 Petunjuk</summary>

Gunakan slice pattern `let [a_str, op, b_str] = parts.as_slice() else { ... };` di dalam `from_str`, dan tangani pembagian dengan nol di `hitung` menggunakan match guard `if b == 0.0`.

</details>
<details><summary>✅ Kunci Jawaban #5</summary>

```rust
use std::str::FromStr;

enum Operasi {
    Tambah(f64, f64),
    Kurang(f64, f64),
    Kali(f64, f64),
    Bagi(f64, f64),
}

impl FromStr for Operasi {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split_whitespace().collect();
        let [a_str, op, b_str] = parts.as_slice() else {
            return Err(String::from("Format harus: <angka> <op> <angka>"));
        };
        let a: f64 = a_str.parse().map_err(|_| "Angka pertama tidak valid")?;
        let b: f64 = b_str.parse().map_err(|_| "Angka kedua tidak valid")?;

        match *op {
            "+" => Ok(Operasi::Tambah(a, b)),
            "-" => Ok(Operasi::Kurang(a, b)),
            "*" => Ok(Operasi::Kali(a, b)),
            "/" => Ok(Operasi::Bagi(a, b)),
            _ => Err(format!("Operator tidak dikenal: {op}")),
        }
    }
}

impl Operasi {
    fn hitung(&self) -> Result<f64, &'static str> {
        match *self {
            Operasi::Tambah(a, b) => Ok(a + b),
            Operasi::Kurang(a, b) => Ok(a - b),
            Operasi::Kali(a, b) => Ok(a * b),
            Operasi::Bagi(_, b) if b == 0.0 => Err("Pembagian dengan nol!"),
            Operasi::Bagi(a, b) => Ok(a / b),
        }
    }
}

fn main() {
    for expr in ["12.5 * 4", "10 / 0", "abc + 1"] {
        let res = expr.parse::<Operasi>().and_then(|op| op.hitung().map_err(|e| e.to_string()));
        println!("{expr} => {:?}", res);
    }
}
```
</details>

---

### 6. Mengubah `Vec<T>` menjadi `HashMap<K, T>` berdasarkan ID
Diberikan `Vec<Barang>` (`id: u32, nama: String`), ubah menjadi `HashMap<u32, Barang>` dalam satu rantai iterator.

<details><summary>💡 Petunjuk</summary>

Map tiap elemen menjadi tuple `(b.id, b)` lalu panggil `.collect()`.

</details>
<details><summary>✅ Kunci Jawaban #6</summary>

```rust
use std::collections::HashMap;

#[derive(Debug)]
struct Barang { id: u32, nama: String }

fn main() {
    let list = vec![
        Barang { id: 101, nama: "Keyboard".into() },
        Barang { id: 102, nama: "Mouse".into() },
    ];
    let by_id: HashMap<u32, Barang> = list.into_iter().map(|b| (b.id, b)).collect();
    println!("{:?}", by_id.get(&102));
}
```
</details>

---

### 7. Deteksi Perubahan Naik/Turun dengan `.windows(2)`
Diberikan harga saham harian `[100, 105, 102, 110, 115, 108]`. Hitung berapa kali harga **naik** dibandingkan hari sebelumnya menggunakan `.windows(2)`.

<details><summary>💡 Petunjuk</summary>

Setiap jendela `w` berisi 2 elemen bersebelahan `[kemarin, hari_ini]`, jadi cukup saring `.filter(|w| w[1] > w[0]).count()`.

</details>
<details><summary>✅ Kunci Jawaban #7</summary>

```rust
fn main() {
    let harga = [100, 105, 102, 110, 115, 108];
    let kali_naik = harga.windows(2).filter(|w| w[1] > w[0]).count();
    println!("Jumlah hari naik: {kali_naik}"); // 3
}
```
</details>

---

### 8. Builder Pattern Sederhana pada Struct
Buat `struct PermintaanHttp { url: String, method: String, timeout_ms: u64 }` yang mendukung method chaining:
`PermintaanHttp::baru("https://api.contoh.com").method("POST").timeout(3000)`.

<details><summary>💡 Petunjuk</summary>

Setiap setter menerima `mut self` (mengambil ownership sementara, memodifikasi, lalu mengembalikan `Self`).

</details>
<details><summary>✅ Kunci Jawaban #8</summary>

```rust
#[derive(Debug)]
struct PermintaanHttp {
    url: String,
    method: String,
    timeout_ms: u64,
}

impl PermintaanHttp {
    fn baru(url: &str) -> Self {
        Self { url: url.to_string(), method: String::from("GET"), timeout_ms: 5000 }
    }

    fn method(mut self, m: &str) -> Self {
        self.method = m.to_string();
        self
    }

    fn timeout(mut self, ms: u64) -> Self {
        self.timeout_ms = ms;
        self
    }
}

fn main() {
    let req = PermintaanHttp::baru("https://api.contoh.com")
        .method("POST")
        .timeout(3000);
    println!("{:?}", req);
}
```
</details>

---

<div align="center">

⬅️ [🟢 Bank Soal Level 1: Mudah](./level-1-mudah.md) · ➡️ [🔴 Bank Soal Level 3: Susah](./level-3-susah.md)

</div>
