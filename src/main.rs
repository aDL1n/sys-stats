#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub mod config;
pub mod metric;
pub mod monitor;
pub mod render;
pub mod taskbar;
mod util;
pub mod widget;
pub mod window;

use crate::config::Config;
use crate::monitor::MonitorStore;
use crate::monitor::cpu::CpuMonitor;
use crate::monitor::gpu::GpuMonitor;
use crate::monitor::ram::RamMonitor;
use crate::render::WindowRenderer;
use crate::widget::WidgetStore;
use crate::window::TaskbarWindow;
use std::cell::RefCell;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::{env, fs, io};
use tray_icon::{MouseButton, TrayIconEvent};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi;
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, PAINTSTRUCT};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, DispatchMessageW, GetMessageW, MA_NOACTIVATE, MSG, PostQuitMessage, SetTimer,
    TranslateMessage, WM_DESTROY, WM_MOUSEACTIVATE, WM_PAINT, WM_TIMER,
};
use windows::core::{PCWSTR, w};

const WINDOW_CLASS_NAME: PCWSTR = w!("sys-stats");

thread_local! {
    static TASKBAR_WINDOW: OnceLock<TaskbarWindow> = OnceLock::new();
    static WINDOW_RENDERER: RefCell<WindowRenderer> = RefCell::new(WindowRenderer::new());
    static MONITOR_STORE: RefCell<MonitorStore> = RefCell::new(MonitorStore::new());
    static WIDGET_STORE: RefCell<WidgetStore> = RefCell::new(WidgetStore::new());
}

fn main() {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).unwrap();

        let app_dir = get_or_create_app_dir().expect("Failed to get app dir");

        let config_file_path =
            config::get_or_create(&app_dir).expect("Cannot get config file path");

        let config: Config =
            Config::load(config_file_path.as_path()).expect("failed to load config file");

        let update_interval = config.update_interval_ms;

        let mut monitor_store = MonitorStore::new();

        let widgets = config
            .into_widgets(&mut monitor_store)
            .expect("failed to create widgets and monitors");

        let taskbar_hwnd =
            taskbar::TASKBAR.with_borrow(|taskbar| taskbar.hwnd());

        MONITOR_STORE.with_borrow_mut(|store| {
            *store = monitor_store;
        });

        WIDGET_STORE.with_borrow_mut(|store| store.add_widgets(widgets));

        TASKBAR_WINDOW.with(|lock| {
            let window = TaskbarWindow::create(taskbar_hwnd, WINDOW_CLASS_NAME)
                .expect("Can't create window");
            SetTimer(Some(window.hwnd), 1, update_interval, None);

            lock.set(window).expect("can't set window instance");
        });

        let mut msg = MSG::default();
        let tray_icon_event_receiver = TrayIconEvent::receiver();
        let icon_menu_event_receiver = tray_icon::menu::MenuEvent::receiver();

        while GetMessageW(&mut msg, None, 0, 0).into() {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);

            while let Ok(event) = tray_icon_event_receiver.try_recv() {
                match event {
                    TrayIconEvent::Click { button, .. } => {
                        if button == MouseButton::Left {
                            open::that_detached(&config_file_path).unwrap()
                        }
                    }
                    _ => {}
                }
            }

            while let Ok(menu_event) = icon_menu_event_receiver.try_recv() {
                match menu_event.id.0.as_str() {
                    "config" => open::that_detached(&config_file_path).unwrap(),
                    "quit" => PostQuitMessage(0),
                    _ => {}
                }
            }
        }
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match msg {
            WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
            WM_TIMER => {
                if wparam.0 == 1 {
                    MONITOR_STORE.with_borrow_mut(|monitor_store| {
                        monitor_store.update_all();

                        WIDGET_STORE
                            .with_borrow_mut(|widget_store| widget_store.update_all(monitor_store));
                    });
                }

                Gdi::InvalidateRect(Some(hwnd), None, false);
                update_window_position();

                LRESULT(0)
            }
            WM_PAINT => {
                let mut paint = PAINTSTRUCT::default();
                BeginPaint(hwnd, &mut paint);

                WINDOW_RENDERER.with_borrow_mut(|renderer| {
                    renderer.render(hwnd);
                });

                EndPaint(hwnd, &paint);
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

fn get_stats_position() -> (i32, i32, i32, i32) {
    let widgets_width = WIDGET_STORE.with_borrow(|store| store.calculate_width());
    let (taskbar_rect, tray_rect) =
        taskbar::TASKBAR.with_borrow(|taskbar| (taskbar.get_rect(), taskbar.tray().get_rect()));

    let screen_x = tray_rect.left - widgets_width;
    let screen_y = taskbar_rect.top;

    let window_x = screen_x - taskbar_rect.left;
    let window_y = screen_y - taskbar_rect.top;
    let window_height = taskbar_rect.bottom - taskbar_rect.top;

    (window_x, window_y, widgets_width, window_height)
}

unsafe fn update_window_position() {
    let position = get_stats_position();

    TASKBAR_WINDOW.with(|lock| {
        if let Some(window) = lock.get() {
            window.update_position(position);
        }
    });
}

fn get_or_create_app_dir() -> Result<PathBuf, io::Error> {
    let appdata = env::var_os("APPDATA").ok_or_else(|| {
        io::Error::new(
            ErrorKind::NotFound,
            "APPDATA environment variable is not set",
        )
    })?;

    let config_dir = PathBuf::from(appdata).join("sys-stats");
    fs::create_dir_all(&config_dir).expect("Can't create app dir");

    Ok(config_dir)
}
