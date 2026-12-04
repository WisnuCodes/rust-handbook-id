[🏠 Daftar Isi](../README.md) · [⬅️ Bab 05](../05-lanjutan-lifetime-smart-pointer-async/materi.md) · [➡️ Bab 07: String & Teks](../07-string-slice-dan-manipulasi-teks/materi.md)

# 🏆 Bab 06: Proyek Mini & Tantangan Akhir

> [!NOTE]
> **🔗 Posisi & Keterhubungan Materi:**  
> Halaman ini adalah **pos uji coba pertama setelah menuntaskan [Bab 01](../01-dasar-dan-sintaks/materi.md) hingga [Bab 05](../05-lanjutan-lifetime-smart-pointer-async/materi.md)**. Sebelum melangkah ke pendalaman string, operator, pattern matching, dan tooling proyek di [Bab 07](../07-string-slice-dan-manipulasi-teks/materi.md)–[Bab 11](../11-cargo-crates-macro-dan-ekosistem/materi.md), gabungkan seluruh ilmu inti tersebut ke dalam 3 proyek mini nyata di bawah ini.
>
> Setelah memahami konsep dasar hingga tingkat lanjut, gabungkan seluruh kemampuanmu (**Struct, Enum, Ownership, Iterator, Result, Generics, Trait, dan Collections**) dalam 3 proyek mini bertingkat berikut.

**Daftar Progres:**
- [ ] Proyek Mini 1 — Query Engine Data Pegawai (`🟡 Menengah`)
- [ ] Proyek Mini 2 — Parser Log Server & Ringkasan Error (`🟡 Menengah–Susah`)
- [ ] Proyek Mini 3 — In-Memory FIFO Cache Generik (`🔴 Susah`)

---

## Proyek Mini 1 (`🟡 Menengah`) — Query Engine Data Pegawai

**Tujuan:** Membuat sekumpulan fungsi query pada daftar pegawai menggunakan Iterator tanpa mengubah data asli.

### Spesifikasi
```rust
#[derive(Debug, Clone)]
struct Pegawai {
    id: u32,
    nama: String,
    divisi: String,
    gaji: u64,
    tahun_masuk: u16,
}
```
Buat `struct DirektoriPegawai { daftar: Vec<Pegawai> }` dengan method:
1. `cari_by_id(&self, id: u32) -> Option<&Pegawai>`
2. `filter_divisi(&self, divisi: &str) -> Vec<&Pegawai>` (*case-insensitive*)
3. `rata_rata_gaji_divisi(&self, divisi: &str) -> Option<f64>` (`None` jika divisi kosong)
4. `pegawai_terlama(&self) -> Option<&Pegawai>` (`tahun_masuk` terkecil)
5. `kelompokkan_per_divisi(&self) -> HashMap<String, Vec<&Pegawai>>`
6. `top_n_gaji_tertinggi(&self, n: usize) -> Vec<&Pegawai>`

<details>
<summary>✅ Solusi Referensi Proyek Mini 1</summary>

```rust
use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Pegawai {
    id: u32,
    nama: String,
    divisi: String,
    gaji: u64,
    tahun_masuk: u16,
}

struct DirektoriPegawai {
    daftar: Vec<Pegawai>,
}

impl DirektoriPegawai {
    fn cari_by_id(&self, id: u32) -> Option<&Pegawai> {
        self.daftar.iter().find(|p| p.id == id)
    }

    fn filter_divisi(&self, divisi: &str) -> Vec<&Pegawai> {
        self.daftar
            .iter()
            .filter(|p| p.divisi.eq_ignore_ascii_case(divisi))
            .collect()
    }

    fn rata_rata_gaji_divisi(&self, divisi: &str) -> Option<f64> {
        let anggota = self.filter_divisi(divisi);
        if anggota.is_empty() {
            return None;
        }
        let total: u64 = anggota.iter().map(|p| p.gaji).sum();
        Some(total as f64 / anggota.len() as f64)
    }

    fn pegawai_terlama(&self) -> Option<&Pegawai> {
        self.daftar.iter().min_by_key(|p| p.tahun_masuk)
    }

    fn kelompokkan_per_divisi(&self) -> HashMap<String, Vec<&Pegawai>> {
        let mut map: HashMap<String, Vec<&Pegawai>> = HashMap::new();
        for p in &self.daftar {
            map.entry(p.divisi.clone()).or_default().push(p);
        }
        map
    }

    fn top_n_gaji_tertinggi(&self, n: usize) -> Vec<&Pegawai> {
        let mut salinan: Vec<&Pegawai> = self.daftar.iter().collect();
        salinan.sort_by(|a, b| b.gaji.cmp(&a.gaji));
        salinan.into_iter().take(n).collect()
    }
}

fn main() {
    let dir = DirektoriPegawai {
        daftar: vec![
            Pegawai { id: 1, nama: "Andi".into(), divisi: "Engineering".into(), gaji: 15_000_000, tahun_masuk: 2020 },
            Pegawai { id: 2, nama: "Budi".into(), divisi: "Design".into(), gaji: 11_000_000, tahun_masuk: 2022 },
            Pegawai { id: 3, nama: "Citra".into(), divisi: "Engineering".into(), gaji: 18_000_000, tahun_masuk: 2019 },
            Pegawai { id: 4, nama: "Dewi".into(), divisi: "Marketing".into(), gaji: 10_000_000, tahun_masuk: 2023 },
        ],
    };

    println!("Cari ID 3: {:?}", dir.cari_by_id(3));
    println!("Rata-rata Engineering: {:?}", dir.rata_rata_gaji_divisi("Engineering"));
    println!("Pegawai terlama: {:?}", dir.pegawai_terlama());
    println!("Top 2 gaji: {:?}", dir.top_n_gaji_tertinggi(2));
}
```

</details>

---

## Proyek Mini 2 (`🟡 Menengah–Susah`) — Parser Log Server & Ringkasan Error

**Tujuan:** Melatih `enum`, `Result`, `FromStr`, `split`, `filter_map`, dan `HashMap`.

### Spesifikasi
Diberikan string log multi-baris berformat `"[LEVEL] YYYY-MM-DD | endpoint | status_code | pesan"`:
```text
[INFO] 2026-12-01 | /api/login | 200 | Berhasil login
[ERROR] 2026-12-01 | /api/orders | 500 | Database timeout
[WARN] 2026-12-01 | /api/login | 429 | Rate limit tercapai
BARIS_RUSAK_TANPA_FORMAT
[ERROR] 2026-12-01 | /api/orders | 502 | Bad gateway
[ERROR] 2026-12-01 | /api/users | 404 | User tidak ditemukan
```
Buat parser yang:
1. Mem-parse setiap baris menjadi `Result<EntriLog, String>` (baris rusak tidak menyebabkan `panic!`).
2. Menghitung jumlah log per level (`Info`, `Warn`, `Error`).
3. Menemukan **endpoint yang paling sering menghasilkan ERROR**.

<details>
<summary>✅ Solusi Referensi Proyek Mini 2</summary>

```rust
use std::collections::HashMap;
use std::str::FromStr;

#[derive(Debug, Eq, PartialEq, Hash)]
enum Level {
    Info,
    Warn,
    Error,
}

#[derive(Debug)]
struct EntriLog {
    level: Level,
    endpoint: String,
    status: u16,
    pesan: String,
}

impl FromStr for EntriLog {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bagian: Vec<&str> = s.split('|').map(|p| p.trim()).collect();
        if bagian.len() != 4 {
            return Err(format!("Format kolom tidak sesuai: {s}"));
        }

        let level = if bagian[0].starts_with("[INFO]") {
            Level::Info
        } else if bagian[0].starts_with("[WARN]") {
            Level::Warn
        } else if bagian[0].starts_with("[ERROR]") {
            Level::Error
        } else {
            return Err(format!("Level tidak dikenal: {}", bagian[0]));
        };

        let status: u16 = bagian[2]
            .parse()
            .map_err(|_| format!("Status code invalid: {}", bagian[2]))?;

        Ok(EntriLog {
            level,
            endpoint: bagian[1].to_string(),
            status,
            pesan: bagian[3].to_string(),
        })
    }
}

fn main() {
    let raw_log = "\
[INFO] 2026-12-01 | /api/login | 200 | Berhasil login
[ERROR] 2026-12-01 | /api/orders | 500 | Database timeout
[WARN] 2026-12-01 | /api/login | 429 | Rate limit tercapai
BARIS_RUSAK_TANPA_FORMAT
[ERROR] 2026-12-01 | /api/orders | 502 | Bad gateway
[ERROR] 2026-12-01 | /api/users | 404 | User tidak ditemukan";

    let entri_valid: Vec<EntriLog> = raw_log
        .lines()
        .filter_map(|baris| baris.parse::<EntriLog>().ok())
        .collect();

    let mut per_level: HashMap<&Level, usize> = HashMap::new();
    let mut error_per_endpoint: HashMap<&str, usize> = HashMap::new();

    for e in &entri_valid {
        *per_level.entry(&e.level).or_insert(0) += 1;
        if e.level == Level::Error {
            *error_per_endpoint.entry(e.endpoint.as_str()).or_insert(0) += 1;
        }
    }

    let endpoint_terburuk = error_per_endpoint.iter().max_by_key(|&(_, count)| count);
    println!("Statistik level: {:?}", per_level);
    println!("Endpoint error terbanyak: {:?}", endpoint_terburuk);
}
```

</details>

---

## Proyek Mini 3 (`🔴 Susah`) — In-Memory FIFO Cache Generik

**Tujuan:** Menggabungkan Generics `<K, V>`, Trait bounds (`Eq + Hash + Clone`), `HashMap`, dan `VecDeque`.

### Spesifikasi
Buat `struct SimpleCache<K, V>` dengan batas `kapasitas: usize`:
1. `baru(kapasitas: usize) -> Self`
2. `set(&mut self, key: K, value: V)` — jika `key` sudah ada, perbarui nilainya; jika `key` baru dan cache penuh, hapus key yang **paling lama dimasukkan** (*FIFO*), lalu masukkan yang baru.
3. `get(&self, key: &K) -> Option<&V>`
4. `remove(&mut self, key: &K) -> Option<V>`
5. `len(&self) -> usize`

<details>
<summary>✅ Solusi Referensi Proyek Mini 3</summary>

```rust
use std::collections::{HashMap, VecDeque};
use std::hash::Hash;

struct SimpleCache<K, V> {
    kapasitas: usize,
    data: HashMap<K, V>,
    antrean: VecDeque<K>,
}

impl<K, V> SimpleCache<K, V>
where
    K: Eq + Hash + Clone,
{
    fn baru(kapasitas: usize) -> Self {
        Self {
            kapasitas,
            data: HashMap::with_capacity(kapasitas),
            antrean: VecDeque::with_capacity(kapasitas),
        }
    }

    fn set(&mut self, key: K, value: V) {
        if self.kapasitas == 0 {
            return;
        }
        if self.data.contains_key(&key) {
            self.data.insert(key, value);
            return;
        }
        if self.data.len() >= self.kapasitas {
            if let Some(terlama) = self.antrean.pop_front() {
                self.data.remove(&terlama);
            }
        }
        self.antrean.push_back(key.clone());
        self.data.insert(key, value);
    }

    fn get(&self, key: &K) -> Option<&V> {
        self.data.get(key)
    }

    fn remove(&mut self, key: &K) -> Option<V> {
        if let Some(val) = self.data.remove(key) {
            self.antrean.retain(|k| k != key);
            Some(val)
        } else {
            None
        }
    }

    fn len(&self) -> usize {
        self.data.len()
    }
}

fn main() {
    let mut cache = SimpleCache::baru(2);
    cache.set("a", 1);
    cache.set("b", 2);
    cache.set("c", 3); // "a" otomatis terhapus karena FIFO kapasitas 2

    println!("a: {:?}, b: {:?}, c: {:?}, len: {}", cache.get(&"a"), cache.get(&"b"), cache.get(&"c"), cache.len());
}
```

</details>

---

<div align="center">

⬅️ [Bab 05: Lifetime & Concurrency](../05-lanjutan-lifetime-smart-pointer-async/materi.md) · ➡️ [Bab 07: Manipulasi String & Teks](../07-string-slice-dan-manipulasi-teks/materi.md)

</div>
