[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 05](./materi.md) · [➡️ Bab 06: Proyek Mini](../06-proyek-mini-dan-tantangan/tantangan-akhir.md)

# 📝 Soal Latihan Bab 05: Lifetimes, Smart Pointers, dan Concurrency

**Daftar Progres:**
- [ ] Soal 1 — Lifetime pada Struct `PembacaTeks` (`🟡 Menengah–Susah`)
- [ ] Soal 2 — Linked List Sederhana dengan `Box<T>` (`🔴 Susah`)
- [ ] Soal 3 — Penghitung Kata Paralel dengan Channel (`🔴 Susah`)
- [ ] Soal 4 — Log Bersama Multi-Thread dengan `Arc<Mutex<...>>` (`🔴 Susah`)

---

## Soal 1 (`🟡 Menengah–Susah`) — Lifetime pada Struct `PembacaTeks`

Buat `struct PembacaTeks<'a> { isi: &'a str }` dengan method:
1. `baru(isi: &'a str) -> Self`
2. `baris_pertama(&self) -> &'a str`
3. `cari_kata(&self, target: &str) -> Option<&'a str>` (mengembalikan baris pertama yang mengandung `target`).

<details>
<summary>💡 Petunjuk (Hint)</summary>

Perhatikan bahwa parameter `target: &str` tidak perlu memakai `'a` karena hasil kembalian `Option<&'a str>` berasal dari `self.isi`, bukan dari `target`. Gunakan `self.isi.lines()`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
struct PembacaTeks<'a> {
    isi: &'a str,
}

impl<'a> PembacaTeks<'a> {
    fn baru(isi: &'a str) -> Self {
        Self { isi }
    }

    fn baris_pertama(&self) -> &'a str {
        self.isi.lines().next().unwrap_or("")
    }

    fn cari_kata(&self, target: &str) -> Option<&'a str> {
        self.isi.lines().find(|baris| baris.contains(target))
    }
}

fn main() {
    let artikel = String::from("Baris satu: halo\nBaris dua: belajar rust\nBaris tiga: selesai");
    let pembaca = PembacaTeks::baru(&artikel);

    println!("Pertama: {}", pembaca.baris_pertama());
    println!("Ketemu 'rust': {:?}", pembaca.cari_kata("rust"));
}
```

</details>

---

## Soal 2 (`🔴 Susah`) — Linked List Sederhana dengan `Box<T>`

Buat `enum Daftar { Node(i32, Box<Daftar>), Kosong }`, lalu implementasikan method rekursif `panjang(&self) -> usize` dan `jumlah(&self) -> i32`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Pada `match self`, tangani kasus `Daftar::Node(nilai, berikut)` dengan memanggil `berikut.panjang()` / `berikut.jumlah()`, dan kasus `Daftar::Kosong => 0`.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
enum Daftar {
    Node(i32, Box<Daftar>),
    Kosong,
}

impl Daftar {
    fn panjang(&self) -> usize {
        match self {
            Daftar::Node(_, berikut) => 1 + berikut.panjang(),
            Daftar::Kosong => 0,
        }
    }

    fn jumlah(&self) -> i32 {
        match self {
            Daftar::Node(nilai, berikut) => nilai + berikut.jumlah(),
            Daftar::Kosong => 0,
        }
    }
}

fn main() {
    use Daftar::{Kosong, Node};
    let list = Node(10, Box::new(Node(20, Box::new(Node(30, Box::new(Kosong))))));
    println!("Panjang: {}, Jumlah: {}", list.panjang(), list.jumlah()); // 3, 60
}
```
**Bedah Kode:** Tanpa `Box<Daftar>`, compiler menolak `enum Daftar` karena ukuran memorinya akan tak terbatas (*infinite size*). `Box` memastikan ukuran pointer tetap dan data sisanya diletakkan di Heap.

</details>

---

## Soal 3 (`🔴 Susah`) — Penghitung Kata Paralel dengan `thread` & `mpsc::channel`

Diberikan 4 kalimat dalam `Vec<String>`. Jalankan 1 thread per kalimat untuk menghitung jumlah kata, kirim `(index, jumlah_kata)` lewat `mpsc::channel`, lalu jumlahkan seluruhnya di `main()`.

<details>
<summary>💡 Petunjuk (Hint)</summary>

Lakukan `let tx_clone = tx.clone();` sebelum `thread::spawn(move || ...)`, dan jangan lupa memanggil `drop(tx);` setelah loop `spawn` selesai agar loop `for (idx, jml) in rx` tahu kapan seluruh pengirim selesai!

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let kalimat_list = vec![
        String::from("Rust sangat cepat dan aman"),
        String::from("Belajar ownership butuh latihan"),
        String::from("Iterator di rust sangat cepat"),
        String::from("Semangat"),
    ];

    let (tx, rx) = mpsc::channel();
    let total_tugas = kalimat_list.len();

    for (idx, kalimat) in kalimat_list.into_iter().enumerate() {
        let tx_clone = tx.clone();
        thread::spawn(move || {
            let jml = kalimat.split_whitespace().count();
            tx_clone.send((idx, jml)).unwrap();
        });
    }
    drop(tx); // Tutup pengirim asli agar `rx` berhenti setelah semua clone selesai

    let mut total_kata = 0;
    for (idx, jml) in rx {
        println!("Kalimat #{idx} memiliki {jml} kata");
        total_kata += jml;
    }

    println!("Total dari {total_tugas} kalimat: {total_kata} kata");
}
```

</details>

---

## Soal 4 (`🔴 Susah`) — Log Bersama Multi-Thread dengan `Arc<Mutex<Vec<String>>>`

Simulasikan 4 *worker thread* paralel yang masing-masing menulis 3 pesan log ke dalam 1 `Vec<String>` bersama yang dibungkus `Arc<Mutex<Vec<String>>>`. Setelah semua thread selesai, cetak total log (harus tepat `12` baris).

<details>
<summary>💡 Petunjuk (Hint)</summary>

Kunci mutex dengan `let mut guard = log_ref.lock().unwrap();` di dalam loop langkah, lalu push pesan. Simpan semua `JoinHandle` ke `Vec` dan panggil `.join().unwrap()` di akhir.

</details>

<details>
<summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let log_bersama = Arc::new(Mutex::new(Vec::<String>::new()));
    let mut handles = Vec::new();

    for worker_id in 1..=4 {
        let log_ref = Arc::clone(&log_bersama);
        let handle = thread::spawn(move || {
            for step in 1..=3 {
                let pesan = format!("Worker {worker_id} - Langkah {step}");
                let mut guard = log_ref.lock().unwrap();
                guard.push(pesan);
            }
        });
        handles.push(handle);
    }

    for h in handles {
        h.join().unwrap();
    }

    let hasil_akhir = log_bersama.lock().unwrap();
    println!("Total log: {}", hasil_akhir.len());
    for baris in hasil_akhir.iter() {
        println!("- {baris}");
    }
}
```

</details>

---

<div align="center">

⬅️ [Materi Bab 05](./materi.md) · ➡️ [Bab 06: Proyek Mini & Tantangan Akhir](../06-proyek-mini-dan-tantangan/tantangan-akhir.md)

</div>
