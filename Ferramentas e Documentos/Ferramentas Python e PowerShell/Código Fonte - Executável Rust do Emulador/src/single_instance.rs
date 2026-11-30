use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, MessageBoxW, SetForegroundWindow, ShowWindow, MB_ICONWARNING, MB_OK, SW_RESTORE,
};

pub struct SingleInstanceGuard {
    handles: Vec<HANDLE>,
}

impl SingleInstanceGuard {
    /// Acquires system-wide single-instance mutexes without leaking any OS handle.
    /// If another instance is already running, focuses its window, notifies the user,
    /// closes any acquired handles, and returns `None`.
    pub fn acquire(title: &str) -> Option<Self> {
        let wide_title: Vec<u16> = OsStr::new(title)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        let mutex_names = [
            "Global\\AionClassicEmu_Global_SingleInstance_Mutex",
            "Local\\AionClassicEmu_Local_SingleInstance_Mutex",
        ];

        let mut acquired_handles: Vec<HANDLE> = Vec::with_capacity(mutex_names.len());
        let mut mutex_conflict = false;

        for m_name in &mutex_names {
            let wide_name: Vec<u16> = OsStr::new(m_name)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();

            unsafe {
                let handle = CreateMutexW(std::ptr::null(), 1, wide_name.as_ptr());
                if !handle.is_null() {
                    if GetLastError() == ERROR_ALREADY_EXISTS {
                        CloseHandle(handle);
                        mutex_conflict = true;
                        break;
                    } else {
                        acquired_handles.push(handle);
                    }
                }
            }
        }

        if mutex_conflict {
            for h in acquired_handles {
                if !h.is_null() {
                    unsafe { CloseHandle(h) };
                }
            }

            unsafe {
                let hwnd = FindWindowW(std::ptr::null(), wide_title.as_ptr());
                if !hwnd.is_null() {
                    ShowWindow(hwnd, SW_RESTORE);
                    SetForegroundWindow(hwnd);
                }

                let wide_msg: Vec<u16> = OsStr::new(
                    "O Aion Classic - EMULADOR já está em execução neste computador!\n\nVerifique a barra de tarefas ou a bandeja do sistema.",
                )
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();

                MessageBoxW(
                    std::ptr::null_mut(),
                    wide_msg.as_ptr(),
                    wide_title.as_ptr(),
                    MB_OK | MB_ICONWARNING,
                );
            }

            return None;
        }

        if acquired_handles.is_empty() {
            None
        } else {
            Some(Self {
                handles: acquired_handles,
            })
        }
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        for h in self.handles.drain(..) {
            if !h.is_null() {
                unsafe {
                    CloseHandle(h);
                }
            }
        }
    }
}
