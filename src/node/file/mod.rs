use web_sys::js_sys;
use web_sys::wasm_bindgen::prelude::*;
use web_sys::{Blob, HtmlAnchorElement, Url};

pub fn download_file(filename: &str, mime: &str, content: &str) {
    let arr = js_sys::Array::new();
    arr.push(&JsValue::from_str(content));

    let props = web_sys::BlobPropertyBag::new();
    props.set_type(mime);
    let blob =
        Blob::new_with_str_sequence_and_options(&arr, &props).unwrap_throw();

    let url = Url::create_object_url_with_blob(&blob).unwrap_throw();
    let a = gloo::utils::document()
        .create_element("a")
        .unwrap_throw()
        .dyn_into::<HtmlAnchorElement>()
        .unwrap_throw();

    a.set_href(&url);
    a.set_download(filename);
    a.click();
    Url::revoke_object_url(&url).unwrap_throw();
}
