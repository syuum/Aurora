#[no_mangle]
pub extern "C" fn aurora_metadata_version() -> i32 {
    10_00 // "1.0.0" (major=01, minor=00, patch=00 の簡易packed形式)
}

// aurora.notify などの外部importシグネチャ(bindings.rsのLinker登録と対応)
extern "C" {
    fn notify(title_ptr: i32, title_len: i32, body_ptr: i32, body_len: i32) -> i32;
}

static mut BUFFER: [u8; 4096] = [0; 4096];

#[no_mangle]
pub extern "C" fn alloc(len: i32) -> i32 {
    // 最小実装: 単一の静的バッファを使い回す(実運用ではリニアアロケータが必要)
    let _ = len;
    unsafe { BUFFER.as_ptr() as i32 }
}

#[no_mangle]
pub extern "C" fn on_load() {
    let title = b"Docker Monitor";
    let body = b"docker plugin loaded";
    unsafe {
        notify(title.as_ptr() as i32, title.len() as i32, body.as_ptr() as i32, body.len() as i32);
    }
}

#[no_mangle]
pub extern "C" fn on_event(_ptr: i32, _len: i32) {
    // 実際にはptr/lenからJSON文字列を読みdocker状態と突き合わせる処理を書く
}

#[no_mangle]
pub extern "C" fn on_unload() {}