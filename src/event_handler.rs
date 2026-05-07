use wasm_bindgen::{closure::Closure, JsCast};
use web_sys::{Document, HtmlInputElement, Element};

// Fungsi bantu untuk menambahkan elemen anak
pub fn add_event(induk: &Element, anak: &Element, metode: &str) {
    match metode {
        "append_child" => {
            induk.append_child(anak).unwrap();
        }
        _ => {}
    }
}

// Siapkan semua penanganan kejadian
pub fn siapkan_penanganan(dokumen: &Document) {
    // Ambil elemen yang dibutuhkan
    let masukan_angka: HtmlInputElement = dokumen
        .get_element_by_id("masukan-angka")
        .unwrap()
        .dyn_into()
        .unwrap();

    let tempat_hasil = dokumen.get_element_by_id("tempat-hasil").unwrap();
    let tombol_proses = dokumen.get_element_by_id("tombol-proses").unwrap();

    // Buat salinan untuk digunakan di dalam penutup
    let masukan_clone = masukan_angka.clone();
    let tempat_hasil_clone = tempat_hasil.clone();

    // Logika saat tombol ditekan
    let tindakan = Closure::wrap(Box::new(move || {
        let teks_masukan = masukan_clone.value().trim().to_string();

        let tampilan = match teks_masukan.parse::<f64>() {
            Ok(angka) => {
                // Proses: kuadratkan angka
                let hasil = angka * angka;
                format!(
                    r#"
                    <div class="hasil">
                        <h3>Hasil Proses (Kuadrat Angka):</h3>
                        <p>{}</p>
                    </div>
                    "#,
                    hasil
                )
            }
            Err(_) => {
                r#"<div class="error">Masukan bukan angka yang valid!</div>"#.to_string()
            }
        };

        tempat_hasil_clone.set_inner_html(&tampilan);
    }) as Box<dyn FnMut()>);

    // Pasang penanganan kejadian pada tombol
    tombol_proses
        .add_event_listener_with_callback("click", tindakan.as_ref().unchecked_ref())
        .unwrap();

    tindakan.forget();
}
