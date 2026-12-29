#[cfg(target_arch = "wasm32")]
pub fn start(create: eframe::AppCreator<'static>) {
    use wasm_bindgen::JsCast;
    wasm_bindgen_futures::spawn_local(async move {
        let canvas = web_sys::window()
            .unwrap()
            .document()
            .unwrap()
            .get_element_by_id("gallery")
            .unwrap()
            .dyn_into()
            .unwrap();
        eframe::WebRunner::new()
            .start(canvas, Default::default(), create)
            .await
            .expect("start web gallery");
    });
}
