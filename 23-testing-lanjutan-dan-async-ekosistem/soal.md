[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 23](./materi.md) · [➡️ Materi Bab 24](../24-proc-macro-build-script-no-std-dan-wasm/materi.md)

# 📝 Soal Latihan Bab 23: Testing Lanjutan & Async Ekosistem

**Daftar Progres:**
- [ ] Soal 1 — Dependency Injection & Mock Jam Sistem (`🟡 Menengah`)
- [ ] Soal 2 — Menguji Kegagalan & Sukses Repository Palsu (`🟡 Menengah–Susah`)

---

## Soal 1 (`🟡 Menengah`) — Mock Penyedia Waktu untuk Menguji Diskon Akhir Pekan

Memanggil `SystemTime::now()` secara langsung membuat unit test sulit memprediksi hasilnya (karena hari berubah tiap waktu!).
1. Buat trait `PenyediaHari` dengan method `fn apakah_akhir_pekan(&self) -> bool;`.
2. Buat fungsi `harga_tiket<P: PenyediaHari>(jam: &P, harga_normal: u64) -> u64` yang memberi diskon 25% jika akhir pekan.
3. Buat `MockHari { akhir_pekan: bool }` dan tulis unit test `#[cfg(test)]` untuk kedua skenario (`true` dan `false`).

<details><summary>💡 Petunjuk</summary>

Diskon 25% untuk `u64` bisa dihitung rapi dengan `(harga_normal * 75) / 100`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
trait PenyediaHari {
    fn apakah_akhir_pekan(&self) -> bool;
}

fn harga_tiket<P: PenyediaHari>(hari: &P, harga_normal: u64) -> u64 {
    if hari.apakah_akhir_pekan() {
        (harga_normal * 75) / 100
    } else {
        harga_normal
    }
}

struct MockHari {
    akhir_pekan: bool,
}

impl PenyediaHari for MockHari {
    fn apakah_akhir_pekan(&self) -> bool {
        self.akhir_pekan
    }
}

fn main() {
    let weekend = MockHari { akhir_pekan: true };
    let weekday = MockHari { akhir_pekan: false };
    println!("Weekend: Rp{}, Weekday: Rp{}", harga_tiket(&weekend, 100_000), harga_tiket(&weekday, 100_000));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tes_diskon_weekend() {
        let m = MockHari { akhir_pekan: true };
        assert_eq!(harga_tiket(&m, 100_000), 75_000);
    }

    #[test]
    fn tes_harga_normal_weekday() {
        let m = MockHari { akhir_pekan: false };
        assert_eq!(harga_tiket(&m, 100_000), 100_000);
    }
}
```
</details>

---

## Soal 2 (`🟡 Menengah–Susah`) — Mock Repository Database In-Memory

Buat trait `UserRepo` dengan method `cari_email(&self, id: u32) -> Option<String>`.
1. Buat fungsi `sapa_user(repo: &dyn UserRepo, id: u32) -> Result<String, &'static str>` yang mengembalikan `Ok(format!("Halo, {email}"))` jika ada, atau `Err("User tidak ditemukan")`.
2. Buat `FakeRepo(HashMap<u32, String>)` di dalam unit test untuk menguji kasus ditemukan dan kasus tidak ditemukan.

<details><summary>💡 Petunjuk</summary>

Dengan menerima `&dyn UserRepo`, fungsi `sapa_user` bisa menerima implementasi repo mana saja tanpa parameter generik.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::collections::HashMap;

trait UserRepo {
    fn cari_email(&self, id: u32) -> Option<String>;
}

fn sapa_user(repo: &dyn UserRepo, id: u32) -> Result<String, &'static str> {
    match repo.cari_email(id) {
        Some(email) => Ok(format!("Halo, {email}")),
        None => Err("User tidak ditemukan"),
    }
}

struct FakeRepo(HashMap<u32, String>);

impl UserRepo for FakeRepo {
    fn cari_email(&self, id: u32) -> Option<String> {
        self.0.get(&id).cloned()
    }
}

fn main() {
    let repo = FakeRepo(HashMap::from([(1, String::from("budi@mail.id"))]));
    println!("{:?}", sapa_user(&repo, 1));
    println!("{:?}", sapa_user(&repo, 99));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tes_user_ada_dan_hilang() {
        let repo = FakeRepo(HashMap::from([(10, String::from("citra@mail.id"))]));
        assert_eq!(sapa_user(&repo, 10), Ok(String::from("Halo, citra@mail.id")));
        assert_eq!(sapa_user(&repo, 99), Err("User tidak ditemukan"));
    }
}
```
</details>
