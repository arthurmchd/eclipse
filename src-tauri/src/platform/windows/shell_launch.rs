use std::io;
use std::path::Path;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use windows::core::{Interface, BSTR};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, IDispatch, IServiceProvider, CLSCTX_ALL, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{IShellBrowser, IShellDispatch2, IShellFolderViewDual, IShellView, IShellWindows, SID_STopLevelBrowser, ShellWindows, CSIDL_DESKTOP, SVGIO_BACKGROUND, SWC_DESKTOP, SWFO_NEEDDISPATCH};

pub const SHOW_HIDDEN: i32 = 0;
pub const SHOW_NORMAL: i32 = 1;
const EXPLORER_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellRequest {
    pub exe: String,
    pub args: String,
    pub directory: String,
    pub show: i32,
}

pub fn open_through_explorer(request: &ShellRequest) -> io::Result<()> {
    if !Path::new(&request.exe).is_file() {
        return Err(io::Error::from(io::ErrorKind::NotFound));
    }
    let request = request.clone();
    let (sender, receiver) = mpsc::channel();
    thread::Builder::new().name("eclipse-shell-launch".into()).spawn(move || {
        let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
        let result = execute(&request).map_err(|error| io::Error::other(error.message()));
        if com.is_ok() {
            unsafe { CoUninitialize() };
        }
        let _ = sender.send(result);
    })?;
    match receiver.recv_timeout(EXPLORER_TIMEOUT) {
        Ok(result) => result,
        Err(RecvTimeoutError::Timeout) => Err(io::Error::from(io::ErrorKind::TimedOut)),
        Err(RecvTimeoutError::Disconnected) => Err(io::Error::other("shell launch stopped")),
    }
}

fn execute(request: &ShellRequest) -> windows::core::Result<()> {
    unsafe {
        let windows: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL)?;
        let mut handle = 0i32;
        let desktop = windows.FindWindowSW(&VARIANT::from(CSIDL_DESKTOP as i32), &VARIANT::default(), SWC_DESKTOP, &mut handle, SWFO_NEEDDISPATCH)?;
        let browser: IShellBrowser = desktop.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser)?;
        let view: IShellView = browser.QueryActiveShellView()?;
        let background: IDispatch = view.GetItemObject(SVGIO_BACKGROUND)?;
        let shell: IShellDispatch2 = background.cast::<IShellFolderViewDual>()?.Application()?.cast()?;
        shell.ShellExecute(
            &BSTR::from(request.exe.as_str()),
            &VARIANT::from(request.args.as_str()),
            &VARIANT::from(request.directory.as_str()),
            &VARIANT::from("open"),
            &VARIANT::from(request.show),
        )
    }
}
