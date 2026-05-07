use wasm_bindgen::prelude::*;
use web_sys::{Window, Document};

// Memuat modul terpisah
mod css;
mod ui;
mod event_handler;

// Mendapatkan objek jendela dan dokumen
fn ambil_jendela_dan_dokumen() -> (Window, Document) {
    let jendela = web_sys::window().expect("Gagal mengakses jendela");
    let dokumen = jendela.document().expect("Gagal mengakses dokumen");
    (jendela, dokumen)
}

// Titik masuk aplikasi WebAssembly
#[wasm_bindgen(start)]
pub fn mulai() {
    let (_jendela, dokumen) = ambil_jendela_dan_dokumen();

    // Tambahkan gaya CSS
    let elemen_gaya = dokumen.create_element("style").unwrap();
    elemen_gaya.set_inner_html(&css::buat_css());
    let kepala = dokumen.head().unwrap();
    event_handler::add_event(&kepala, &elemen_gaya, "append_child");

    // Tampilkan struktur antarmuka
    let tempat_konten = dokumen.get_element_by_id("tempat-konten").unwrap();
    let tempat_konten: web_sys::HtmlElement = tempat_konten.dyn_into().unwrap();
    tempat_konten.set_inner_html(&ui::buat_html_utama());

    // Siapkan dan hubungkan penanganan kejadian
    event_handler::siapkan_penanganan(&dokumen);
}
