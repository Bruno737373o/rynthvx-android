use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char};
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

use crate::synthesis::{
    engine::synthesize,
    install,
    score::ExplicitScore,
    voice::{PreparedVoice, VoiceInventory},
};

static VOICE_CACHE: OnceLock<Mutex<HashMap<String, Arc<PreparedVoice>>>> = OnceLock::new();
static LAST_ERROR: OnceLock<Mutex<CString>> = OnceLock::new();

fn set_error(msg: impl Into<String>) {
    let clean = msg.into().replace('\0', " ");
    let cstr = CString::new(clean).unwrap_or_else(|_| CString::new("unknown error").unwrap());
    let cell = LAST_ERROR.get_or_init(|| Mutex::new(CString::new("").unwrap()));
    if let Ok(mut guard) = cell.lock() {
        *guard = cstr;
    }
}

fn load_or_get_voice(bank_dir: &str) -> Result<Arc<PreparedVoice>, String> {
    let cache = VOICE_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some(voice) = guard.get(bank_dir) {
            return Ok(Arc::clone(voice));
        }
    }

    let inv = VoiceInventory::load(Path::new(bank_dir)).map_err(|e| format!("{e:?}"))?;
    let voice = inv.prepare().map_err(|e| format!("{e:?}"))?;

    if let Ok(mut guard) = cache.lock() {
        guard.insert(bank_dir.to_string(), Arc::clone(&voice));
    }
    Ok(voice)
}

#[unsafe(no_mangle)]
pub extern "C" fn rvx_abi_version() -> u32 {
    1
}

#[unsafe(no_mangle)]
pub extern "C" fn rvx_last_error() -> *const c_char {
    let cell = LAST_ERROR.get_or_init(|| Mutex::new(CString::new("").unwrap()));
    match cell.lock() {
        Ok(guard) => guard.as_ptr(),
        Err(_) => std::ptr::null(),
    }
}

/// Instala um pacote `.sfpk`, `.svpk`, `.dnni` ou pasta usando o instalador nativo do RynthVX.
/// Retorna 0 em sucesso, -1 em erro (use `rvx_last_error()`).
#[unsafe(no_mangle)]
pub extern "C" fn rvx_install_bank(source_path: *const c_char) -> i32 {
    if source_path.is_null() {
        set_error("source_path is null");
        return -1;
    }
    let path_str = match unsafe { CStr::from_ptr(source_path) }.to_str() {
        Ok(s) => s,
        Err(e) => {
            set_error(format!("invalid UTF-8 source_path: {e}"));
            return -1;
        }
    };
    match install::install(Path::new(path_str)) {
        Ok(_) => 0,
        Err(err) => {
            set_error(err);
            -1
        }
    }
}

/// Carrega e prepara o banco de voz em cache. Retorna 0 se OK, -1 em erro.
#[unsafe(no_mangle)]
pub extern "C" fn rvx_load_voice(bank_dir: *const c_char) -> i32 {
    if bank_dir.is_null() {
        set_error("bank_dir is null");
        return -1;
    }
    let dir = match unsafe { CStr::from_ptr(bank_dir) }.to_str() {
        Ok(s) => s,
        Err(e) => {
            set_error(format!("invalid UTF-8 bank_dir: {e}"));
            return -1;
        }
    };
    match load_or_get_voice(dir) {
        Ok(_) => 0,
        Err(err) => {
            set_error(err);
            -1
        }
    }
}

/// Renderiza uma frase a partir de JSON (`ExplicitScore`) e retorna um buffer `f32` PCM.
/// Libere sempre o ponteiro retornado com `rvx_free_buffer(ptr, len)`.
#[unsafe(no_mangle)]
pub extern "C" fn rvx_render_phrase_json(
    bank_dir: *const c_char,
    phrase_json: *const c_char,
    out_len: *mut usize,
) -> *mut f32 {
    if bank_dir.is_null() || phrase_json.is_null() || out_len.is_null() {
        set_error("null argument passed to rvx_render_phrase_json");
        return std::ptr::null_mut();
    }

    let dir = match unsafe { CStr::from_ptr(bank_dir) }.to_str() {
        Ok(s) => s,
        Err(e) => {
            set_error(format!("invalid UTF-8 bank_dir: {e}"));
            return std::ptr::null_mut();
        }
    };

    let json = match unsafe { CStr::from_ptr(phrase_json) }.to_str() {
        Ok(s) => s,
        Err(e) => {
            set_error(format!("invalid UTF-8 phrase_json: {e}"));
            return std::ptr::null_mut();
        }
    };

    let voice = match load_or_get_voice(dir) {
        Ok(v) => v,
        Err(e) => {
            set_error(e);
            return std::ptr::null_mut();
        }
    };

    let score: ExplicitScore = match serde_json::from_str(json) {
        Ok(s) => s,
        Err(e) => {
            set_error(format!("failed to parse ExplicitScore JSON: {e}"));
            return std::ptr::null_mut();
        }
    };

    let phone_tree = match voice.phoneme_model() {
        Ok(t) => t,
        Err(e) => {
            set_error(format!("failed to load phoneme model: {e:?}"));
            return std::ptr::null_mut();
        }
    };

    let phrase = match score.prepare(phone_tree, voice.family, "english") {
        Ok(p) => p,
        Err(e) => {
            set_error(format!("failed to prepare phrase: {e:?}"));
            return std::ptr::null_mut();
        }
    };

    let result = match synthesize(&voice, None, &phrase, |_| Ok(())) {
        Ok(r) => r,
        Err(e) => {
            set_error(format!("synthesis failed: {e:?}"));
            return std::ptr::null_mut();
        }
    };

    let mut samples: Vec<f32> = result.audio.samples().to_vec();
    let len = samples.len();
    samples.shrink_to_fit();
    let boxed = samples.into_boxed_slice();
    let ptr = Box::into_raw(boxed) as *mut f32;
    unsafe {
        *out_len = len;
    }
    ptr
}

#[unsafe(no_mangle)]
pub extern "C" fn rvx_free_buffer(ptr: *mut f32, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    unsafe {
        let slice = std::ptr::slice_from_raw_parts_mut(ptr, len);
        drop(Box::from_raw(slice));
    }
}
