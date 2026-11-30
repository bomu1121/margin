//! Windows per-app audio volume.
//!
//! Bilibili's embedded player does not expose a usable volume API, so the
//! video dock controls the WebView2 audio sessions that belong to this app.
//! Only sessions whose process tree reaches the running yebian process are
//! touched; other WebView2 apps keep their own volume.

#[cfg(windows)]
mod platform {
    use std::collections::HashMap;
    use std::ptr;

    use windows::core::Interface;
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Media::Audio::{
        eConsole, eRender, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
        ISimpleAudioVolume, MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    struct ComGuard {
        initialized: bool,
    }

    impl ComGuard {
        fn new() -> Self {
            // Tauri may already have initialized COM on this thread. Only
            // balance CoUninitialize when this call actually joined a COM
            // apartment (S_FALSE is still a successful join).
            let initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
            Self { initialized }
        }
    }

    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.initialized {
                unsafe { CoUninitialize() };
            }
        }
    }

    fn parent_map() -> HashMap<u32, u32> {
        let mut parents = HashMap::new();
        let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
            return parents;
        };
        if snapshot == HANDLE::default() {
            return parents;
        }
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut ok = unsafe { Process32FirstW(snapshot, &mut entry) }.is_ok();
        while ok {
            parents.insert(entry.th32ProcessID, entry.th32ParentProcessID);
            ok = unsafe { Process32NextW(snapshot, &mut entry) }.is_ok();
        }
        let _ = unsafe { CloseHandle(snapshot) };
        parents
    }

    fn belongs_to_app(pid: u32, app_pid: u32, parents: &HashMap<u32, u32>) -> bool {
        let mut current = pid;
        for _ in 0..12 {
            if current == app_pid {
                return true;
            }
            let Some(parent) = parents.get(&current).copied() else {
                return false;
            };
            if parent == 0 || parent == current {
                return false;
            }
            current = parent;
        }
        false
    }

    pub fn set_volume(value: f32) -> Result<(), String> {
        let value = value.clamp(0.0, 1.0);
        let _com = ComGuard::new();
        let parents = parent_map();
        let app_pid = std::process::id();
        let enumerator: IMMDeviceEnumerator =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
                .map_err(|error| format!("音频设备不可用：{error}"))?;
        let device = unsafe { enumerator.GetDefaultAudioEndpoint(eRender, eConsole) }
            .map_err(|error| format!("默认播放设备不可用：{error}"))?;
        let manager: IAudioSessionManager2 = unsafe { device.Activate(CLSCTX_ALL, None) }
            .map_err(|error| format!("音频会话管理器不可用：{error}"))?;
        let sessions = unsafe { manager.GetSessionEnumerator() }
            .map_err(|error| format!("音频会话不可用：{error}"))?;
        let count = unsafe { sessions.GetCount() }.map_err(|error| error.to_string())?;
        let mut changed = 0usize;
        for index in 0..count {
            let Ok(control) = (unsafe { sessions.GetSession(index) }) else {
                continue;
            };
            let Ok(control2) = control.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let Ok(pid) = (unsafe { control2.GetProcessId() }) else {
                continue;
            };
            if pid == 0 || !belongs_to_app(pid, app_pid, &parents) {
                continue;
            }
            let Ok(volume) = control.cast::<ISimpleAudioVolume>() else {
                continue;
            };
            if unsafe { volume.SetMasterVolume(value, ptr::null()) }.is_ok() {
                changed += 1;
            }
        }
        if changed == 0 {
            // No audio session yet (video not started). This is not fatal; the
            // dock retries when the player finishes loading.
            return Ok(());
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod platform {
    pub fn set_volume(_value: f32) -> Result<(), String> {
        Err("应用音量控制目前只支持 Windows".into())
    }
}

pub fn set_app_volume(value: f32) -> Result<(), String> {
    platform::set_volume(value)
}
