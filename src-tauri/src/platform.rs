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

#[cfg(windows)]
pub use imp::{hide_overlay, make_overlay, show_overlay};
pub fn toggle_mic() -> Result<(), String> {
    imp::set_mic_mute(!imp::mic_muted()?)
}

#[cfg(target_os = "macos")]
pub use imp::key_code;
pub use imp::{ask_for_keyboard, can_press_keys, focused_app, focused_window, running_apps, wheel_reversed, lock, modifiers_down, mouse_down, open, restore_focus};

#[cfg(windows)]
mod imp {
    use windows::core::{w, BOOL, HSTRING, PWSTR};
    use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{eCapture, eMultimedia, eRender, EDataFlow, IMMDeviceEnumerator, MMDeviceEnumerator};
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    use windows::Win32::System::Shutdown::LockWorkStation;
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::*;

    /// Turns a window into a bare overlay: no title bar, and so no shadow, border or rounded
    /// corners from Windows, and no taskbar or Alt+Tab entry.
    ///
    /// Tauri puts its own styles back whenever it shows or hides a window, so an overlay must
    /// only be shown and hidden with the two functions below.
    pub fn make_overlay(window: HWND) {
        unsafe {
            let style = GetWindowLongPtrW(window, GWL_STYLE) as u32;
            let style = (style & !(WS_OVERLAPPEDWINDOW.0)) | WS_POPUP.0;
            SetWindowLongPtrW(window, GWL_STYLE, style as isize);
            let extended = GetWindowLongPtrW(window, GWL_EXSTYLE) as u32;
            let extended = (extended & !(WS_EX_APPWINDOW.0 | WS_EX_WINDOWEDGE.0)) | WS_EX_TOOLWINDOW.0;
            SetWindowLongPtrW(window, GWL_EXSTYLE, extended as isize);
            let keep = SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
            let _ = SetWindowPos(window, None, 0, 0, 0, 0, keep | SWP_FRAMECHANGED);
        }
    }

    pub fn show_overlay(window: HWND, x: i32, y: i32, side: i32) {
        unsafe {
            // Moving first lets the window adopt the new display's scale before it is sized.
            let _ = SetWindowPos(window, None, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            let _ = SetWindowPos(window, Some(HWND_TOPMOST), x, y, side, side, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        }
    }

    pub fn hide_overlay(window: HWND) {
        let keep = SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
        unsafe {
            let _ = SetWindowPos(window, None, 0, 0, 0, 0, keep | SWP_HIDEWINDOW);
        }
    }

    fn process_of(window: HWND) -> u32 {
        let mut id = 0;
        unsafe { GetWindowThreadProcessId(window, Some(&mut id)) };
        id
    }

    /// File name of the program that owns a window, e.g. "chrome.exe".
    fn program(window: HWND) -> Option<String> {
        let name = program_name(process_of(window))?;
        if !name.eq_ignore_ascii_case("ApplicationFrameHost.exe") {
            return Some(name);
        }
        // Store apps sit inside a shared host window; the app itself owns a child window.
        unsafe extern "system" fn visit(child: HWND, out: LPARAM) -> BOOL {
            let (host, found) = unsafe { &mut *(out.0 as *mut (u32, u32)) };
            let id = process_of(child);
            if id != *host {
                *found = id;
            }
            BOOL::from(id == *host)
        }
        let mut search = (process_of(window), 0u32);
        unsafe {
            let _ = EnumChildWindows(Some(window), Some(visit), LPARAM(&mut search as *mut _ as isize));
        }
        program_name(search.1)
    }

    fn program_name(process: u32) -> Option<String> {
        if process == 0 {
            return None;
        }
        let mut buffer = [0u16; 1024];
        let mut length = buffer.len() as u32;
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process).ok()?;
            let read = QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(buffer.as_mut_ptr()), &mut length);
            let _ = CloseHandle(handle);
            read.ok()?;
        }
        let path = String::from_utf16_lossy(&buffer[..length as usize]);
        path.rsplit('\\').next().map(str::to_string)
    }

    pub fn focused_app() -> Option<String> {
        program(unsafe { GetForegroundWindow() })
    }

    /// Programs with an ordinary window open.
    pub fn running_apps() -> Vec<String> {
        unsafe extern "system" fn visit(window: HWND, out: LPARAM) -> BOOL {
            unsafe {
                let tool = GetWindowLongW(window, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0;
                if IsWindowVisible(window).as_bool() && !tool && GetWindowTextLengthW(window) > 0 {
                    let apps = &mut *(out.0 as *mut Vec<String>);
                    apps.extend(program(window));
                }
            }
            BOOL::from(true)
        }
        let mut apps: Vec<String> = Vec::new();
        unsafe {
            let _ = EnumWindows(Some(visit), LPARAM(&mut apps as *mut _ as isize));
        }
        apps
    }

    /// Only macOS asks the user before an app may press keys.
    pub fn can_press_keys() -> bool {
        true
    }
    pub fn ask_for_keyboard() -> Result<(), String> {
        Ok(())
    }

    fn down(key: VIRTUAL_KEY) -> bool {
        unsafe { GetAsyncKeyState(key.0 as i32) < 0 }
    }
    pub fn modifiers_down() -> bool {
        [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN].into_iter().any(down)
    }
    /// Whether "down motion scrolls up" is on in Windows' mouse settings.
    pub fn wheel_reversed() -> bool {
        let mut value = 0u32;
        let mut size = 4u32;
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                w!("Control Panel\\Mouse"),
                w!("ReverseMouseWheelDirection"),
                RRF_RT_REG_DWORD,
                None,
                Some(&mut value as *mut u32 as *mut _),
                Some(&mut size),
            )
        };
        status.is_ok() && value == 1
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
    fn endpoint(flow: EDataFlow) -> Result<IAudioEndpointVolume, String> {
        unsafe {
            let devices: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(|e| e.message())?;
            let device = devices.GetDefaultAudioEndpoint(flow, eMultimedia).map_err(|e| e.message())?;
            device.Activate(CLSCTX_ALL, None).map_err(|e| e.message())
        }
    }
    pub fn volume() -> Result<(f32, bool), String> {
        let v = endpoint(eRender)?;
        unsafe {
            Ok((
                v.GetMasterVolumeLevelScalar().map_err(|e| e.message())?,
                v.GetMute().map_err(|e| e.message())?.as_bool(),
            ))
        }
    }
    pub fn set_volume(level: f32) -> Result<(), String> {
        unsafe { endpoint(eRender)?.SetMasterVolumeLevelScalar(level, std::ptr::null()).map_err(|e| e.message()) }
    }
    pub fn set_mute(mute: bool) -> Result<(), String> {
        unsafe { endpoint(eRender)?.SetMute(mute, std::ptr::null()).map_err(|e| e.message()) }
    }
    pub fn mic_muted() -> Result<bool, String> {
        unsafe { Ok(endpoint(eCapture)?.GetMute().map_err(|e| e.message())?.as_bool()) }
    }
    pub fn set_mic_mute(mute: bool) -> Result<(), String> {
        unsafe { endpoint(eCapture)?.SetMute(mute, std::ptr::null()).map_err(|e| e.message()) }
    }

    /// Windows ignores a simulated Win+L, so this has its own call.
    pub fn lock() -> Result<(), String> {
        unsafe { LockWorkStation().map_err(|e| e.message()) }
    }

    pub fn open(target: &str) -> Result<(), String> {
        let result = unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(target), None, None, SW_SHOWNORMAL) };
        // ShellExecute reports success as any value above 32.
        if result.0 as usize > 32 { Ok(()) } else { Err(format!("Windows couldn't open \"{target}\".")) }
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use objc2_app_kit::{NSApplicationActivationPolicy, NSWorkspace};
    use objc2_foundation::{NSDictionary, NSNumber, NSString};
    use std::ffi::c_void;
    use std::process::Command;

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventSourceFlagsState(state: i32) -> u64;
        fn CGEventSourceButtonState(state: i32, button: u32) -> bool;
    }

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> bool;
        fn AXIsProcessTrustedWithOptions(options: *const c_void) -> bool;
        static kAXTrustedCheckOptionPrompt: &'static NSString;
    }

    /// Whether the user has allowed this app under Accessibility, which pressing keys needs.
    pub fn can_press_keys() -> bool {
        unsafe { AXIsProcessTrusted() }
    }
    /// Has macOS add this app to its Accessibility list, then shows that list.
    pub fn ask_for_keyboard() -> Result<(), String> {
        let yes = NSNumber::new_bool(true);
        let trusted = unsafe {
            let options = NSDictionary::from_slices(&[kAXTrustedCheckOptionPrompt], &[&*yes]);
            // NSDictionary and CFDictionary are the same object.
            AXIsProcessTrustedWithOptions(&*options as *const _ as *const c_void)
        };
        if trusted {
            return Ok(());
        }
        run_open(&["x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"])
    }

    #[link(name = "Carbon", kind = "framework")]
    extern "C" {
        fn TISCopyCurrentKeyboardLayoutInputSource() -> *const c_void;
        fn TISGetInputSourceProperty(source: *const c_void, key: *const c_void) -> *const c_void;
        static kTISPropertyUnicodeKeyLayoutData: *const c_void;
        fn UCKeyTranslate(layout: *const u8, code: u16, action: u16, modifiers: u32, keyboard: u32, options: u32, dead: *mut u32, max: usize, length: *mut usize, text: *mut u16) -> i32;
        fn LMGetKbdType() -> u8;
        fn CFDataGetBytePtr(data: *const c_void) -> *const u8;
        fn CFRelease(object: *const c_void);
    }

    /// The key outside the number pad that types `wanted` without Shift on the current layout.
    /// Must run on the main thread.
    pub fn key_code(wanted: char) -> Option<u32> {
        const DISPLAY: u16 = 3;
        const NO_DEAD_KEYS: u32 = 1;
        unsafe {
            let source = TISCopyCurrentKeyboardLayoutInputSource();
            if source.is_null() {
                return None;
            }
            let data = TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData);
            let found = (!data.is_null())
                .then(|| {
                    // Codes 65 to 92 are the number pad, apart from the volume keys and two on Japanese keyboards.
                    (0..128u16).filter(|code| !(65..=92).contains(code)).find(|&code| {
                        let (mut dead, mut length, mut text) = (0, 0, [0u16; 4]);
                        let status = UCKeyTranslate(CFDataGetBytePtr(data), code, DISPLAY, 0, LMGetKbdType().into(), NO_DEAD_KEYS, &mut dead, text.len(), &mut length, text.as_mut_ptr());
                        status == 0 && String::from_utf16_lossy(&text[..length.min(4)]).chars().eq([wanted])
                    })
                })
                .flatten();
            CFRelease(source);
            found.map(u32::from)
        }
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
    const DEFAULT_INPUT: Address = Address { selector: code(b"dIn "), scope: code(b"glob"), element: 0 };
    const MIC_MUTE: Address = Address { selector: code(b"mute"), scope: code(b"inpt"), element: 0 };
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
    pub fn mic_muted() -> Result<bool, String> {
        let device: u32 = get(SYSTEM, &DEFAULT_INPUT)?;
        Ok(get::<u32>(device, &MIC_MUTE).map_err(|_| "This microphone can't be muted by apps.")? != 0)
    }
    pub fn set_mic_mute(mute: bool) -> Result<(), String> {
        let device: u32 = get(SYSTEM, &DEFAULT_INPUT)?;
        set(device, &MIC_MUTE, mute as u32).map_err(|_| "This microphone can't be muted by apps.".into())
    }

    pub fn lock() -> Result<(), String> {
        crate::keys::send(&crate::keys::parse_combo("Ctrl+Cmd+Q")?)
    }

    pub fn modifiers_down() -> bool {
        // Shift, Control, Option, Command.
        unsafe { CGEventSourceFlagsState(0) & 0x1E_0000 != 0 }
    }
    /// WebKit reports natural scrolling on each wheel event, so the ring page handles it.
    pub fn wheel_reversed() -> bool {
        false
    }
    pub fn mouse_down() -> bool {
        unsafe { CGEventSourceButtonState(0, 0) || CGEventSourceButtonState(0, 1) }
    }

    pub fn focused_app() -> Option<String> {
        let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
        Some(app.localizedName()?.to_string())
    }

    /// Apps that appear in the Dock.
    pub fn running_apps() -> Vec<String> {
        NSWorkspace::sharedWorkspace()
            .runningApplications()
            .iter()
            .filter(|a| a.activationPolicy() == NSApplicationActivationPolicy::Regular)
            .filter_map(|a| Some(a.localizedName()?.to_string()))
            .collect()
    }

    // The ring is a non-activating panel on macOS, so focus never moves.
    pub fn focused_window() -> isize {
        0
    }
    pub fn restore_focus(_: isize) {}

    pub fn open(target: &str) -> Result<(), String> {
        // A URL or path is opened directly; anything else is an app name.
        let direct = target.contains("://") || target.starts_with('/');
        run_open(&[if direct { "--" } else { "-a" }, target]).map_err(|_| format!("macOS couldn't open \"{target}\"."))
    }
    fn run_open(args: &[&str]) -> Result<(), String> {
        let output = Command::new("/usr/bin/open").args(args).output().map_err(|e| e.to_string())?;
        if output.status.success() { Ok(()) } else { Err("macOS couldn't open System Settings.".into()) }
    }
}
