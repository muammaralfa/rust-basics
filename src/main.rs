// ============================================================
//  BELAJAR DASAR-DASAR BAHASA RUST
//  File ini mencakup: syntax dasar, variabel, tipe data,
//  functions, struct (pengganti class), enum, control flow,
//  ownership, dan lainnya.
// ============================================================

// ─── MODULE DECLARATION ────────────────────────────────────
// Rust menggunakan `mod` untuk mengatur kode ke dalam modul.
// Untuk file ini kita tidak perlu deklarasi modul khusus.

// ─── IMPORT / USE ──────────────────────────────────────────
// `use` digunakan untuk mengimpor item dari modul lain
// (mirip `import` di bahasa lain).
use std::io; // impor modul io dari standard library

// ============================================================
// 1. FUNCTIONS (FUNGSI)
// ============================================================
// Fungsi dideklarasikan dengan keyword `fn`.
// Rust menggunakan snake_case untuk penamaan fungsi.
// Tipe parameter dan return HARUS dituliskan secara eksplisit.

/// Fungsi tanpa parameter dan tanpa return value.
fn sapa() {
    println!("Halo dari fungsi sapa!");
}

/// Fungsi dengan parameter.
fn sapa_nama(nama: &str) {
    println!("Halo, {}! Selamat belajar Rust.", nama);
}

/// Fungsi dengan parameter dan return value.
/// Tanda `-> i32` menunjukkan tipe data yang dikembalikan.
fn tambah(a: i32, b: i32) -> i32 {
    // Catatan: tidak ada semicolon di akhir baris = return value (expression)
    a + b
}

/// Fungsi dengan return value yang bisa tidak ada (Option).
fn bagi(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None // tidak bisa dibagi nol
    } else {
        Some(a / b)
    }
}

// ============================================================
// 2. STRUCT (PENGGANTI CLASS)
// ============================================================
// Rust TIDAK memiliki class. Sebagai gantinya, Rust menggunakan
// `struct` (untuk data) dan `impl` (untuk method/behavior).
// Ini mirip dengan class di bahasa OOP, tapi data dan behavior
// dipisahkan secara eksplisit.

/// Struct dasar dengan beberapa field.
struct Orang {
    nama: String,
    umur: u8,
}

/// Struct dengan method melalui `impl` block.
impl Orang {
    // Associated function (mirip static method) — konstruktor.
    // Dipanggil dengan `Orang::baru(...)`.
    fn baru(nama: &str, umur: u8) -> Orang {
        Orang {
            nama: nama.to_string(),
            umur,
        }
    }

    // Method (membutuhkan instance, dipanggil dengan `instance.method()`).
    // `&self` = reference ke instance (tidak mengambil ownership).
    fn perkenalan(&self) {
        println!(
            "Halo, nama saya {} dan saya berumur {} tahun.",
            self.nama, self.umur
        );
    }

    // Method yang mengubah data (mutable reference).
    fn ulang_tahun(&mut self) {
        self.umur += 1;
        println!("{} sekarang berumur {} tahun!", self.nama, self.umur);
    }
}

/// Struct tuple — struct tanpa nama field, diakses dengan index.
struct Titik3D(f64, f64, f64);

/// Unit struct — struct tanpa field, mirip enum variant tanpa data.
struct KonfigurasiAplikasi;

// ============================================================
// 3. ENUM (ENUMERASI)
// ============================================================
// Enum di Rust bisa menyimpan data di setiap variant-nya.
// Ini sangat powerful — mirip tagged union / algebraic data type.

#[allow(dead_code)] // beberapa variant tidak dipakai di demo
enum Arah {
    Utara,
    Selatan,
    Timur,
    Barat,
}

/// Enum dengan data di dalamnya.
#[allow(dead_code)] // beberapa variant tidak dipakai di demo (Timeout)
enum HasilHttp {
    Sukses(String),           // variant dengan data String
    Error(u16, String),       // variant dengan kode status dan pesan
    Timeout,                  // variant tanpa data
    Redirect { url: String }, // variant dengan named field
}

impl HasilHttp {
    fn tampilkan(&self) {
        match self {
            HasilHttp::Sukses(body) => println!("✅ Sukses: {}", body),
            HasilHttp::Error(kode, pesan) => println!("❌ Error {}: {}", kode, pesan),
            HasilHttp::Timeout => println!("⏰ Request timeout!"),
            HasilHttp::Redirect { url } => println!("↪️ Redirect ke: {}", url),
        }
    }
}

// ============================================================
// 4. TRAIT (MIRIP INTERFACE)
// ============================================================
// Trait mendefinisikan sekumpulan method yang bisa diimplementasikan
// oleh berbagai tipe. Mirip interface di Java/Go.

trait DapatDihitung {
    fn hitung(&self) -> i32;
    fn deskripsi(&self) -> String;
}

// Implementasi trait untuk struct Orang.
impl DapatDihitung for Orang {
    fn hitung(&self) -> i32 {
        self.nama.len() as i32
    }

    fn deskripsi(&self) -> String {
        format!("Orang: {} ({} tahun)", self.nama, self.umur)
    }
}

// ============================================================
// 5. MAIN FUNCTION (ENTRY POINT)
// ============================================================
fn main() {
    println!("╔══════════════════════════════════════╗");
    println!("║  BELAJAR DASAR-DASAR RUST 🦀        ║");
    println!("╚══════════════════════════════════════╝\n");

    // Panggil fungsi demo
    sapa();

    // ── A. DEKLARASI VARIABEL ──────────────────────────
    println!("─── A. VARIABEL ───");

    // `let` = deklarasi variabel. Secara default, variabel IMMUTABLE.
    let _x = 5;
    // _x = 10;  // ❌ ERROR: variabel immutable tidak bisa diubah
    println!("Nilai immutable _x: {}", _x);

    // `mut` = mutable, variabel bisa diubah nilainya.
    let mut y = 10;
    println!("y sebelum diubah: {}", y);
    y = 20;
    println!("y setelah diubah: {}", y);

    // Shadowing — mendeklarasikan ulang variabel dengan nama sama.
    // Ini BERBEDA dengan `mut` karena kita membuat variabel BARU.
    let _z = 5;         // _z = 5, tipe i32
    let _z = _z + 1;    // _z = 6, tipe tetap i32 (shadow #1)
    let _z = "hello";   // _z = "hello", tipe berubah jadi &str! (shadow #2)
    println!("_z (hasil shadowing): {}", _z);

    // Konstanta — selalu immutable, harus punya tipe eksplisit, nilai compile-time.
    const PI: f64 = 3.14159;
    const MAX_PENGGUNA: u32 = 100;
    println!("Konstanta: PI = {}, MAX = {}", PI, MAX_PENGGUNA);

    // ── B. TIPE DATA PRIMITIF ──────────────────────────
    println!("\n─── B. TIPE DATA ───");

    // --- Integer (bilangan bulat) ---
    // i8, i16, i32, i64, i128  → signed (bisa negatif)
    // u8, u16, u32, u64, u128  → unsigned (hanya positif)
    let _angka_bulat: i32 = -42;
    let _angka_positif: u64 = 1000;
    let _kecil: u8 = 255; // u8: 0 sampai 255
    println!("Integer: _angka_bulat={}, _angka_positif={}, _kecil={}", _angka_bulat, _angka_positif, _kecil);

    // --- Float (bilangan desimal) ---
    let _phi: f64 = 3.14159265359;  // f64: double precision (default)
    let _setengah: f32 = 0.5;       // f32: single precision
    println!("Float: _phi={}, _setengah={}", _phi, _setengah);

    // --- Boolean ---
    let _aktif: bool = true;
    let _selesai: bool = false;
    println!("Boolean: _aktif={}, _selesai={}", _aktif, _selesai);

    // --- Char ---
    // char di Rust adalah 4 byte (Unicode scalar value).
    // Bisa menyimpan emoji dan karakter non-Latin!
    let _huruf: char = 'A';
    let _emoji: char = '🦀';
    let _jepang: char = '日';
    println!("Char: _huruf={}, _emoji={}, _jepang={}", _huruf, _emoji, _jepang);

    // --- String ---
    // &str = string slice (immutable reference, fixed-size, di stack)
    // String = owned string (heap-allocated, growable)
    let teks_statis: &str = "Ini string slice (immutable)";
    let mut teks_dinamis: String = String::from("Ini String (heap)");
    teks_dinamis.push_str(", bisa dimodifikasi!");
    println!("String statis: {}", teks_statis);
    println!("String dinamis: {}", teks_dinamis);

    // --- Tuple ---
    // Koleksi heterogen dengan tipe fixed. Bisa punya banyak tipe sekaligus.
    let tupel: (i32, f64, char, &str) = (10, 3.14, 'X', "hello");
    println!("Tuple: {:?}", tupel);
    // Destructuring tuple
    let (a, b, c, d) = tupel;
    println!("  Destructured: a={}, b={}, c={}, d={}", a, b, c, d);
    // Akses dengan index (dimulai dari 0)
    println!("  tupel.0 = {}, tupel.1 = {}", tupel.0, tupel.1);

    // --- Array ---
    // Koleksi homogen dengan ukuran FIXED (compile-time).
    // Disimpan di STACK (bukan heap).
    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    println!("Array: {:?}", arr);
    println!("  arr[0] = {}, arr[2] = {}", arr[0], arr[2]);
    // Inisialisasi array dengan nilai sama: [nilai; jumlah]
    let nol: [i32; 4] = [0; 4]; // [0, 0, 0, 0]
    println!("  Array nol: {:?}", nol);

    // --- Vector (Vec) ---
    // Koleksi homogen dengan ukuran DINAMIS (heap-allocated, growable).
    let mut vektor: Vec<i32> = Vec::new();
    vektor.push(10);
    vektor.push(20);
    vektor.push(30);
    // Atau dengan macro vec!
    let vektor2 = vec![1, 2, 3, 4, 5];
    println!("Vektor: {:?}", vektor);
    println!("Vektor2: {:?}", vektor2);

    // ── C. CONTROL FLOW ────────────────────────────────
    println!("\n─── C. CONTROL FLOW ───");

    // --- if/else ---
    // Di Rust, if adalah expression (menghasilkan nilai)!
    let suhu = 35;
    let kondisi = if suhu > 30 {
        "panas"
    } else if suhu > 20 {
        "hangat"
    } else {
        "dingin"
    };
    println!("Suhu {} → kondisi: {}", suhu, kondisi);

    // --- loop (infinite loop) ---
    let mut counter = 0;
    let hasil_loop = loop {
        counter += 1;
        if counter == 3 {
            // `break` bisa mengembalikan nilai!
            break counter * 10;
        }
    };
    println!("Hasil loop: {}", hasil_loop);

    // --- while ---
    let mut n = 3;
    print!("While countdown: ");
    while n > 0 {
        print!("{} ", n);
        n -= 1;
    }
    println!("Go!");

    // --- for loop ---
    // Iterasi range: `awal..akhir` (eksklusif akhir), `awal..=akhir` (inklusif).
    print!("For range: ");
    for i in 1..5 {
        // 1, 2, 3, 4
        print!("{} ", i);
    }
    println!();

    // Iterasi array/collection
    let buah = ["apel", "jeruk", "mangga"];
    for (index, item) in buah.iter().enumerate() {
        println!("  buah[{}] = {}", index, item);
    }

    // --- match (pattern matching) ---
    // Match di Rust EXHAUSTIVE — semua kemungkinan HARUS ditangani.
    let nilai = 85;
    match nilai {
        90..=100 => println!("Nilai: A (sempurna!)"),
        80..=89 => println!("Nilai: B (bagus!)"),
        70..=79 => println!("Nilai: C (cukup)"),
        0..=69 => println!("Nilai: D (perlu belajar lagi)"),
        _ => println!("Nilai tidak valid"), // wildcard = default
    }

    // Match dengan destructuring enum
    let _cuaca = "hujan";
    // Contoh: match cuaca { "hujan" => ..., "cerah" => ..., _ => ... }

    // ── D. OWNERSHIP (KONSEP PENTING RUST!) ────────────
    println!("\n─── D. OWNERSHIP ───");
    println!("Ownership adalah fitur UNIK Rust untuk memory safety tanpa garbage collector.");
    println!("Tiga aturan ownership:");
    println!("  1. Setiap nilai punya satu 'owner' (pemilik)");
    println!("  2. Hanya boleh ada SATU owner pada satu waktu");
    println!("  3. Ketika owner keluar dari scope, nilai di-drop (dibersihkan)");

    // Move semantics — ownership berpindah
    let s1 = String::from("hello");
    let s2 = s1; // s1 MOVED ke s2 → s1 tidak valid lagi!
                 // println!("{}", s1); // ❌ ERROR: s1 sudah dipindahkan
    println!("s2 (setelah move): {}", s2);

    // Clone — membuat deep copy (tidak memindahkan ownership)
    let s3 = s2.clone();
    println!("s2: {}, s3 (clone): {}", s2, s3); // keduanya valid

    // Borrowing — meminjam reference tanpa mengambil ownership
    let s4 = String::from("dipinjam");
    let panjang = hitung_panjang(&s4); // & = borrow (pinjam), s4 tetap valid
    println!("Panjang '{}' = {}", s4, panjang); // s4 masih bisa digunakan

    // Mutable borrow — hanya boleh SATU mutable reference dalam satu scope
    let mut s5 = String::from("awal");
    {
        let ref_mut = &mut s5;
        ref_mut.push_str(" + tambahan");
    } // ref_mut keluar scope → borrow selesai
    println!("s5 setelah mutable borrow: {}", s5);

    // ── E. STRUCT & IMPL ───────────────────────────────
    println!("\n─── E. STRUCT (Mirip Class) ───");

    // Membuat instance struct.
    let mut budi = Orang::baru("Budi", 25);
    budi.perkenalan();
    budi.ulang_tahun();

    // Struct tuple
    let titik = Titik3D(10.0, 20.0, 30.0);
    println!("Titik 3D: ({}, {}, {})", titik.0, titik.1, titik.2);

    let _config = KonfigurasiAplikasi; // unit struct

    // ── F. ENUM & PATTERN MATCHING ─────────────────────
    println!("\n─── F. ENUM ───");

    let arahku = Arah::Timur;
    match arahku {
        Arah::Utara => println!("Menuju Utara ⬆️"),
        Arah::Selatan => println!("Menuju Selatan ⬇️"),
        Arah::Timur => println!("Menuju Timur ➡️"),
        Arah::Barat => println!("Menuju Barat ⬅️"),
    }

    // Enum dengan data
    let response = HasilHttp::Sukses(String::from("Data berhasil diambil!"));
    response.tampilkan();

    let error = HasilHttp::Error(404, String::from("Halaman tidak ditemukan"));
    error.tampilkan();

    let redirect = HasilHttp::Redirect {
        url: String::from("/halaman-baru"),
    };
    redirect.tampilkan();

    // ── G. TRAIT ───────────────────────────────────────
    println!("\n─── G. TRAIT ───");
    println!("Hasil hitung Budi: {}", budi.hitung());
    println!("Deskripsi: {}", budi.deskripsi());

    // ── H. CLOSURE (ANONYMOUS FUNCTION) ────────────────
    println!("\n─── H. CLOSURE ───");
    // Closure: fungsi anonim yang bisa menangkap variabel dari scope-nya.
    let pengali = 3;
    let kali_tiga = |x: i32| x * pengali; // closure menangkap `pengali`
    println!("5 × {} = {}", pengali, kali_tiga(5));

    let sapaan = |nama: &str| format!("Halo, {}! 👋", nama);
    println!("{}", sapaan("Rustacean"));

    // ── I. RESULT & ERROR HANDLING ─────────────────────
    println!("\n─── I. RESULT (Error Handling) ───");

    // Result<T, E> digunakan untuk operasi yang bisa gagal.
    // Tidak ada exception di Rust — error handling eksplisit.
    let hasil_bagi = bagi(10.0, 2.0);
    match hasil_bagi {
        Some(nilai) => println!("10 / 2 = {}", nilai),
        None => println!("Tidak bisa dibagi nol!"),
    }

    let hasil_bagi_nol = bagi(10.0, 0.0);
    match hasil_bagi_nol {
        Some(nilai) => println!("10 / 0 = {}", nilai),
        None => println!("Error: Pembagian dengan nol!"),
    }

    // Hasil dari fungsi
    println!("\nHasil tambah(5, 7) = {}", tambah(5, 7));

    // ── J. HASIL INPUT DARI USER ───────────────────────
    println!("\n─── J. INPUT DARI USER ───");

    // Meminta input nama dari user
    print!("Masukkan nama kamu: ");
    // flush diperlukan karena print! tidak otomatis flush
    use std::io::Write;
    io::stdout().flush().unwrap();

    let mut input_nama = String::new();
    io::stdin()
        .read_line(&mut input_nama)
        .expect("Gagal membaca input");
    let input_nama = input_nama.trim(); // hapus newline
    sapa_nama(input_nama);

    // ── K. GENERICS ────────────────────────────────────
    println!("\n─── K. GENERICS ───");
    println!("Nilai terbesar antara 10 dan 20: {}", terbesar(10, 20));
    println!("Nilai terbesar antara 3.5 dan 1.2: {}", terbesar(3.5, 1.2));

    // ── L. OPTION ──────────────────────────────────────
    println!("\n─── L. OPTION ───");
    // Option<T> digunakan untuk nilai yang bisa ada (Some) atau tidak (None).
    // Ini menggantikan null/nil di bahasa lain — jauh lebih aman!
    let ada_angka: Option<i32> = Some(42);
    let kosong: Option<i32> = None;

    // Cara aman mengakses Option
    match ada_angka {
        Some(n) => println!("Ada angka: {}", n),
        None => println!("Kosong"),
    }

    // Cara singkat dengan if-let
    if let Some(n) = kosong {
        println!("Angka: {}", n);
    } else {
        println!("Tidak ada angka (None)");
    }

    // Method bawaan Option
    println!("unwrap_or: {}", kosong.unwrap_or(0)); // default value jika None

    println!("\n╔══════════════════════════════════════╗");
    println!("║  SELESAI! Semangat belajar Rust! 🦀 ║");
    println!("╚══════════════════════════════════════╝");
}

// ============================================================
// FUNGSI TAMBAHAN DI LUAR main()
// ============================================================

/// Fungsi borrowing: menerima reference (&String), bukan ownership.
/// Ini disebut "borrowing" — peminjam tidak memiliki datanya.
fn hitung_panjang(s: &String) -> usize {
    s.len() // tidak ada semicolon = return value
}

/// Fungsi generics — bisa menerima berbagai tipe data.
/// `T: PartialOrd` artinya T harus mengimplementasikan trait PartialOrd
/// (agar bisa dibandingkan dengan >).
fn terbesar<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}

// ============================================================
// TESTS — Rust punya built-in testing framework!
// ============================================================
// Jalankan dengan: `cargo test` atau `rustc --test main.rs`

#[cfg(test)]
mod tests {
    // `super` mengacu ke parent module (file ini).
    use super::*;

    #[test]
    fn test_tambah() {
        assert_eq!(tambah(2, 3), 5);
        assert_eq!(tambah(-1, 1), 0);
    }

    #[test]
    fn test_bagi_normal() {
        assert_eq!(bagi(10.0, 2.0), Some(5.0));
    }

    #[test]
    fn test_bagi_nol() {
        assert_eq!(bagi(10.0, 0.0), None);
    }

    #[test]
    fn test_terbesar() {
        assert_eq!(terbesar(10, 20), 20);
        assert_eq!(terbesar(3.5, 1.2), 3.5);
    }

    #[test]
    fn test_orang_baru() {
        let orang = Orang::baru("Test", 30);
        assert_eq!(orang.nama, "Test");
        assert_eq!(orang.umur, 30);
    }

    #[test]
    fn test_hitung_panjang() {
        let s = String::from("Rust");
        assert_eq!(hitung_panjang(&s), 4);
    }
}
