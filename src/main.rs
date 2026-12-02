#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(unused)]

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
    DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, MA_NOACTIVATE, MSG, PostMessageW,
    PostQuitMessage, SetTimer, TranslateMessage, WM_CLOSE, WM_DESTROY, WM_MOUSEACTIVATE, WM_PAINT,
    WM_TIMER,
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

        let app_dir =
            get_or_create_app_dir("sys-stats").expect("Failed to get application directory");

        let config_file_path =
            config::get_or_create(&app_dir).expect("Cannot get config file path");

        let config: Config =
            Config::load(config_file_path.as_path()).expect("failed to load config file");

        let update_interval = config.update_interval_ms;

        let mut monitor_store = MonitorStore::new();

        let widgets = config
            .into_widgets(&mut monitor_store)
            .expect("failed to create widgets and monitors");

        let taskbar_hwnd = taskbar::TASKBAR.with_borrow(|taskbar| taskbar.hwnd());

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

        let config_path_for_tray = config_file_path.clone();
        TrayIconEvent::set_event_handler(Some(move |event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                ..
            } = event
            {
                let _ = open::that_detached(&config_path_for_tray);
            }
        }));

        let config_path_for_menu = config_file_path.clone();
        tray_icon::menu::MenuEvent::set_event_handler(Some(
            move |menu_event: tray_icon::menu::MenuEvent| match menu_event.id.0.as_str() {
                "config" => {
                    let _ = open::that_detached(&config_path_for_menu);
                }
                "quit" => {
                    TASKBAR_WINDOW.with(|lock| {
                        if let Some(window) = lock.get() {
                            let _ = PostMessageW(Some(window.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
                        }
                    });
                }
                _ => {}
            },
        ));

        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).into() {
            TranslateMessage(&message);
            DispatchMessageW(&message);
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
            WM_CLOSE => {
                taskbar::TASKBAR.with_borrow_mut(|taskbar| {
                    taskbar.cleanup();
                });

                DestroyWindow(hwnd);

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

unsafe fn update_window_position() {
    let position = get_stats_position();

    TASKBAR_WINDOW.with(|lock| {
        if let Some(window) = lock.get() {
            window.update_position(position);
        }
    });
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

fn get_or_create_app_dir(directory_name: &str) -> io::Result<PathBuf> {
    let appdata = env::var_os("APPDATA").ok_or_else(|| {
        io::Error::new(
            ErrorKind::NotFound,
            "APPDATA environment variable is not set",
        )
    })?;

    let application_directory = PathBuf::from(appdata).join(directory_name);
    fs::create_dir_all(&application_directory).expect("Can't create application directory");

    Ok(application_directory)
}
