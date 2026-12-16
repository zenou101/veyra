#![allow(clippy::missing_transmute_annotations)]
//! Windows implementation of [`Host`]: named event, process wait, named mutex and
//! `ChangeDisplaySettingsExW`. Every handle is owned by an RAII wrapper.

use crate::guard::{Host, RestoreResult, WaitOutcome};
use crate::logfmt;
use crate::snapshot::DisplayState;
use std::io::Write;
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ACCESS_DENIED, HANDLE, WAIT_ABANDONED, WAIT_FAILED,
    WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::System::Threading::{
    CreateMutexW, OpenEventW, OpenProcess, ReleaseMutex, WaitForMultipleObjects,
    WaitForSingleObject,
};
use windows_sys::Win32::System::Time::GetTimeZoneInformation;

/// `user32` is resolved lazily, only when a restore is actually needed. Linking it statically makes
/// the process a GUI process at load time, which was measured to stall the launcher's
/// `Process.Start` for roughly the length of the guard's wait. The guard has no window or message loop.
type EnumFn = unsafe extern "system" fn(*const u16, u32, *mut DEVMODEW, u32) -> i32;
type ChangeFn = unsafe extern "system" fn(
    *const u16,
    *const DEVMODEW,
    *mut core::ffi::c_void,
    u32,
    *const core::ffi::c_void,
) -> i32;

fn user32_fns() -> Option<(EnumFn, ChangeFn)> {
    let lib = wide("user32.dll");
    // SAFETY: NUL-terminated names; the function pointers have the documented signatures.
    unsafe {
        let module = LoadLibraryW(lib.as_ptr());
        if module.is_null() {
            return None;
        }
        let e = GetProcAddress(module, c"EnumDisplaySettingsExW".as_ptr().cast())?;
        let c = GetProcAddress(module, c"ChangeDisplaySettingsExW".as_ptr().cast())?;
        Some((
            std::mem::transmute::<_, EnumFn>(e),
            std::mem::transmute::<_, ChangeFn>(c),
        ))
    }
}

const SYNCHRONIZE: u32 = 0x0010_0000;
const MUTEX_NAME: &str = "Local\\Veyra.DisplayChange";
const TIME_ZONE_ID_STANDARD: u32 = 1;
const TIME_ZONE_ID_DAYLIGHT: u32 = 2;

struct Owned(HANDLE);
impl Drop for Owned {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: the handle was returned by the OS and is closed exactly once.
            unsafe { CloseHandle(self.0) };
        }
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn log_path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    Some(
        std::path::Path::new(&base)
            .join("Veyra")
            .join("logs")
            .join("display-guard.log"),
    )
}

/// Appends one line. The guard must keep working when logging is impossible, so failures are ignored.
pub fn log_line(message: &str) {
    let Some(path) = log_path() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    // SAFETY: both calls only write into the structs passed in.
    let (stamp, offset) = unsafe {
        let mut st = std::mem::zeroed();
        GetLocalTime(&mut st);
        let mut tz = std::mem::zeroed();
        let id = GetTimeZoneInformation(&mut tz);
        let bias = tz.Bias
            + match id {
                TIME_ZONE_ID_STANDARD => tz.StandardBias,
                TIME_ZONE_ID_DAYLIGHT => tz.DaylightBias,
                _ => 0,
            };
        (
            (
                st.wYear,
                st.wMonth,
                st.wDay,
                st.wHour,
                st.wMinute,
                st.wSecond,
                st.wMilliseconds,
            ),
            -bias,
        )
    };
    let line = logfmt::format_line(stamp, offset, message);
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "{line}\r");
    }
}

pub struct WinHost {
    confirm: Option<Owned>,
    process: Option<Owned>,
    mutex: Option<Owned>,
}

impl WinHost {
    pub fn new() -> Self {
        WinHost {
            confirm: None,
            process: None,
            mutex: None,
        }
    }
}

impl Default for WinHost {
    fn default() -> Self {
        Self::new()
    }
}

impl Host for WinHost {
    fn log(&mut self, message: &str) {
        log_line(message);
    }

    fn open_confirm(&mut self, name: &str) -> bool {
        let name = wide(name);
        // SAFETY: `name` is NUL-terminated and outlives the call.
        let handle = unsafe { OpenEventW(SYNCHRONIZE, 0, name.as_ptr()) };
        if handle.is_null() {
            return false;
        }
        self.confirm = Some(Owned(handle));
        true
    }

    fn open_process(&mut self, pid: u32) -> bool {
        // SAFETY: plain OS call; a null result means the process is gone or inaccessible.
        let handle = unsafe { OpenProcess(SYNCHRONIZE, 0, pid) };
        if handle.is_null() {
            return false;
        }
        self.process = Some(Owned(handle));
        true
    }

    fn wait(&mut self, timeout_ms: u32) -> WaitOutcome {
        let (Some(confirm), Some(process)) = (&self.confirm, &self.process) else {
            return WaitOutcome::Failed;
        };
        let handles = [confirm.0, process.0];
        // SAFETY: both handles are valid and owned for the call. When several are signalled the
        // lowest index wins, so a confirmation beats the app exiting.
        let result = unsafe { WaitForMultipleObjects(2, handles.as_ptr(), 0, timeout_ms) };
        match result {
            r if r == WAIT_OBJECT_0 => WaitOutcome::Confirmed,
            r if r == WAIT_OBJECT_0 + 1 => WaitOutcome::ProcessExited,
            r if r == WAIT_TIMEOUT => WaitOutcome::TimedOut,
            _ => WaitOutcome::Failed,
        }
    }

    fn is_confirmed(&mut self) -> bool {
        match &self.confirm {
            // SAFETY: valid owned handle.
            Some(h) => (unsafe { WaitForSingleObject(h.0, 0) }) == WAIT_OBJECT_0,
            None => false,
        }
    }

    fn acquire_display_lock(&mut self, timeout_ms: u32) -> Result<(), String> {
        let name = wide(MUTEX_NAME);
        // SAFETY: `name` is NUL-terminated; the returned handle is wrapped immediately.
        let handle = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
        if handle.is_null() {
            let code = unsafe { GetLastError() };
            let why = if code == ERROR_ACCESS_DENIED {
                "access denied".to_string()
            } else {
                format!("error {code}")
            };
            return Err(format!(
                "The display change lock could not be created: {why}"
            ));
        }
        let owned = Owned(handle);
        // SAFETY: valid handle.
        let wait = unsafe { WaitForSingleObject(owned.0, timeout_ms) };
        // An abandoned mutex (previous owner died) is ours now, exactly as in the C# guard.
        if wait == WAIT_OBJECT_0 || wait == WAIT_ABANDONED {
            self.mutex = Some(owned);
            Ok(())
        } else if wait == WAIT_TIMEOUT || wait == WAIT_FAILED {
            Err("Another display change is already in progress. Wait for it to finish.".to_string())
        } else {
            Err(format!("unexpected wait result {wait}"))
        }
    }

    fn release_display_lock(&mut self) {
        if let Some(m) = self.mutex.take() {
            // SAFETY: this thread owns the mutex it acquired above.
            unsafe { ReleaseMutex(m.0) };
        }
    }

    fn restore(&mut self, state: &DisplayState) -> RestoreResult {
        let name = state.gdi_device_name.as_deref().unwrap_or("");
        let wname = wide(name);
        let Some((enum_settings, change_settings)) = user32_fns() else {
            return fail("user32.dll could not be loaded, so nothing was changed.".to_string());
        };
        // SAFETY: DEVMODEW is plain data; dmSize is set before use as the API requires.
        unsafe {
            let mut dm: DEVMODEW = std::mem::zeroed();
            dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
            if enum_settings(wname.as_ptr(), ENUM_CURRENT_SETTINGS, &mut dm, 0) == 0 {
                // The device may have been removed. Never invent a substitute mode.
                return fail(format!(
                    "The display {name} is not present, so its previous mode could not be restored."
                ));
            }

            dm.dmPelsWidth = state.width as u32;
            dm.dmPelsHeight = state.height as u32;
            dm.dmDisplayFrequency = state.refresh_rate as u32;
            dm.dmBitsPerPel = state.bits_per_pixel as u32;
            dm.Anonymous1.Anonymous2.dmPosition.x = state.position_x;
            dm.Anonymous1.Anonymous2.dmPosition.y = state.position_y;
            dm.Anonymous1.Anonymous2.dmDisplayOrientation = state.orientation as u32;
            dm.Anonymous1.Anonymous2.dmDisplayFixedOutput = state.display_fixed_output as u32;
            dm.dmFields = DM_PELSWIDTH
                | DM_PELSHEIGHT
                | DM_DISPLAYFREQUENCY
                | DM_BITSPERPEL
                | DM_POSITION
                | DM_DISPLAYORIENTATION
                | DM_DISPLAYFIXEDOUTPUT;

            let status = change_settings(
                wname.as_ptr(),
                &dm,
                std::ptr::null_mut(),
                CDS_UPDATEREGISTRY,
                std::ptr::null(),
            );
            match status {
                DISP_CHANGE_SUCCESSFUL => RestoreResult {
                    success: true,
                    message: format!(
                        "{name} restored to {}×{} @ {} Hz.",
                        state.width, state.height, state.refresh_rate
                    ),
                },
                DISP_CHANGE_BADMODE => fail(format!(
                    "{name} no longer supports its previous mode; nothing was changed."
                )),
                code => fail(format!("Restoring {name} failed (code {code}).")),
            }
        }
    }

    fn delete_file(&mut self, path: &str) -> Result<(), String> {
        match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}

fn fail(message: String) -> RestoreResult {
    RestoreResult {
        success: false,
        message,
    }
}
