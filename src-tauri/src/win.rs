//! Thin Win32 helpers (raw FFI, no extra crates):
//! cursor position, ALT key state, TCP owner PIDs, process names and the
//! Windows Credential Manager (used for the Google refresh token).

#[cfg(windows)]
mod ffi {
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Debug, Default, Clone, Copy)]
    pub struct Point {
        pub x: i32,
        pub y: i32,
    }

    #[repr(C)]
    #[derive(Debug, Default, Clone, Copy)]
    pub struct FileTime {
        pub low: u32,
        pub high: u32,
    }

    /// `CREDENTIALW` from wincred.h.
    #[repr(C)]
    pub struct CredentialW {
        pub flags: u32,
        pub kind: u32,
        pub target_name: *mut u16,
        pub comment: *mut u16,
        pub last_written: FileTime,
        pub credential_blob_size: u32,
        pub credential_blob: *mut u8,
        pub persist: u32,
        pub attribute_count: u32,
        pub attributes: *mut c_void,
        pub target_alias: *mut u16,
        pub user_name: *mut u16,
    }

    #[link(name = "user32")]
    extern "system" {
        pub fn GetCursorPos(point: *mut Point) -> i32;
        pub fn GetAsyncKeyState(vkey: i32) -> i16;
    }

    #[link(name = "iphlpapi")]
    extern "system" {
        pub fn GetExtendedTcpTable(
            table: *mut c_void,
            size: *mut u32,
            order: i32,
            af: u32,
            class: i32,
            reserved: u32,
        ) -> u32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        pub fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        pub fn QueryFullProcessImageNameW(
            process: *mut c_void,
            flags: u32,
            name: *mut u16,
            size: *mut u32,
        ) -> i32;
        pub fn CloseHandle(handle: *mut c_void) -> i32;
    }

    #[link(name = "advapi32")]
    extern "system" {
        pub fn CredWriteW(credential: *const CredentialW, flags: u32) -> i32;
        pub fn CredReadW(
            target: *const u16,
            kind: u32,
            flags: u32,
            credential: *mut *mut CredentialW,
        ) -> i32;
        pub fn CredDeleteW(target: *const u16, kind: u32, flags: u32) -> i32;
        pub fn CredFree(buffer: *mut c_void);
    }
}

#[cfg(windows)]
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Cursor position in physical screen pixels.
#[cfg(windows)]
pub fn cursor_pos() -> Option<(i32, i32)> {
    let mut p = ffi::Point::default();
    let ok = unsafe { ffi::GetCursorPos(&mut p) };
    if ok != 0 {
        Some((p.x, p.y))
    } else {
        None
    }
}

#[cfg(not(windows))]
pub fn cursor_pos() -> Option<(i32, i32)> {
    None
}

/// `true` while ALT is held (temporarily unlocks ghost mode).
#[cfg(windows)]
pub fn alt_down() -> bool {
    const VK_MENU: i32 = 0x12;
    (unsafe { ffi::GetAsyncKeyState(VK_MENU) } as u16 & 0x8000) != 0
}

#[cfg(not(windows))]
pub fn alt_down() -> bool {
    false
}

/// Reads one `GetExtendedTcpTable` (TCP_TABLE_OWNER_PID_CONNECTIONS) as u32 words.
#[cfg(windows)]
fn tcp_table(af: u32) -> Vec<u32> {
    const TCP_TABLE_OWNER_PID_CONNECTIONS: i32 = 4;
    const ERROR_INSUFFICIENT_BUFFER: u32 = 122;
    let mut size: u32 = 0;
    let first = unsafe {
        ffi::GetExtendedTcpTable(
            std::ptr::null_mut(),
            &mut size,
            0,
            af,
            TCP_TABLE_OWNER_PID_CONNECTIONS,
            0,
        )
    };
    if first != ERROR_INSUFFICIENT_BUFFER && first != 0 {
        return Vec::new();
    }
    for _ in 0..3 {
        let words = (size as usize + 3) / 4 + 16;
        let mut buf: Vec<u32> = vec![0; words];
        let mut cap = (words * 4) as u32;
        let rc = unsafe {
            ffi::GetExtendedTcpTable(
                buf.as_mut_ptr() as *mut std::ffi::c_void,
                &mut cap,
                0,
                af,
                TCP_TABLE_OWNER_PID_CONNECTIONS,
                0,
            )
        };
        if rc == 0 {
            return buf;
        }
        if rc != ERROR_INSUFFICIENT_BUFFER {
            return Vec::new();
        }
        size = cap;
    }
    Vec::new()
}

/// PIDs that own an ESTABLISHED TCP connection (IPv4 + IPv6). No admin rights needed.
#[cfg(windows)]
pub fn established_pids() -> std::collections::HashSet<u32> {
    const AF_INET: u32 = 2;
    const AF_INET6: u32 = 23;
    const MIB_TCP_STATE_ESTAB: u32 = 5;
    let mut out = std::collections::HashSet::new();

    // MIB_TCPROW_OWNER_PID = 6 u32: state, local addr, local port, remote addr, remote port, pid
    let v4 = tcp_table(AF_INET);
    if let Some(&n) = v4.first() {
        for i in 0..n as usize {
            let base = 1 + i * 6;
            if base + 5 >= v4.len() {
                break;
            }
            if v4[base] == MIB_TCP_STATE_ESTAB {
                out.insert(v4[base + 5]);
            }
        }
    }
    // MIB_TCP6ROW_OWNER_PID = 14 u32: local addr[4], scope, port, remote addr[4], scope, port, state, pid
    let v6 = tcp_table(AF_INET6);
    if let Some(&n) = v6.first() {
        for i in 0..n as usize {
            let base = 1 + i * 14;
            if base + 13 >= v6.len() {
                break;
            }
            if v6[base + 12] == MIB_TCP_STATE_ESTAB {
                out.insert(v6[base + 13]);
            }
        }
    }
    out
}

#[cfg(not(windows))]
pub fn established_pids() -> std::collections::HashSet<u32> {
    std::collections::HashSet::new()
}

/// Executable name without `.exe` (e.g. `chrome`, `Code`).
#[cfg(windows)]
pub fn process_name(pid: u32) -> Option<String> {
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    let handle = unsafe { ffi::OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return None;
    }
    let mut buf = [0u16; 1024];
    let mut size = buf.len() as u32;
    let ok = unsafe { ffi::QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut size) };
    unsafe {
        ffi::CloseHandle(handle);
    }
    if ok == 0 || size == 0 {
        return None;
    }
    let path = String::from_utf16_lossy(&buf[..(size as usize).min(buf.len())]);
    let file = path.rsplit(['\\', '/']).next()?.to_string();
    let name = if file.to_lowercase().ends_with(".exe") {
        file[..file.len() - 4].to_string()
    } else {
        file
    };
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

#[cfg(not(windows))]
pub fn process_name(_pid: u32) -> Option<String> {
    None
}

// ------------------------------------------------------- credential manager

#[cfg(windows)]
const CRED_TYPE_GENERIC: u32 = 1;
#[cfg(windows)]
const CRED_PERSIST_LOCAL_MACHINE: u32 = 2;

/// Stores a secret in Windows Credential Manager (generic credential).
#[cfg(windows)]
pub fn cred_write(target: &str, secret: &str) -> Result<(), String> {
    let mut target_w = wide(target);
    let mut user_w = wide("island");
    let mut blob = secret.as_bytes().to_vec();
    if blob.len() > 2560 {
        return Err("secret_too_large".into());
    }
    let cred = ffi::CredentialW {
        flags: 0,
        kind: CRED_TYPE_GENERIC,
        target_name: target_w.as_mut_ptr(),
        comment: std::ptr::null_mut(),
        last_written: ffi::FileTime::default(),
        credential_blob_size: blob.len() as u32,
        credential_blob: blob.as_mut_ptr(),
        persist: CRED_PERSIST_LOCAL_MACHINE,
        attribute_count: 0,
        attributes: std::ptr::null_mut(),
        target_alias: std::ptr::null_mut(),
        user_name: user_w.as_mut_ptr(),
    };
    let ok = unsafe { ffi::CredWriteW(&cred, 0) };
    if ok == 0 {
        Err("credential_write_failed".into())
    } else {
        Ok(())
    }
}

#[cfg(windows)]
pub fn cred_read(target: &str) -> Option<String> {
    let target_w = wide(target);
    let mut p: *mut ffi::CredentialW = std::ptr::null_mut();
    let ok = unsafe { ffi::CredReadW(target_w.as_ptr(), CRED_TYPE_GENERIC, 0, &mut p) };
    if ok == 0 || p.is_null() {
        return None;
    }
    let secret = unsafe {
        let c = &*p;
        if c.credential_blob.is_null() || c.credential_blob_size == 0 {
            String::new()
        } else {
            let bytes =
                std::slice::from_raw_parts(c.credential_blob, c.credential_blob_size as usize);
            String::from_utf8_lossy(bytes).into_owned()
        }
    };
    unsafe {
        ffi::CredFree(p as *mut std::ffi::c_void);
    }
    if secret.is_empty() {
        None
    } else {
        Some(secret)
    }
}

#[cfg(windows)]
pub fn cred_delete(target: &str) {
    let target_w = wide(target);
    unsafe {
        ffi::CredDeleteW(target_w.as_ptr(), CRED_TYPE_GENERIC, 0);
    }
}

// Non-Windows fallback (development only): keeps secrets in memory.
#[cfg(not(windows))]
static MEMORY_STORE: std::sync::Mutex<Vec<(String, String)>> = std::sync::Mutex::new(Vec::new());

#[cfg(not(windows))]
pub fn cred_write(target: &str, secret: &str) -> Result<(), String> {
    let mut store = MEMORY_STORE.lock().map_err(|e| e.to_string())?;
    store.retain(|(t, _)| t != target);
    store.push((target.to_string(), secret.to_string()));
    Ok(())
}

#[cfg(not(windows))]
pub fn cred_read(target: &str) -> Option<String> {
    let store = MEMORY_STORE.lock().ok()?;
    store
        .iter()
        .find(|(t, _)| t == target)
        .map(|(_, s)| s.clone())
}

#[cfg(not(windows))]
pub fn cred_delete(target: &str) {
    if let Ok(mut store) = MEMORY_STORE.lock() {
        store.retain(|(t, _)| t != target);
    }
}
