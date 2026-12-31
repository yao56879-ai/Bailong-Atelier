//! Native windows. Windows callbacks only enqueue input, so even modal dialogs cannot borrow
//! the application while a command is mutating it. All GDI owners live on the UI thread.
use crate::{
    model::CLICK,
    motion::{Area, Pt, area, pt, px},
    render::scaled,
};
use anyhow::{Result, ensure};
use std::{
    cell::RefCell,
    collections::{HashMap, VecDeque},
    ffi::OsStr,
    mem::{size_of, zeroed},
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::PathBuf,
    ptr::{null, null_mut},
};
use tiny_skia::Pixmap;
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::DwmGetWindowAttribute, Gdi::*},
    Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT},
    System::{
        Com::*,
        LibraryLoader::GetModuleHandleW,
        Threading::{CreateMutexW, GetCurrentProcessId},
    },
    UI::{
        Controls::{
            EM_GETLINECOUNT, EM_GETSEL, EM_SETCUEBANNER, EM_SETLIMITTEXT, EM_SETMARGINS, EM_SETSEL,
        },
        HiDpi::GetDpiForWindow,
        Input::{
            Ime::{GCS_COMPSTR, ImmGetCompositionStringW, ImmGetContext, ImmReleaseContext},
            KeyboardAndMouse::*,
        },
        Shell::*,
        WindowsAndMessaging::*,
    },
};

pub fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain([0]).collect()
}
pub fn message(title: &str, text: &str, error: bool) {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(text).as_ptr(),
            wide(title).as_ptr(),
            MB_OK
                | MB_TOPMOST
                | if error {
                    MB_ICONERROR
                } else {
                    MB_ICONINFORMATION
                },
        );
    }
}
pub fn confirm(owner: HWND, title: &str, text: &str) -> bool {
    unsafe {
        MessageBoxW(
            owner,
            wide(text).as_ptr(),
            wide(title).as_ptr(),
            MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2 | MB_TOPMOST,
        ) == IDYES
    }
}
pub fn click_sound() {
    unsafe {
        PlaySoundW(
            CLICK.as_ptr().cast(),
            null_mut(),
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
}
pub fn open_url(url: &str) {
    unsafe {
        ShellExecuteW(
            null_mut(),
            wide("open").as_ptr(),
            wide(url).as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        );
    }
}
pub fn directory(parent: HWND) -> Option<PathBuf> {
    unsafe {
        let title = wide("选择当前对话的任务文件夹，保留已有聊天");
        let info = BROWSEINFOW {
            hwndOwner: parent,
            lpszTitle: title.as_ptr(),
            ulFlags: BIF_RETURNONLYFSDIRS | BIF_EDITBOX | BIF_NEWDIALOGSTYLE,
            ..zeroed()
        };
        let pidl = SHBrowseForFolderW(&info);
        if pidl.is_null() {
            return None;
        }
        let mut raw = [0u16; 32768];
        let ok = SHGetPathFromIDListEx(pidl, raw.as_mut_ptr(), raw.len() as u32, 0);
        CoTaskMemFree(pidl.cast());
        (ok != 0).then(|| {
            PathBuf::from(std::ffi::OsString::from_wide(
                &raw[..raw.iter().position(|&v| v == 0).unwrap_or(raw.len())],
            ))
        })
    }
}

const CLASS: &str = "BailongPet.Native.Rust";
pub const TRAY: u32 = WM_APP + 10;
pub const REVEAL: u32 = WM_APP + 11;
pub const PANEL: u32 = WM_APP + 12;
pub const SUBMIT: u32 = WM_APP + 13;
pub const ESCAPE: u32 = WM_APP + 14;
pub const TASKBAR: u32 = WM_APP + 15;
pub const FOLDER: u32 = WM_APP + 16;
pub const NEW_CHAT: u32 = WM_APP + 17;
pub const OPEN_CHAT: u32 = WM_APP + 18;
pub const DRAWER: u32 = WM_APP + 19;
pub const PAGE: u32 = WM_APP + 20;
const CHAT_INPUT: i32 = 101;
const MY_MESSAGE: i32 = 102;
const OTHER_MESSAGE: i32 = 103;
pub const MY_COLOR: u32 = 0xece4fb;
pub struct Lock(HANDLE);
impl Lock {
    pub fn take(key: &str) -> Result<Option<Self>> {
        unsafe {
            let handle = CreateMutexW(null(), 0, wide(key).as_ptr());
            let code = GetLastError();
            ensure!(!handle.is_null(), "无法建立桌宠单实例锁");
            if code == ERROR_ALREADY_EXISTS {
                CloseHandle(handle);
                Ok(None)
            } else {
                Ok(Some(Self(handle)))
            }
        }
    }
}
impl Drop for Lock {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
pub fn pet_present(title: &str) -> bool {
    unsafe { !FindWindowW(wide(CLASS).as_ptr(), wide(title).as_ptr()).is_null() }
}
pub fn notify_existing(title: &str, action: u32) -> bool {
    unsafe {
        let h = FindWindowW(wide(CLASS).as_ptr(), wide(title).as_ptr());
        !h.is_null() && PostMessageW(h, action, 0, 0) != 0
    }
}
#[derive(Debug, Clone, Copy)]
pub struct Event {
    pub h: HWND,
    pub msg: u32,
    pub w: usize,
    pub l: isize,
    pub local: Pt,
    pub screen: Pt,
}
thread_local! {
    static EVENTS:RefCell<VecDeque<Event>>=const{RefCell::new(VecDeque::new())};
    static RESTART:u32=unsafe{RegisterWindowMessageW(wide("TaskbarCreated").as_ptr())};
}
fn push(h: HWND, msg: u32, w: usize, l: isize) {
    let local = pt(l as i16 as i32, (l >> 16) as i16 as i32);
    let mut p = POINT {
        x: local.x,
        y: local.y,
    };
    if msg != WM_MOUSEWHEEL {
        unsafe {
            ClientToScreen(h, &mut p);
        }
    }
    let event = Event {
        h,
        msg,
        w,
        l,
        local: if msg == WM_MOUSEWHEEL {
            let mut client = p;
            unsafe {
                ScreenToClient(h, &mut client);
            }
            pt(client.x, client.y)
        } else {
            local
        },
        screen: pt(p.x, p.y),
    };
    EVENTS.with_borrow_mut(|q| {
        if msg == WM_MOUSEMOVE && q.back().is_some_and(|e| e.h == h && e.msg == msg) {
            q.pop_back();
        }
        q.push_back(event);
    });
}
unsafe extern "system" fn window_proc(h: HWND, msg: u32, w: usize, l: isize) -> isize {
    unsafe {
        match msg {
            WM_ERASEBKGND => return 1,
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = zeroed();
                BeginPaint(h, &mut ps);
                EndPaint(h, &ps);
                push(h, msg, w, l);
                return 0;
            }
            WM_CLOSE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK | WM_MOUSEMOVE
            | WM_MOUSEWHEEL | WM_RBUTTONUP | WM_KEYDOWN | WM_COMMAND | WM_CAPTURECHANGED
            | WM_DISPLAYCHANGE | WM_DPICHANGED | WM_ENDSESSION | WM_SETTINGCHANGE
            | WM_EXITSIZEMOVE | TRAY | REVEAL | PANEL | OPEN_CHAT => {
                push(h, msg, w, l);
                return 0;
            }
            WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT => {
                let dc = w as HDC;
                let mine = GetDlgCtrlID(l as HWND) == MY_MESSAGE;
                let bg = if mine {
                    MY_COLOR.swap_bytes() >> 8
                } else {
                    0xffffff
                };
                SetTextColor(dc, if mine { 0x00501839 } else { 0x00422b32 });
                SetBkColor(dc, bg);
                SetDCBrushColor(dc, bg);
                return GetStockObject(DC_BRUSH) as isize;
            }
            _ if msg >= 0xc000 && msg == RESTART.with(|v| *v) => {
                push(h, TASKBAR, w, l);
                return 0;
            }
            _ => {}
        }
        DefWindowProcW(h, msg, w, l)
    }
}
pub fn init() -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        let instance = GetModuleHandleW(null());
        let name = wide(CLASS);
        let wc = WNDCLASSW {
            style: CS_DBLCLKS,
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hIcon: LoadIconW(instance, 1usize as _),
            lpszClassName: name.as_ptr(),
            ..zeroed()
        };
        ensure!(RegisterClassW(&wc) != 0, "Windows 无法注册桌宠窗口");
        RESTART.with(|_| ());
    }
    Ok(())
}
// IMEs may deliver VK_RETURN to accept a candidate. Leave those keys to the editor.
fn composing(h: HWND) -> bool {
    unsafe {
        let im = ImmGetContext(h);
        if im.is_null() {
            return false;
        }
        let active = ImmGetCompositionStringW(im, GCS_COMPSTR, null_mut(), 0) > 0;
        ImmReleaseContext(h, im);
        active
    }
}
fn submit_key(shift: bool, ime: bool) -> bool {
    !shift && !ime
}
pub fn pump() -> VecDeque<Event> {
    unsafe {
        let mut v: MSG = zeroed();
        while PeekMessageW(&mut v, null_mut(), 0, 0, PM_REMOVE) != 0 {
            if v.message == WM_MOUSEWHEEL
                && matches!(GetDlgCtrlID(v.hwnd), MY_MESSAGE | OTHER_MESSAGE)
            {
                push(GetParent(v.hwnd), WM_MOUSEWHEEL, v.wParam, v.lParam);
                continue;
            }
            if v.message == WM_KEYDOWN {
                let root = GetAncestor(v.hwnd, GA_ROOT);
                let which = GetDlgCtrlID(v.hwnd);
                let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
                if ctrl && v.wParam as u16 == VK_A && root != v.hwnd {
                    SendMessageW(v.hwnd, EM_SETSEL, 0, -1);
                    continue;
                }
                let cmd = match v.wParam as u16 {
                    VK_RETURN
                        if which == CHAT_INPUT
                            && submit_key(GetKeyState(VK_SHIFT as i32) < 0, composing(v.hwnd)) =>
                    {
                        SUBMIT
                    }
                    VK_RETURN if ctrl && which == 0 && root != v.hwnd => SUBMIT,
                    VK_H if ctrl => DRAWER,
                    VK_PRIOR | VK_NEXT
                        if matches!(which, CHAT_INPUT | MY_MESSAGE | OTHER_MESSAGE) =>
                    {
                        PAGE
                    }
                    VK_ESCAPE => ESCAPE,
                    VK_N if ctrl => NEW_CHAT,
                    VK_O if ctrl => FOLDER,
                    _ => 0,
                };
                if cmd != 0 {
                    if cmd == PAGE || v.lParam & (1 << 30) == 0 {
                        push(root, cmd, v.wParam, 0);
                    }
                    continue;
                }
            }
            TranslateMessage(&v);
            DispatchMessageW(&v);
        }
    }
    EVENTS.with_borrow_mut(std::mem::take)
}
pub fn wait(ms: u32) {
    unsafe {
        MsgWaitForMultipleObjectsEx(0, null(), ms, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
    }
}
pub fn cursor() -> Pt {
    unsafe {
        let mut p: POINT = zeroed();
        GetCursorPos(&mut p);
        pt(p.x, p.y)
    }
}
pub fn capture(h: HWND) {
    unsafe {
        SetCapture(h);
    }
}
pub fn release() {
    unsafe {
        ReleaseCapture();
    }
}
pub fn hand(enabled: bool) {
    unsafe {
        SetCursor(LoadCursorW(
            null_mut(),
            if enabled { IDC_HAND } else { IDC_ARROW },
        ));
    }
}
pub fn move_window(h: HWND) {
    unsafe {
        ReleaseCapture();
        SendMessageW(h, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
    }
}
pub fn bring(h: HWND) {
    unsafe {
        SetForegroundWindow(h);
    }
}
pub fn position(h: HWND) -> Pt {
    unsafe {
        let mut r: RECT = zeroed();
        GetWindowRect(h, &mut r);
        pt(r.left, r.top)
    }
}
fn from_rect(r: RECT) -> Area {
    area(r.left, r.top, r.right - r.left, r.bottom - r.top)
}
pub fn work_at(p: Pt) -> Area {
    unsafe {
        let mut m = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..zeroed()
        };
        let h = MonitorFromPoint(POINT { x: p.x, y: p.y }, MONITOR_DEFAULTTONEAREST);
        if GetMonitorInfoW(h, &mut m) == 0 {
            area(
                0,
                0,
                GetSystemMetrics(SM_CXSCREEN),
                GetSystemMetrics(SM_CYSCREEN),
            )
        } else {
            from_rect(m.rcWork)
        }
    }
}
pub fn covers_screen() -> bool {
    unsafe {
        let h = GetForegroundWindow();
        if h.is_null() || IsWindowVisible(h) == 0 || IsIconic(h) != 0 {
            return false;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        if pid == GetCurrentProcessId() {
            return false;
        }
        let mut buf = [0u16; 96];
        let s = GetClassNameW(h, buf.as_mut_ptr(), 96);
        if matches!(
            String::from_utf16_lossy(&buf[..s.max(0) as usize]).as_str(),
            "WorkerW" | "Progman" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
        ) {
            return false;
        }
        let mut r: RECT = zeroed();
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..zeroed()
        };
        if GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut info) == 0 {
            return false;
        }
        if DwmGetWindowAttribute(h, 9, (&mut r as *mut RECT).cast(), size_of::<RECT>() as u32) < 0
            && GetWindowRect(h, &mut r) == 0
        {
            return false;
        }
        let m = info.rcMonitor;
        r.left <= m.left + 1
            && r.top <= m.top + 1
            && r.right >= m.right - 1
            && r.bottom >= m.bottom - 1
    }
}
pub fn scale(h: HWND) -> f32 {
    unsafe { GetDpiForWindow(h).max(96) as f32 / 96. }
}

struct Dib {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    w: i32,
    h: i32,
}
impl Dib {
    fn new(w: i32, h: i32) -> Result<Self> {
        unsafe {
            let header = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..zeroed()
            };
            let info = BITMAPINFO {
                bmiHeader: header,
                ..zeroed()
            };
            let mut p = null_mut();
            let dc = CreateCompatibleDC(null_mut());
            ensure!(!dc.is_null(), "无法建立画布");
            let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut p, null_mut(), 0);
            if bmp.is_null() {
                DeleteDC(dc);
                anyhow::bail!("无法创建桌宠图层")
            }
            let old = SelectObject(dc, bmp);
            Ok(Self {
                dc,
                bmp,
                old,
                bits: p.cast(),
                w,
                h,
            })
        }
    }
    fn copy(&mut self, img: &Pixmap) {
        assert_eq!((img.width(), img.height()), (self.w as u32, self.h as u32));
        let dest = unsafe { std::slice::from_raw_parts_mut(self.bits, img.data().len()) };
        for (q, p) in dest
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(img.data().as_chunks::<4>().0)
        {
            q.copy_from_slice(&[p[2], p[1], p[0], p[3]]);
        }
    }
}
impl Drop for Dib {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}
pub struct Window {
    pub h: HWND,
    pub pos: Pt,
    pub size: Pt,
    pub shown: bool,
    layered: bool,
    dib: Option<Dib>,
}
impl Window {
    pub fn new(title: &str, layered: bool, through: bool) -> Result<Self> {
        Self::make(title, layered, through, null_mut())
    }
    pub fn viewport(owner: HWND) -> Result<Self> {
        Self::make("聊天内容", false, false, owner)
    }
    fn make(title: &str, layered: bool, through: bool, owner: HWND) -> Result<Self> {
        let ex = WS_EX_TOOLWINDOW
            | WS_EX_TOPMOST
            | if layered {
                WS_EX_LAYERED | WS_EX_NOACTIVATE
            } else {
                0
            }
            | if through { WS_EX_TRANSPARENT } else { 0 };
        let h = unsafe {
            CreateWindowExW(
                if owner.is_null() { ex } else { 0 },
                wide(CLASS).as_ptr(),
                wide(title).as_ptr(),
                (if owner.is_null() { WS_POPUP } else { WS_CHILD }) | WS_CLIPCHILDREN,
                0,
                0,
                1,
                1,
                owner,
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            )
        };
        ensure!(!h.is_null(), "无法建立窗口 {title}");
        if !layered && owner.is_null() {
            unsafe {
                use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
                let corners = 2u32;
                DwmSetWindowAttribute(h, 33, (&corners as *const u32).cast(), 4);
            }
        }
        Ok(Self {
            h,
            layered,
            pos: Pt::default(),
            size: pt(1, 1),
            shown: false,
            dib: None,
        })
    }
    pub fn area(&self) -> Area {
        area(self.pos.x, self.pos.y, self.size.x, self.size.y)
    }
    pub fn hide(&mut self) {
        if self.shown {
            unsafe {
                ShowWindow(self.h, SW_HIDE);
            }
            self.shown = false;
            self.dib = None;
        }
    }
    pub fn relocate(&mut self, p: Pt) {
        if self.pos != p {
            unsafe {
                SetWindowPos(
                    self.h,
                    null_mut(),
                    p.x,
                    p.y,
                    0,
                    0,
                    SWP_NOZORDER | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
            self.pos = p;
        }
    }
    pub fn paint(&self) {
        if !self.layered
            && self.shown
            && let Some(ref b) = self.dib
        {
            unsafe {
                let dc = GetDC(self.h);
                BitBlt(dc, 0, 0, b.w, b.h, b.dc, 0, 0, SRCCOPY);
                ReleaseDC(self.h, dc);
            }
        }
    }
    pub fn draw(&mut self, img: &Pixmap, p: Pt) -> Result<()> {
        let w = img.width() as i32;
        let h = img.height() as i32;
        let resized = self.size != pt(w, h) || self.dib.is_none();
        if resized {
            self.dib = Some(Dib::new(w, h)?);
        }
        let dib = self.dib.as_mut().unwrap();
        dib.copy(img);
        unsafe {
            if self.layered {
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: 255,
                    AlphaFormat: AC_SRC_ALPHA as u8,
                };
                let ok = UpdateLayeredWindow(
                    self.h,
                    null_mut(),
                    &POINT { x: p.x, y: p.y },
                    &SIZE { cx: w, cy: h },
                    dib.dc,
                    &POINT { x: 0, y: 0 },
                    0,
                    &blend,
                    ULW_ALPHA,
                );
                ensure!(ok != 0, "无法更新透明窗口");
            } else if resized || p != self.pos {
                SetWindowPos(
                    self.h,
                    null_mut(),
                    p.x,
                    p.y,
                    w,
                    h,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            if !self.shown {
                ShowWindow(self.h, SW_SHOWNOACTIVATE);
                if IsWindowVisible(self.h) == 0 {
                    ShowWindow(self.h, SW_SHOWNOACTIVATE);
                }
                self.shown = true;
            }
        }
        self.size = pt(w, h);
        self.pos = p;
        self.paint();
        Ok(())
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.h);
        }
    }
}

pub struct Tray {
    data: NOTIFYICONDATAW,
    pub live: bool,
}
impl Tray {
    pub fn create(h: HWND, img: &Pixmap) -> Self {
        let data = unsafe {
            NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: h,
                uID: 1,
                uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
                uCallbackMessage: TRAY,
                ..zeroed()
            }
        };
        let mut this = Self { data, live: false };
        this.icon(img);
        this.update(false, false);
        this
    }
    pub fn icon(&mut self, img: &Pixmap) {
        let n = px(scale(self.data.hWnd), 32);
        let Ok(mut dib) = Dib::new(n, n) else { return };
        dib.copy(&scaled(img, n as u32, n as u32));
        unsafe {
            SelectObject(dib.dc, dib.old);
            let mask = CreateBitmap(n, n, 1, 1, vec![0u8; (n * n) as usize].as_ptr().cast());
            let icon = CreateIconIndirect(&ICONINFO {
                fIcon: 1,
                hbmMask: mask,
                hbmColor: dib.bmp,
                ..zeroed()
            });
            DeleteObject(mask);
            if !icon.is_null() {
                let old = self.data.hIcon;
                self.data.hIcon = icon;
                if self.live {
                    Shell_NotifyIconW(NIM_MODIFY, &self.data);
                }
                if !old.is_null() {
                    DestroyIcon(old);
                }
            }
        }
    }
    pub fn update(&mut self, hidden: bool, fs: bool) {
        let tip = if hidden {
            "GPT白龙娘桌宠 · 已最小化，单击还原"
        } else if fs {
            "GPT白龙娘桌宠 · 全屏时自动隐藏"
        } else {
            "GPT白龙娘桌宠 · 正在陪伴主人"
        };
        let tip = if std::env::var_os("BAILONG_DATA_DIR").is_some() {
            wide(format!("预览 · {tip}"))
        } else {
            wide(format!("{tip} · Rust"))
        };
        self.data.szTip.fill(0);
        self.data.szTip[..tip.len()].copy_from_slice(&tip);
        unsafe {
            self.live = (self.live && Shell_NotifyIconW(NIM_MODIFY, &self.data) != 0)
                || Shell_NotifyIconW(NIM_ADD, &self.data) != 0;
        }
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.data);
            if !self.data.hIcon.is_null() {
                DestroyIcon(self.data.hIcon);
            }
        }
    }
}
/// Use a native popup for keyboard, screen reader, monitor edge and tray focus handling.
pub fn popup(h: HWND, at: Pt, hidden: bool, icons: &HashMap<String, Pixmap>) -> u32 {
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return 0;
        }
        let info = MENUINFO {
            cbSize: size_of::<MENUINFO>() as u32,
            fMask: MIM_STYLE,
            dwStyle: MNS_CHECKORBMP,
            ..zeroed()
        };
        SetMenuInfo(menu, &info);
        let mut bitmaps = vec![];
        let rows = [
            ("控制面板", "sliders"),
            ("打开聊天", "chat"),
            ("贴贴", "hug"),
            ("比心", "heart"),
            ("庆祝", "spark"),
            if hidden {
                ("还原桌宠", "restore")
            } else {
                ("最小化桌宠", "minimize")
            },
            ("退出桌宠", "power"),
        ];
        for (i, (s, icon)) in rows.iter().enumerate() {
            if i == 2 || i == 5 {
                AppendMenuW(menu, MF_SEPARATOR, 0, null());
            }
            AppendMenuW(menu, MF_STRING, i + 1, wide(s).as_ptr());
            let size = px(scale(h), 26);
            if let Some(img) = icons.get(*icon)
                && let Ok(mut b) = Dib::new(size, size)
            {
                let mut tile = Pixmap::new(size as u32, size as u32).unwrap();
                let inset = px(scale(h), 5);
                let d = (size - 2 * inset) as u32;
                tile.draw_pixmap(
                    inset,
                    inset,
                    scaled(img, d, d).as_ref(),
                    &Default::default(),
                    tiny_skia::Transform::identity(),
                    None,
                );
                b.copy(&tile);
                // The popup must be able to select this bitmap into its own DC.
                SelectObject(b.dc, b.old);
                let item = MENUITEMINFOW {
                    cbSize: size_of::<MENUITEMINFOW>() as u32,
                    fMask: MIIM_BITMAP,
                    hbmpItem: b.bmp,
                    ..zeroed()
                };
                SetMenuItemInfoW(menu, (i + 1) as u32, 0, &item);
                bitmaps.push(b);
            }
        }
        SetForegroundWindow(h);
        let action = TrackPopupMenuEx(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
            at.x,
            at.y,
            h,
            null(),
        ) as u32;
        PostMessageW(h, WM_NULL, 0, 0);
        DestroyMenu(menu);
        action
    }
}

/// Native multiline edit controls keep system IME, selection, clipboard and undo intact.
pub struct Edit {
    pub h: HWND,
    font: HFONT,
    line_h: i32,
    last: Area,
}
impl Edit {
    pub fn new(owner: HWND, label: &str, read_only: bool, secret: bool) -> Result<Self> {
        let mode = if secret {
            ES_PASSWORD | ES_AUTOHSCROLL
        } else {
            ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN | ES_NOHIDESEL
        };
        let style = (mode | if read_only { ES_READONLY } else { 0 }) as u32
            | WS_CHILD
            | WS_TABSTOP
            | if read_only { WS_VSCROLL } else { 0 };
        let h = unsafe {
            CreateWindowExW(
                0,
                wide("EDIT").as_ptr(),
                null(),
                style,
                0,
                0,
                1,
                1,
                owner,
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            )
        };
        ensure!(!h.is_null(), "无法建立输入框");
        unsafe {
            SendMessageW(
                h,
                EM_SETLIMITTEXT,
                if read_only { 0x7ffffffe } else { 65535 },
                0,
            );
            SendMessageW(h, EM_SETCUEBANNER, 1, wide(label).as_ptr() as isize);
        }
        Ok(Self {
            h,
            font: null_mut(),
            line_h: 0,
            last: Area::default(),
        })
    }
    pub fn chat(owner: HWND) -> Result<Self> {
        let e = Self::new(owner, "和白龙娘聊聊…", false, false)?;
        unsafe {
            SetWindowLongPtrW(e.h, GWLP_ID, CHAT_INPUT as isize);
        }
        Ok(e)
    }
    pub fn message_body(owner: HWND) -> Result<Self> {
        let e = Self::new(owner, "消息", false, false)?;
        unsafe {
            SendMessageW(e.h, windows_sys::Win32::UI::Controls::EM_SETREADONLY, 1, 0);
        }
        Ok(e)
    }
    pub fn hide(&mut self) {
        self.last = Area::default();
        unsafe {
            ShowWindow(self.h, SW_HIDE);
        }
    }
    pub fn place(&mut self, r: Area, s: f32, fontsize: i32) {
        self.layout(r, s, fontsize, true);
    }
    fn layout(&mut self, r: Area, s: f32, fontsize: i32, show: bool) {
        let b = area(px(s, r.x), px(s, r.y), px(s, r.w), px(s, r.h));
        let line = px(s, fontsize);
        unsafe {
            if self.line_h != line {
                let f = CreateFontW(
                    -line,
                    0,
                    0,
                    0,
                    400,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET as u32,
                    0,
                    0,
                    CLEARTYPE_QUALITY as u32,
                    0,
                    wide("Microsoft YaHei UI").as_ptr(),
                );
                SendMessageW(self.h, WM_SETFONT, f as usize, 1);
                if !self.font.is_null() {
                    DeleteObject(self.font);
                }
                self.font = f;
                self.line_h = line;
                SendMessageW(
                    self.h,
                    EM_SETMARGINS,
                    (EC_LEFTMARGIN | EC_RIGHTMARGIN) as usize,
                    0,
                );
            }
            if self.last != b {
                SetWindowPos(
                    self.h,
                    null_mut(),
                    b.x,
                    b.y,
                    b.w,
                    b.h,
                    SWP_NOZORDER
                        | SWP_NOACTIVATE
                        | if show { SWP_SHOWWINDOW } else { SWP_HIDEWINDOW },
                );
                self.last = b;
            }
        }
    }
    pub fn focus(&self) {
        unsafe {
            SetFocus(self.h);
        }
    }
    pub fn empty(&self) -> bool {
        unsafe { GetWindowTextLengthW(self.h) == 0 }
    }
    pub fn text(&self) -> String {
        unsafe {
            let n = GetWindowTextLengthW(self.h);
            let mut buf = vec![0u16; n as usize + 1];
            let len = GetWindowTextW(self.h, buf.as_mut_ptr(), n + 1);
            String::from_utf16_lossy(&buf[..len.max(0) as usize]).replace("\r\n", "\n")
        }
    }
    pub fn set(&self, s: &str) {
        unsafe {
            SetWindowTextW(
                self.h,
                wide(s.replace("\r\n", "\n").replace('\n', "\r\n")).as_ptr(),
            );
        }
    }
    pub fn body(&mut self, r: Area, s: f32, mine: bool, value: &str, refresh: bool) {
        unsafe {
            SetWindowLongPtrW(
                self.h,
                GWLP_ID,
                if mine { MY_MESSAGE } else { OTHER_MESSAGE } as isize,
            );
        }
        self.place(r, s, 15);
        if refresh {
            self.set(value);
        }
    }
    // Use the same native font, wrapping, margins and line count for layout and display.
    pub fn measure(&mut self, value: &str, s: f32, limit: i32) -> (i32, i32) {
        self.layout(area(0, 0, limit, 32), s, 15, false);
        self.set(value);
        unsafe {
            let lines = SendMessageW(self.h, EM_GETLINECOUNT, 0, 0).max(1) as i32;
            let dc = GetDC(self.h);
            let old = SelectObject(dc, self.font);
            let mut metrics: TEXTMETRICW = zeroed();
            GetTextMetricsW(dc, &mut metrics);
            let mut width = 0;
            for part in value.lines() {
                if part.contains('\t') || part.chars().count() > 100 {
                    width = px(s, limit);
                    break;
                }
                let data = wide(part);
                let mut size: SIZE = zeroed();
                GetTextExtentPoint32W(dc, data.as_ptr(), data.len() as i32 - 1, &mut size);
                width = width.max(size.cx);
            }
            SelectObject(dc, old);
            ReleaseDC(self.h, dc);
            let width = ((width as f32 / s).ceil() as i32 + 5).clamp(12, limit);
            let height = ((lines * metrics.tmHeight.max(1)) as f32 / s).ceil() as i32 + 2;
            (width, height)
        }
    }
    pub fn copy_all(&self) {
        unsafe {
            let (mut start, mut end) = (0u32, 0u32);
            SendMessageW(
                self.h,
                EM_GETSEL,
                (&mut start as *mut _) as usize,
                (&mut end as *mut _) as isize,
            );
            SendMessageW(self.h, EM_SETSEL, 0, -1);
            SendMessageW(self.h, WM_COPY, 0, 0);
            SendMessageW(self.h, EM_SETSEL, start as usize, end as isize);
        }
    }
}
impl Drop for Edit {
    fn drop(&mut self) {
        unsafe {
            if IsWindow(self.h) != 0 {
                DestroyWindow(self.h);
            }
            if !self.font.is_null() {
                DeleteObject(self.font);
            }
        }
    }
}

/// Windows fonts and text shaping, with grayscale coverage preserved for layered windows.
pub fn lettering(text: &str, em: i32, bold: bool, wrap: i32) -> Option<(i32, i32, Vec<u8>)> {
    unsafe {
        let line = wide(text);
        let font = CreateFontW(
            -em,
            0,
            0,
            0,
            if bold { 700 } else { 400 },
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            0,
            0,
            CLEARTYPE_QUALITY as u32,
            0,
            wide("Microsoft YaHei UI").as_ptr(),
        );
        if font.is_null() {
            return None;
        }
        let dc = CreateCompatibleDC(null_mut());
        let old = SelectObject(dc, font);
        let mut r = RECT {
            left: 0,
            top: 0,
            right: wrap,
            bottom: 0,
        };
        let format = DT_NOPREFIX
            | if wrap == 0 {
                DT_SINGLELINE
            } else {
                DT_WORDBREAK | DT_EDITCONTROL
            };
        DrawTextW(dc, line.as_ptr(), -1, &mut r, format | DT_CALCRECT);
        SelectObject(dc, old);
        DeleteDC(dc);
        let w = r.right.clamp(1, 16384);
        let h = r.bottom.clamp(1, 2048);
        let Ok(dst) = Dib::new(w, h) else {
            DeleteObject(font);
            return None;
        };
        let prev = SelectObject(dst.dc, font);
        SetTextColor(dst.dc, 0);
        SetBkColor(dst.dc, 0xffffff);
        PatBlt(dst.dc, 0, 0, w, h, WHITENESS);
        let mut box_ = RECT {
            left: 0,
            top: 0,
            right: if wrap == 0 { w } else { wrap },
            bottom: h,
        };
        DrawTextW(dst.dc, line.as_ptr(), -1, &mut box_, format);
        GdiFlush();
        SelectObject(dst.dc, prev);
        DeleteObject(font);
        let buf = std::slice::from_raw_parts(dst.bits, (4 * w * h) as usize);
        Some((
            w,
            h,
            buf.as_chunks::<4>()
                .0
                .iter()
                .map(|s| 255 - ((s[0] as u16 + 2 * s[1] as u16 + s[2] as u16 + 2) / 4) as u8)
                .collect(),
        ))
    }
}
#[cfg(test)]
mod key_tests {
    use super::*;
    #[test]
    fn enter_ignores_shift_and_ime_candidates() {
        assert!(submit_key(false, false));
        assert!(!submit_key(true, false));
        assert!(!submit_key(false, true));
        assert!(!submit_key(true, true));
    }
}
