use std::cell::RefCell;
use std::str::FromStr;
use tray_icon::{TrayIcon, TrayIconBuilder};
use tray_icon::menu::{Menu, MenuId, MenuItemBuilder};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, FindWindowW, GetWindowRect};
use windows::core::w;
use crate::util;

thread_local! {
    pub static TASKBAR: RefCell<Taskbar> = RefCell::new(Taskbar::new())
}

pub struct Taskbar {
    hwnd: HWND,
    tray: Tray,
}

impl Taskbar {
    fn new() -> Self {
        let hwnd = find_taskbar_hwnd();
        let tray = Tray::new(hwnd);

        Self { hwnd, tray }
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    pub fn get_rect(&self) -> RECT {
        unsafe {
            let mut rect = RECT::default();
            GetWindowRect(self.hwnd, &mut rect).expect("Can't get taskbar rectangle");

            rect
        }
    }

    pub fn tray(&self) -> &Tray {
        &self.tray
    }
}

pub struct Tray {
    hwnd: HWND,
    icon: TrayIcon
}

impl Tray {
    fn new(taskbar_hwnd: HWND) -> Self {
        let hwnd = find_tray_hwnd(taskbar_hwnd);

        let menu = Self::build_menu();
        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_icon(util::get_app_icon())
            .with_tooltip("sys-stats")
            .build()
            .unwrap();

        Self { hwnd, icon }
    }

    fn build_menu() -> Menu {
        let menu = Menu::new();

        let config_button = MenuItemBuilder::new()
            .text("Config")
            .enabled(true)
            .id(MenuId::from_str("config").unwrap())
            .build();
        let quit_button = MenuItemBuilder::new()
            .text("Quit")
            .enabled(true)
            .id(MenuId::from_str("quit").unwrap())
            .build();

        menu.append(&config_button).unwrap();
        menu.append(&quit_button).unwrap();

        menu
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    pub fn get_rect(&self) -> RECT {
        unsafe {
            let mut rect = RECT::default();
            GetWindowRect(self.hwnd, &mut rect).expect("Can't get tray rectangle");

            rect
        }
    }
}

fn find_taskbar_hwnd() -> HWND {
    unsafe { FindWindowW(w!("Shell_TrayWnd"), None).expect("Can't find taskbar window") }
}

fn find_tray_hwnd(taskbar_hwnd: HWND) -> HWND {
    unsafe {
        FindWindowExW(Some(taskbar_hwnd), None, w!("TrayNotifyWnd"), None)
            .expect("Can't find tray window")
    }
}
