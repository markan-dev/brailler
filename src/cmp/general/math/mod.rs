use implicit_clone::unsync::IString;
use wasm_bindgen::prelude::*;
use web_sys::js_sys;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_namespace = katex, js_name = renderToString)]
    fn katex_render(
        tex: &str,
        options: &js_sys::Object,
    ) -> Result<String, JsValue>;
}

#[autoprops]
#[component]
pub fn Math(tex: IString) -> Html {
    let opts = js_sys::Object::new();

    let _ = js_sys::Reflect::set(
        &opts,
        &JsValue::from_str("throwOnError"),
        &JsValue::from_bool(false),
    );

    let html_string =
        katex_render(&tex, &opts).unwrap_or_else(|_| tex.to_string());

    Html::from_html_unchecked(html_string.into())
}
