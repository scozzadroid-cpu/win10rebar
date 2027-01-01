// Chiede a Windows 10 i GPU upload heaps (ReBAR in D3D12) prima del primo dispositivo.
// Serve la Modalita' sviluppatore. Scritta per VODKA Native (larp.exe).
#![crate_type = "cdylib"]
use std::ffi::c_void;
use std::io::Write;
#[repr(C)] struct Guid(u32, u16, u16, [u8; 8]);
static HEAPS: Guid = Guid(0x45dc51f3, 0x767f, 0x4588, [0xb2, 0x06, 0x0b, 0xaa, 0x2b, 0x16, 0xfb, 0xae]);
#[link(name = "kernel32")] extern "system" {
    fn LoadLibraryExW(n: *const u16, f: *mut c_void, fl: u32) -> *mut c_void;
    fn GetProcAddress(m: *mut c_void, n: *const u8) -> *mut c_void;
    fn GetModuleHandleA(n: *const u8) -> *mut c_void;
    fn DisableThreadLibraryCalls(m: *mut c_void) -> i32;
}
type Enable = unsafe extern "system" fn(u32, *const Guid, *const c_void, *const u32) -> i32;
#[no_mangle] pub unsafe extern "system" fn Win10RebarAsk() -> i32 {
    let n: Vec<u16> = "d3d12.dll\0".encode_utf16().collect();
    let m = LoadLibraryExW(n.as_ptr(), std::ptr::null_mut(), 0x800); // solo System32
    if m.is_null() { return -1; }
    let p = GetProcAddress(m, b"D3D12EnableExperimentalFeatures\0".as_ptr());
    if p.is_null() { return -2; }
    let f: Enable = std::mem::transmute(p);
    f(1, &HEAPS, std::ptr::null(), std::ptr::null())
}
#[no_mangle] pub unsafe extern "system" fn DllMain(h: *mut c_void, r: u32, _: *mut c_void) -> i32 {
    if r == 1 {
        DisableThreadLibraryCalls(h);
        // solo nel motore Native, e solo se Direct3D 12 non e' ancora in uso (dopo, la richiesta toglierebbe la scheda al gioco)
        let nome = std::env::current_exe().ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
        if nome.as_deref() != Some("larp.exe") { return 1; }
        let hr = if GetModuleHandleA(b"D3D12Core.dll\0".as_ptr()).is_null() { Win10RebarAsk() } else { -3 };
        if let Ok(d) = std::env::var("TEMP") {
            if let Ok(mut f) = std::fs::File::create(format!("{d}\\win10rebar.log")) {
                let _ = writeln!(f, "pid {} EnableExperimentalFeatures 0x{:08x}", std::process::id(), hr as u32);
            }
        }
    }
    1
}
