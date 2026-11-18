//! Ctrl+J in `bulk find`: go to a folder in the shell that started bulk. A program
//! can't change its shell's folder, but it shares the shell's console, so bulk
//! types the `cd` into the console's input as it quits and the shell runs it,
//! as if you had typed it. Needs no setup in the shell.

use windows_sys::Win32::Foundation::{
    CloseHandle, GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::Win32::System::Console::{
    FlushConsoleInputBuffer, INPUT_RECORD, INPUT_RECORD_0, KEY_EVENT, KEY_EVENT_RECORD,
    KEY_EVENT_RECORD_0, SHIFT_PRESSED, WriteConsoleInputW,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_RETURN, VkKeyScanW};

use std::io::IsTerminal;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Cmd,
    PowerShell,
    Posix,
}

pub fn jump(dir: &str) -> anyhow::Result<()> {
    // Only at a prompt: with output piped or captured, `cd "$(bulk find -j)"`
    // and the like get the folder instead.
    let shell = std::io::stdout()
        .is_terminal()
        .then(parent)
        .flatten()
        .and_then(|name| shell_of(&name));
    if let Some(shell) = shell
        && type_in(&command(shell, dir))
    {
        return Ok(());
    }
    println!("{dir}");
    Ok(())
}

pub fn shell_of(exe: &str) -> Option<Kind> {
    match exe.to_ascii_lowercase().as_str() {
        "cmd.exe" => Some(Kind::Cmd),
        "powershell.exe" | "pwsh.exe" => Some(Kind::PowerShell),
        "bash.exe" | "zsh.exe" | "sh.exe" => Some(Kind::Posix),
        _ => None,
    }
}

pub fn command(shell: Kind, dir: &str) -> String {
    match shell {
        Kind::Cmd => format!("cd /d \"{dir}\""),
        Kind::PowerShell => format!("cd -LiteralPath '{}'", dir.replace('\'', "''")),
        Kind::Posix => format!("cd '{}'", dir.replace('\'', r"'\''")),
    }
}

/// The program that started bulk, e.g. "pwsh.exe".
fn parent() -> Option<String> {
    let mut procs = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut e = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut more = Process32FirstW(snap, &mut e) != 0;
        while more {
            let len = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(0);
            procs.push((
                e.th32ProcessID,
                e.th32ParentProcessID,
                String::from_utf16_lossy(&e.szExeFile[..len]),
            ));
            more = Process32NextW(snap, &mut e) != 0;
        }
        CloseHandle(snap);
    }
    let me = unsafe { GetCurrentProcessId() };
    let up = procs.iter().find(|p| p.0 == me)?.1;
    procs.into_iter().find(|p| p.0 == up).map(|p| p.2)
}

/// Put `text` and Enter in the console's input, replacing anything typed ahead.
fn type_in(text: &str) -> bool {
    let name: Vec<u16> = "CONIN$".encode_utf16().chain([0]).collect();
    let key = |down: bool, vk: u16, ch: u16, state: u32| INPUT_RECORD {
        EventType: KEY_EVENT as u16,
        Event: INPUT_RECORD_0 {
            KeyEvent: KEY_EVENT_RECORD {
                bKeyDown: down as i32,
                wRepeatCount: 1,
                wVirtualKeyCode: vk,
                wVirtualScanCode: 0,
                uChar: KEY_EVENT_RECORD_0 { UnicodeChar: ch },
                dwControlKeyState: state,
            },
        },
    };
    let mut keys = Vec::new();
    for ch in text.encode_utf16() {
        let scan = unsafe { VkKeyScanW(ch) };
        let (vk, state) = if scan == -1 {
            (0, 0)
        } else {
            let shift = (scan as u16 >> 8) & 1 != 0;
            (scan as u16 & 0xff, if shift { SHIFT_PRESSED } else { 0 })
        };
        keys.push(key(true, vk, ch, state));
        keys.push(key(false, vk, ch, state));
    }
    keys.push(key(true, VK_RETURN, '\r' as u16, 0));
    keys.push(key(false, VK_RETURN, '\r' as u16, 0));

    unsafe {
        let h = CreateFileW(
            name.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        );
        if h == INVALID_HANDLE_VALUE {
            return false;
        }
        FlushConsoleInputBuffer(h);
        let mut wrote = 0;
        let ok = WriteConsoleInputW(h, keys.as_ptr(), keys.len() as u32, &mut wrote) != 0
            && wrote as usize == keys.len();
        CloseHandle(h);
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_the_folder_for_each_shell() {
        assert_eq!(shell_of("PWSH.EXE"), Some(Kind::PowerShell));
        assert_eq!(shell_of("explorer.exe"), None);
        let dir = r"C:\it's & (x) [1]";
        assert_eq!(command(Kind::Cmd, dir), r#"cd /d "C:\it's & (x) [1]""#);
        assert_eq!(
            command(Kind::PowerShell, dir),
            r"cd -LiteralPath 'C:\it''s & (x) [1]'"
        );
        assert_eq!(command(Kind::Posix, dir), r"cd 'C:\it'\''s & (x) [1]'");
    }
}
