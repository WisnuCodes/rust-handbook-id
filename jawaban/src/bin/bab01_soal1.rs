// Jawaban Bab 01 — Soal 1: Kalkulator Diskon Toko
// Jalankan dengan: cargo run --bin bab01_soal1
// Uji dengan     : cargo test --bin bab01_soal1

fn hitung_harga_akhir(harga: f64, diskon_persen: f64) -> f64 {
    if diskon_persen < 0.0 || diskon_persen > 100.0 {
        return harga;
    }
    harga - (harga * (diskon_persen / 100.0))
}

fn main() {
    let harga_normal = hitung_harga_akhir(100_000.0, 20.0);
    let diskon_negatif = hitung_harga_akhir(50_000.0, -10.0);
    let diskon_berlebih = hitung_harga_akhir(50_000.0, 150.0);

    println!("Harga Rp100.000 diskon 20%  = Rp{harga_normal:.0}");
    println!("Harga Rp50.000 diskon -10%  = Rp{diskon_negatif:.0}");
    println!("Harga Rp50.000 diskon 150%  = Rp{diskon_berlebih:.0}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tes_diskon_valid() {
        assert_eq!(hitung_harga_akhir(100_000.0, 20.0), 80_000.0);
        assert_eq!(hitung_harga_akhir(100_000.0, 0.0), 100_000.0);
        assert_eq!(hitung_harga_akhir(100_000.0, 100.0), 0.0);
    }

    #[test]
    fn tes_diskon_tidak_valid() {
        assert_eq!(hitung_harga_akhir(50_000.0, -5.0), 50_000.0);
        assert_eq!(hitung_harga_akhir(50_000.0, 150.0), 50_000.0);
    }
}
