# oldraspi-common

Kode Rust yang dipakai bersama oleh aplikasi Ruztpi (Raspberry Pi 1 / Zero, ARMv6, Alpine).

## ruztpi-dialog

Dialog **Buka** dan **Simpan sebagai** bergaya klasik, sama di semua aplikasi. Library ini tidak
membuat jendela sendiri: ia menggambar ke buffer 426 x 280 piksel (0xRRGGBB) dan menerima simbol
tombol X11 serta posisi mouse, sehingga aplikasi mana pun bisa menampilkannya.

```toml
[dependencies]
ruztpi-dialog = { git = "https://github.com/dev-sutriadi/oldraspi-common", tag = "v0.10.0" }
```

```rust
let mut dialog = FileDialog::save(folder, "gambar.png")
    .extensions(&["png", "bmp", "jpg"])   // saringan; nama tanpa ekstensi diberi yang pertama
    .current(path_yang_sedang_dibuka);    // menimpa berkas ini tidak perlu ditanya
match dialog.key(simbol, ctrl_atau_alt) { // juga press, release, motion, wheel, repeat
    Outcome::Accept(path) => { /* simpan */ }
    Outcome::Cancel => { /* tutup */ }
    Outcome::Stay => { let piksel = dialog.render(); /* salin ke jendela */ }
}
```

Yang bisa dilakukan pengguna: menyunting nama (klik, seret, klik ganda, panah, Ctrl+panah per kata, Shift untuk memilih,
Ctrl+Backspace/Ctrl+Delete hapus per kata, Ctrl+A/C/X/V/Z/Y; kirim Shift lewat `key_with`; di dialog Simpan juga
Home/End), panah, PageUp/PageDown, Home/End, Enter, Esc, Backspace (folder induk
bila kolom nama kosong, juga Alt+Atas), Tab (ambil pilihan), Ctrl+H (berkas tersembunyi), Ctrl+U (kosongkan nama),
`~/` untuk folder rumah, klik ganda, dan roda mouse. Menimpa berkas yang sudah ada selalu ditanya dulu.

`FileDialog::open(folder).multiple()` mengizinkan beberapa berkas (Ctrl+klik, Shift+klik, Ctrl+A);
teruskan tombol pengubah lewat `press_with`, dan baca hasilnya dengan `chosen()`.
`FileDialog::folder(folder)` memilih folder.

Perlu font DejaVu Sans (`apk add font-dejavu`).

Kotak pesan, pertanyaan ya/tidak, "Simpan perubahan?", dan Tentang memakai `MessageBox` dari crate
yang sama, dengan pola yang sama: `key`, `press`, `release`, lalu `render` ke jendela berukuran `size()`.

### Pemilih warna

```rust
use ruztpi_dialog::{highlight_colors, standard_colors, ColorDialog, ColorOutcome, ColorPalette, Pick};

// Palet kecil di bawah tombol warna huruf atau sorotan: jendela popup berukuran size().
let mut palette = ColorPalette::new(&standard_colors(), 8, Some(0x000000)).with_none(t("color.auto")).with_more();
let mut marker = ColorPalette::new(&highlight_colors(), 5, None).with_none("Tanpa sorotan");
// motion(x, y) -> perlu digambar ulang; release(x, y), key(sym) -> Pick::{Color, NoColor, More, Cancel, Stay}

// "Warna lain...": jendela COLOR_WIDTH x COLOR_HEIGHT.
let mut dialog = ColorDialog::new(0xff0000);
// press, motion, release(x, y), key(sym) -> ColorOutcome::{Accept(warna), Cancel, Stay}
```

Warna berbentuk `0xRRGGBB`. `render()` mengembalikan piksel seperti dialog lain.

### Kata sandi admin

```rust
use ruztpi_dialog::{sudo, PasswordDialog, PasswordOutcome};

let mut dialog = PasswordDialog::new(); // PasswordDialog::wrong() setelah sudo menolak
// .once() menghilangkan centang "ingat", untuk program yang hanya sekali meminta
// jendela berukuran size(), judul title(); press, release(x, y), key(sym, ctrl), render()
if let PasswordOutcome::Accept(password) = dialog.key(0xff0d, false) {
    let mut child = sudo(&helper).arg("--helper").stdin(Stdio::piped()).spawn()?;
    password.send(&mut child.stdin.take().unwrap())?;
}
```

`Secret` tidak bisa dicetak atau disalin, dan dihapus dari memori saat dibuang.
Bila `dialog.remember()` benar, aplikasi boleh menyimpan `Secret` itu di memori (tidak pernah ke berkas)
selama terbuka, dan membuangnya begitu sudo menolak. Kirim hanya lewat
masukan standar, jangan lewat argumen, variabel lingkungan, atau log.

## ruztpi-ui

Tema (warna dan bingkai klasik), font, tombol, scrollbar, tab, serta menu bar, toolbar, dan bilah status.
Aplikasi menjelaskan menunya lewat `Layout` dan menyatakan perintah mana yang aktif lewat `State`.
`Tabs` menggambar deretan tab dokumen (mengecil bila tidak muat) dan `at(x, y)` memberi tab yang diklik.

## ruztpi-text

Daftar istilah bersama (Berkas, Sunting, Tampilan, Bantuan, tombol, label), disimpan sebagai teks
di `text/lang/id.txt` (bawaan) dan `text/lang/en.txt`. Bahasanya mengikuti `LC_ALL`, `LC_MESSAGES`,
atau `LANG`. Tanpa dependensi.

```rust
use ruztpi_text::{fill, t, Catalog};

t("menu.file");                              // "&Berkas" (& = huruf pintas; buang dengan plain())
fill(t("help.about"), &["rfm"]);             // "Tentang rfm"

// Teks khusus aplikasi, format sama; kunci yang tidak ada dicari di daftar bersama.
static TEXT: Catalog = Catalog::new(&[("id", include_str!("../lang/id.txt")), ("en", include_str!("../lang/en.txt"))]);
TEXT.t("status.copied");
```

Menambah bahasa: salin `en.txt` menjadi `<kode>.txt`, terjemahkan, lalu daftarkan di `COMMON`.

## ruztpi-icons

Ikon 16x16 yang digambar langsung sebagai teks (satu karakter satu piksel): folder, gambar, dokumen, arsip,
dan tombol toolbar. Tanpa berkas gambar dan tanpa dependensi.

```toml
ruztpi-icons = { git = "https://github.com/dev-sutriadi/oldraspi-common", tag = "v0.10.0" }
```

Gambar dengan memberi warna tiap karakter lewat `ruztpi_icons::color`; spasi transparan.

## Aturan

Versi memakai semver. Aplikasi menunjuk tag tertentu, dan tag yang sudah terbit tidak diubah.

## ruztpi-bidi

Huruf Arab bersambung dan urutan kanan-ke-kiri untuk program yang menggambar huruf satu per satu. `visual(baris)`
memberi baris siap gambar (baris tanpa huruf kanan-ke-kiri dikembalikan apa adanya), `layout(baris, Base::Auto)`
memberi juga asal tiap huruf untuk kursor dan seleksi. `ruztpi-ui` sudah memakainya, jadi aplikasi yang menulis
lewat `Fonts::text` tidak perlu mengubah apa pun. Belum ditangani: kursor di kolom teks, dan huruf tanpa bentuk
sambung di DejaVu (misalnya ڠ Pegon).

## ruztpi-field

Kolom teks satu baris (kursor, seleksi, per kata, urungkan) dan papan klip X, tanpa dependensi dialog atau UI.
Aplikasi meneruskan tombol ke `TextField::key(symbol, ctrl, shift)`, yang menjawab `Edit::{Ignored, Moved, Changed}`,
lalu menggambar sendiri `text()`, sorotan `selection()`, dan garis kursor di `cursor()`. Posisi berupa indeks byte.
Klik: hitung indeks dari lebar huruf lalu `move_to(indeks, shift)`; seret memakai `move_to(indeks, true)`,
klik ganda `select_word()`. `set()` mengisi, `select_stem()` menyorot nama tanpa ekstensi.

```toml
ruztpi-field = { git = "https://github.com/dev-sutriadi/oldraspi-common", tag = "v0.10.0" }
```
