[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 27](./materi.md) · [➡️ Materi Bab 28](../28-binding-lintas-bahasa-docker-dan-security/materi.md)

# 📝 Soal Latihan Bab 27: Parser Combinator, Regex, Kripto & Real-Time

**Daftar Progres:**
- [ ] Soal 1 — Parser Combinator Mini `KEY=VALUE` Tanpa Crate Luar (`🟡 Menengah`)
- [ ] Soal 2 — Parser CSV Manual Baris Terstruktur (`🟢 Mudah–Menengah`)

---

## Soal 1 (`🟡 Menengah`) — Parser Combinator `KEY=VALUE` Murni Stdlib

Dengan konsep parser combinator `fn(&str) -> Option<(&str, Hasil)>`, buat fungsi `parse_kv(input: &str) -> Option<(&str, (&str, &str))>` yang mem-parse pasangan `kunci=nilai` sampai menemui spasi atau akhir string.
Contoh: `"user=budi port=8080"` -> `Some((" port=8080", ("user", "budi")))`.

<details><summary>💡 Petunjuk</summary>

1. Buat helper `take_until_char(input: &str, stop: fn(char) -> bool) -> (&str, &str)` yang memotong hingga karakter berhenti ditemukan.
2. Parse kunci hingga `'='`, pastikan ketemu `'='` lalu lewati `'='`, lalu ambil nilai hingga spasi!

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
fn ambil_selama<F: Fn(char) -> bool>(input: &str, pred: F) -> (&str, &str) {
    let batas = input
        .char_indices()
        .find(|&(_, c)| !pred(c))
        .map(|(i, _)| i)
        .unwrap_or(input.len());
    (&input[batas..], &input[..batas])
}

fn parse_kv(input: &str) -> Option<(&str, (&str, &str))> {
    let input = input.trim_start();
    let (sisa, kunci) = ambil_selama(input, |c| c != '=' && !c.is_whitespace());
    if kunci.is_empty() {
        return None;
    }
    let sisa = sisa.strip_prefix('=')?;
    let (sisa, nilai) = ambil_selama(sisa, |c| !c.is_whitespace());
    Some((sisa, (kunci, nilai)))
}

fn main() {
    let mut teks = "host=localhost port=8080 tls=true";
    while let Some((sisa, (k, v))) = parse_kv(teks) {
        println!("{k} -> {v}");
        teks = sisa;
    }
}
```
</details>

---

## Soal 2 (`🟢 Mudah–Menengah`) — Validasi Format Token Sederhana Tanpa Regex

Sebelum memasang crate `regex`, logika validasi pola tetap bisa ditulis sangat cepat dengan iterator `char`. Buat fungsi `apakah_kode_kupon_valid(kode: &str) -> bool` yang menerima format tepat 8 karakter: **3 huruf kapital ASCII + `'-'` + 4 digit angka** (misal `"RST-2026"`).

<details><summary>💡 Petunjuk</summary>

Gunakan `.split_once('-')`, cek `kiri.len() == 3 && kiri.bytes().all(|b| b.is_ascii_uppercase())` dan `kanan.len() == 4 && kanan.bytes().all(|b| b.is_ascii_digit())`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
fn apakah_kode_kupon_valid(kode: &str) -> bool {
    let Some((huruf, angka)) = kode.split_once('-') else {
        return false;
    };
    huruf.len() == 3
        && huruf.bytes().all(|b| b.is_ascii_uppercase())
        && angka.len() == 4
        && angka.bytes().all(|b| b.is_ascii_digit())
}

fn main() {
    for uji in ["RST-2026", "rst-2026", "AB-1234", "XYZ-999"] {
        println!("{uji} -> valid? {}", apakah_kode_kupon_valid(uji));
    }
}
```
</details>
