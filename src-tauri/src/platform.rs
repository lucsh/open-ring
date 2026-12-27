//! The few things each OS does its own way.

pub fn volume_text() -> String {
    match imp::volume() {
        Ok((_, true)) => "Muted".into(),
        Ok((level, false)) => format!("{}%", (level * 100.0).round()),
        Err(_) => "No volume control".into(),
    }
}

pub fn step_volume(percent: f32) -> Result<(), String> {
    let (level, muted) = imp::volume()?;
    imp::set_volume((level + percent / 100.0).clamp(0.0, 1.0))?;
    if muted && percent > 0.0 {
        imp::set_mute(false)?;
    }
    Ok(())
}

pub fn toggle_mute() -> Result<(), String> {
    let (_, muted) = imp::volume()?;
    imp::set_mute(!muted)
}

pub use imp::{focused_window, modifiers_down, mouse_down, open, restore_focus};

#[cfg(windows)]
mod imp {
    use windows::core::{w, HSTRING};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, SetForegroundWindow, SW_SHOWNORMAL};

    fn down(key: VIRTUAL_KEY) -> bool {
        unsafe { GetAsyncKeyState(key.0 as i32) < 0 }
    }
    pub fn modifiers_down() -> bool {
        [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN].into_iter().any(down)
    }
    pub fn mouse_down() -> bool {
        [VK_LBUTTON, VK_RBUTTON].into_iter().any(down)
    }

    pub fn focused_window() -> isize {
        unsafe { GetForegroundWindow().0 as isize }
    }
    /// Clicking the ring shouldn't move focus, but shortcuts must never land in the wrong app.
    pub fn restore_focus(window: isize) {
        if window != 0 && focused_window() != window {
            unsafe {
                let _ = SetForegroundWindow(HWND(window as _));
            }
        }
    }

    // Looked up on every use, so it follows changes of the default output device.
    // COM is already initialised on the main thread, where these run.
    fn endpoint() -> Result<IAudioEndpointVolume, String> {
        unsafe {
            let devices: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(|e| e.message())?;
            let device = devices.GetDefaultAudioEndpoint(eRender, eMultimedia).map_err(|e| e.message())?;
            device.Activate(CLSCTX_ALL, None).map_err(|e| e.message())
        }
    }
    pub fn volume() -> Result<(f32, bool), String> {
        let v = endpoint()?;
        unsafe {
            Ok((
                v.GetMasterVolumeLevelScalar().map_err(|e| e.message())?,
                v.GetMute().map_err(|e| e.message())?.as_bool(),
            ))
        }
    }
    pub fn set_volume(level: f32) -> Result<(), String> {
        unsafe { endpoint()?.SetMasterVolumeLevelScalar(level, std::ptr::null()).map_err(|e| e.message()) }
    }
    pub fn set_mute(mute: bool) -> Result<(), String> {
        unsafe { endpoint()?.SetMute(mute, std::ptr::null()).map_err(|e| e.message()) }
    }

    pub fn open(target: &str) -> Result<(), String> {
        let result = unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(target), None, None, SW_SHOWNORMAL) };
        // ShellExecute reports success as any value above 32.
        if result.0 as usize > 32 { Ok(()) } else { Err(format!("Windows couldn't open \"{target}\".")) }
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use std::ffi::c_void;
    use std::process::Command;

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventSourceFlagsState(state: i32) -> u64;
        fn CGEventSourceButtonState(state: i32, button: u32) -> bool;
    }

    #[repr(C)]
    struct Address {
        selector: u32,
        scope: u32,
        element: u32,
    }
    #[link(name = "CoreAudio", kind = "framework")]
    extern "C" {
        fn AudioObjectGetPropertyData(object: u32, address: *const Address, qualifier_size: u32, qualifier: *const c_void, size: *mut u32, data: *mut c_void) -> i32;
        fn AudioObjectSetPropertyData(object: u32, address: *const Address, qualifier_size: u32, qualifier: *const c_void, size: u32, data: *const c_void) -> i32;
    }

    const fn code(s: &[u8; 4]) -> u32 {
        u32::from_be_bytes(*s)
    }
    const SYSTEM: u32 = 1;
    const DEFAULT_OUTPUT: Address = Address { selector: code(b"dOut"), scope: code(b"glob"), element: 0 };
    const VOLUME: Address = Address { selector: code(b"vmvc"), scope: code(b"outp"), element: 0 };
    const MUTE: Address = Address { selector: code(b"mute"), scope: code(b"outp"), element: 0 };

    // Every property used here is a plain 32-bit value.
    fn get<T: Copy + Default>(object: u32, address: &Address) -> Result<T, String> {
        let mut value = T::default();
        let mut size = std::mem::size_of::<T>() as u32;
        let status = unsafe {
            AudioObjectGetPropertyData(object, address, 0, std::ptr::null(), &mut size, &mut value as *mut T as *mut c_void)
        };
        if status == 0 { Ok(value) } else { Err("This output has no volume control.".into()) }
    }
    fn set<T: Copy>(object: u32, address: &Address, value: T) -> Result<(), String> {
        let status = unsafe {
            AudioObjectSetPropertyData(object, address, 0, std::ptr::null(), std::mem::size_of::<T>() as u32, &value as *const T as *const c_void)
        };
        if status == 0 { Ok(()) } else { Err("This output has no volume control.".into()) }
    }
    fn output() -> Result<u32, String> {
        get(SYSTEM, &DEFAULT_OUTPUT)
    }

    pub fn volume() -> Result<(f32, bool), String> {
        let device = output()?;
        Ok((get::<f32>(device, &VOLUME)?, get::<u32>(device, &MUTE).unwrap_or(0) != 0))
    }
    pub fn set_volume(level: f32) -> Result<(), String> {
        set(output()?, &VOLUME, level)
    }
    pub fn set_mute(mute: bool) -> Result<(), String> {
        set(output()?, &MUTE, mute as u32)
    }

    pub fn modifiers_down() -> bool {
        // Shift, Control, Option, Command.
        unsafe { CGEventSourceFlagsState(0) & 0x1E_0000 != 0 }
    }
    pub fn mouse_down() -> bool {
        unsafe { CGEventSourceButtonState(0, 0) || CGEventSourceButtonState(0, 1) }
    }

    // The ring is a non-activating panel on macOS, so focus never moves.
    pub fn focused_window() -> isize {
        0
    }
    pub fn restore_focus(_: isize) {}

    pub fn open(target: &str) -> Result<(), String> {
        let mut command = Command::new("/usr/bin/open");
        // A URL or path is opened directly; anything else is an app name.
        if target.contains("://") || target.starts_with('/') {
            command.arg("--").arg(target);
        } else {
            command.arg("-a").arg(target);
        }
        let output = command.output().map_err(|e| e.to_string())?;
        if output.status.success() { Ok(()) } else { Err(format!("macOS couldn't open \"{target}\".")) }
    }
}
