[🏠 Daftar Isi](../README.md) · [📘 Baca Materi Bab 29](./materi.md)

# 📝 Soal Latihan Bab 29: DST (`?Sized`), Async Trait, `macro_rules!` Lanjutan, & Fitur `std`

**Daftar Progres:**
- [ ] Soal 1 — Fungsi Generik `?Sized` & Penghematan Memori `Box<str>` (`🟢 Mudah–Menengah`)
- [ ] Soal 2 — `macro_rules!` TT Muncher dengan Aturan `@internal` (`🟡 Menengah`)
- [ ] Soal 3 — Event Bus Sederhana dengan `std::any::Any` (`🟡 Menengah`)
- [ ] Soal 4 — Parser Biner Tanpa File Fisik Menggunakan `std::io::Cursor` (`🟡 Menengah`)
- [ ] Soal 5 — Niche Optimization `NonZeroU32` & Aritmetika `Saturating` (`🟢 Mudah`)

---

## Soal 1 (`🟢 Mudah–Menengah`) — Generik `?Sized` untuk Teks & Slice

Buat fungsi `fn panjang_dan_cetak<T: std::fmt::Debug + ?Sized>(item: &T)` yang mencetak ukuran pointer `std::mem::size_of_val(&item)` serta nilai `item` dengan `{:?}`. Panggil fungsi tersebut untuk:
1. `Box<str>` dari `"Belajar DST"`
2. `std::sync::Arc<[i32]>` dari `[10, 20, 30]`
3. `String` biasa `"Tipe Sized"`

<details><summary>💡 Petunjuk</summary>

Tanpa `+ ?Sized`, pemanggilan dengan `&*box_str` (`&str`) atau `&*arc_slice` (`&[i32]`) akan gagal compile karena `str` dan `[i32]` tidak mengimplementasikan `Sized`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 1</summary>

```rust
use std::fmt::Debug;
use std::mem::size_of_val;
use std::sync::Arc;

fn panjang_dan_cetak<T: Debug + ?Sized>(item: &T) {
    println!(
        "Ukuran nilai di memori: {} byte | isi: {:?}",
        size_of_val(item),
        item
    );
}

fn main() {
    let teks_dst: Box<str> = "Belajar DST".into();
    let slice_dst: Arc<[i32]> = Arc::from([10, 20, 30]);
    let teks_sized = String::from("Tipe Sized");

    panjang_dan_cetak(&*teks_dst);
    panjang_dan_cetak(&*slice_dst);
    panjang_dan_cetak(&teks_sized);
}
```
</details>

---

## Soal 2 (`🟡 Menengah`) — Macro TT Muncher `jumlah_argumen!`

Buat macro `macro_rules! peta_konfig` yang menerima pasangan `kunci => nilai` sebanyak berapa pun menggunakan pola *TT Muncher* (`@isi`) dan memasukkannya ke dalam `std::collections::HashMap<String, String>`.

Contoh pemakaian:
```rust,ignore
let cfg = peta_konfig!(
    "host" => "localhost",
    "port" => "8080",
    "mode" => "release",
);
```

<details><summary>💡 Petunjuk</summary>

Buat aturan publik yang membuat `let mut map = std::collections::HashMap::new();`, lalu panggil `peta_konfig!(@isi map; $($k => $v),*)` dan kembalikan `map`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 2</summary>

```rust
use std::collections::HashMap;

macro_rules! peta_konfig {
    ($($k:expr => $v:expr),* $(,)?) => {{
        let mut map = HashMap::new();
        peta_konfig!(@isi map; $($k => $v),*);
        map
    }};

    (@isi $map:ident;) => {};

    (@isi $map:ident; $k:expr => $v:expr $(, $rk:expr => $rv:expr)*) => {
        $map.insert($k.to_string(), $v.to_string());
        peta_konfig!(@isi $map; $($rk => $rv),*);
    };
}

fn main() {
    let cfg = peta_konfig!(
        "host" => "localhost",
        "port" => "8080",
        "mode" => "release",
    );
    println!("Konfig: {:?}", cfg);
}
```
</details>

---

## Soal 3 (`🟡 Menengah`) — Router Pesan Dinamis dengan `std::any::Any`

Buat fungsi `tangani_event(event: &dyn std::any::Any)` yang mampu membedakan dua struct event berbeda:
- `struct LoginEvent { user: String }`
- `struct PembayaranEvent { nominal: u64 }`

Jika tipe tidak dikenali, cetak `"Event tidak dikenal"`. Uji di `main()` dengan `Vec<Box<dyn Any>>`.

<details><summary>💡 Petunjuk</summary>

Gunakan `event.downcast_ref::<LoginEvent>()` dan `event.downcast_ref::<PembayaranEvent>()`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 3</summary>

```rust
use std::any::Any;

struct LoginEvent {
    user: String,
}

struct PembayaranEvent {
    nominal: u64,
}

fn tangani_event(event: &dyn Any) {
    if let Some(ev) = event.downcast_ref::<LoginEvent>() {
        println!("[LOGIN] User '{}' masuk", ev.user);
    } else if let Some(ev) = event.downcast_ref::<PembayaranEvent>() {
        println!("[BAYAR] Nominal Rp{}", ev.nominal);
    } else {
        println!("[UNKNOWN] Event tidak dikenal");
    }
}

fn main() {
    let antrean: Vec<Box<dyn Any>> = vec![
        Box::new(LoginEvent {
            user: String::from("budi"),
        }),
        Box::new(PembayaranEvent { nominal: 150_000 }),
        Box::new(999_u16),
    ];

    for ev in &antrean {
        tangani_event(ev.as_ref());
    }
}
```
</details>

---

## Soal 4 (`🟡 Menengah`) — Membaca Header & Payload Paket dengan `Cursor` + `Seek`

Diberikan fungsi `fn baca_paket<R: std::io::Read + std::io::Seek>(reader: &mut R) -> std::io::Result<(u16, String)>` yang:
1. Melewati 2 byte pertama (magic header) menggunakan `SeekFrom::Start(2)`.
2. Membaca 2 byte berikutnya sebagai `u16` big-endian (`u16::from_be_bytes`).
3. Membaca sisa byte menjadi `String` UTF-8.

Uji fungsi tersebut di `main()` dengan `Cursor::new(...)` berisi `[0xAA, 0xBB, 0x00, 0x2A, b'O', b'K']` tanpa membuat file di disk.

<details><summary>💡 Petunjuk</summary>

Gunakan `reader.seek(SeekFrom::Start(2))?`, `reader.read_exact(&mut len_buf)?`, lalu `reader.read_to_string(&mut teks)?`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 4</summary>

```rust
use std::io::{Cursor, Read, Seek, SeekFrom};

fn baca_paket<R: Read + Seek>(reader: &mut R) -> std::io::Result<(u16, String)> {
    reader.seek(SeekFrom::Start(2))?;

    let mut id_bytes = [0_u8; 2];
    reader.read_exact(&mut id_bytes)?;
    let kode = u16::from_be_bytes(id_bytes);

    let mut pesan = String::new();
    reader.read_to_string(&mut pesan)?;

    Ok((kode, pesan))
}

fn main() -> std::io::Result<()> {
    let paket_mentah = vec![0xAA, 0xBB, 0x00, 0x2A, b'O', b'K'];
    let mut cursor = Cursor::new(paket_mentah);

    let (kode, pesan) = baca_paket(&mut cursor)?;
    println!("Kode paket: {}, Pesan: {}", kode, pesan);
    assert_eq!((kode, pesan), (42, String::from("OK")));
    Ok(())
}
```
</details>

---

## Soal 5 (`🟢 Mudah`) — Verifikasi Ukuran Niche `NonZeroU32` & HP `Saturating`

Buat fungsi `terima_damage(hp: std::num::Saturating<u8>, dmg: u8) -> std::num::Saturating<u8>` yang mengurangi HP secara aman tanpa underflow/panic, lalu cetak perbandingan `size_of::<Option<u32>>()` vs `size_of::<Option<std::num::NonZeroU32>>()`.

<details><summary>💡 Petunjuk</summary>

`hp - Saturating(dmg)` tidak akan pernah panic maupun wrap ke `255`; jika `dmg > hp.0`, hasilnya otomatis `Saturating(0)`.

</details>
<details><summary>✅ Kunci Jawaban & Pembahasan Soal 5</summary>

```rust
use std::mem::size_of;
use std::num::{NonZeroU32, Saturating};

fn terima_damage(hp: Saturating<u8>, dmg: u8) -> Saturating<u8> {
    hp - Saturating(dmg)
}

fn main() {
    println!("Option<u32>        = {} byte", size_of::<Option<u32>>());
    println!("Option<NonZeroU32> = {} byte", size_of::<Option<NonZeroU32>>());

    let hp_awal = Saturating(35_u8);
    let hp_akhir = terima_damage(hp_awal, 80);
    println!("HP tersisa: {}", hp_akhir.0); // 0, aman tanpa underflow!
}
```
</details>

---

<div align="center">

⬅️ [Kembali ke Materi Bab 29](./materi.md) · [🏠 Daftar Isi](../README.md)

</div>
