// Membuat struktur HTML utama
pub fn buat_html_utama() -> String {
    r#"
        <div class="container">
            <h1>Aplikasi Input - Proses - Output</h1>
            
            <div class="input-group">
                <label for="masukan-angka">Masukkan Angka:</label>
                <input type="text" id="masukan-angka" placeholder="Contoh: 5, 3.14, -2">
            </div>

            <button id="tombol-proses">Proses Angka</button>

            <div id="tempat-hasil"></div>
        </div>
    "#.to_string()
}
