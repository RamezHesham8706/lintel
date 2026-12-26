//! The files an app opened lately, for its right-click menu.
//!
//! Windows keeps a jump list per app, but it offers no way to read one back, and
//! the list is shown by the taskbar Windows itself draws. A bar that draws its
//! own menu therefore has to build the same content: the Recent folder, kept to
//! the files Windows would open with this program.
use std::path::{Path, PathBuf};
use windows::core::*;
use windows::Win32::UI::Shell::{AssocQueryStringW, ASSOCF_NONE, ASSOCSTR_EXECUTABLE};

/// Files the program at `exe` opens by default, newest first, as (name, path).
pub fn recent_for(exe: &str, max: usize) -> Vec<(String, String)> {
    if exe.is_empty() || max == 0 {
        return vec![];
    }
    let Some(dir) = std::env::var_os("APPDATA") else { return vec![] };
    let dir = PathBuf::from(dir).join(r"Microsoft\Windows\Recent");
    let mut v: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|f| f.path().extension().is_some_and(|e| e == "lnk"))
        .filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f.path())))
        .collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.0));
    let mut out: Vec<(String, String)> = vec![];
    for (_, p) in v.into_iter().take(max * 8) {
        let Some(t) = super::apps::link_target(&p.to_string_lossy()) else { continue };
        // Do not wake a sleeping network share just to list it.
        if t.starts_with("\\\\") {
            continue;
        }
        let path = Path::new(&t);
        if !path.is_file() || !opens_with(&t, exe) || out.iter().any(|o| o.1 == t) {
            continue;
        }
        out.push((path.file_name().unwrap_or_default().to_string_lossy().into_owned(), t));
        if out.len() == max {
            break;
        }
    }
    out
}

/// Whether Windows would open this file with that program.
fn opens_with(file: &str, exe: &str) -> bool {
    let Some(ext) = Path::new(file).extension().and_then(|e| e.to_str()) else { return false };
    let mut buf = [0u16; 1024];
    let mut n = buf.len() as u32;
    let assoc = HSTRING::from(format!(".{ext}"));
    let r = unsafe { AssocQueryStringW(ASSOCF_NONE, ASSOCSTR_EXECUTABLE, &assoc, None, Some(PWSTR(buf.as_mut_ptr())), &mut n) };
    if r.is_err() || n == 0 {
        return false;
    }
    let len = (n as usize).saturating_sub(1).min(buf.len());
    String::from_utf16_lossy(&buf[..len]).eq_ignore_ascii_case(exe)
}

/// The tasks Windows' own taskbar shows for this program, so that a copy running
/// beside the normal taskbar still offers the same right-click entries there.
/// Best effort: whatever fails, the drawn menu keeps working.
pub fn register_tasks(app_id: &str, tasks: &[(&str, &str)]) -> bool {
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::Common::{IObjectArray, IObjectCollection};
    use windows::Win32::UI::Shell::{DestinationList, EnumerableObjectCollection, ICustomDestinationList, IShellLinkW, ShellLink};
    let Ok(me) = std::env::current_exe() else { return false };
    unsafe {
        // Harmless if this thread is already in a different apartment.
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let run = || -> windows::core::Result<()> {
            let list: ICustomDestinationList = CoCreateInstance(&DestinationList, None, CLSCTX_INPROC_SERVER)?;
            list.SetAppID(&HSTRING::from(app_id))?;
            let mut slots = 0u32;
            let _removed: IObjectArray = list.BeginList(&mut slots)?;
            let coll: IObjectCollection = CoCreateInstance(&EnumerableObjectCollection, None, CLSCTX_INPROC_SERVER)?;
            for (title, args) in tasks {
                let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
                link.SetPath(&HSTRING::from(me.as_os_str()))?;
                link.SetArguments(&HSTRING::from(*args))?;
                link.SetDescription(&HSTRING::from(*title))?;
                coll.AddObject(&link)?;
            }
            let arr: IObjectArray = coll.cast()?;
            list.AddUserTasks(&arr)?;
            list.CommitList()
        };
        match run() {
            Ok(()) => true,
            Err(e) => {
                let _ = e;
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_program_means_no_files() {
        assert!(recent_for("", 5).is_empty());
        assert!(recent_for(r"C:\Windows\notepad.exe", 0).is_empty());
    }
    #[test]
    fn a_file_without_a_handler_matches_nothing() {
        assert!(!opens_with(r"C:\nowhere\thing", r"C:\Windows\notepad.exe"));
    }
}
