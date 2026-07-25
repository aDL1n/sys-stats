use std::collections::VecDeque;
use std::mem::size_of;
use tray_icon::Icon;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Gdi::{GetDC, GetDIBits, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, GetObjectW};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetIconInfo, ICONINFO, IDI_APPLICATION, LoadIconW,
};

pub struct Position {
    pub x: u16,
    pub y: u16,
}

impl Position {
    pub fn new(x: u16, y: u16) -> Self {
        Self { x, y }
    }
}

pub fn rectangle(width: u16, height: u16, position: &Position) -> D2D_RECT_F {
    D2D_RECT_F {
        left: position.x as f32,
        top: (height + position.y) as f32,
        right: (width + position.x) as f32,
        bottom: position.y as f32,
    }
}

pub struct BoundedQueue<T> {
    capacity: usize,
    storage: VecDeque<T>,
}

impl<T> BoundedQueue<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            storage: VecDeque::with_capacity(capacity),
        }
    }

    pub fn push(&mut self, item: T) {
        if self.storage.len() == self.capacity {
            self.storage.pop_front();
        }
        self.storage.push_back(item);
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.storage.iter()
    }
}

pub unsafe fn get_client_rect(hwnd: HWND) -> RECT {
    let mut rect = RECT::default();
    GetClientRect(hwnd, &mut rect).ok();

    rect
}

pub fn get_app_icon() -> Icon {
    unsafe {
        let instance = GetModuleHandleW(None).unwrap_or_default();

        let icon = LoadIconW(Some(instance.into()), IDI_APPLICATION)
            .or_else(|_| LoadIconW(None, IDI_APPLICATION))
            .expect("Cannot load icon");

        let mut icon_info = ICONINFO::default();
        GetIconInfo(icon, &mut icon_info).unwrap();

        let bitmap_handle = if !icon_info.hbmColor.is_invalid() {
            icon_info.hbmColor
        } else {
            icon_info.hbmMask
        };

        let mut bitmap = BITMAP::default();
        GetObjectW(
            bitmap_handle.into(),
            size_of::<BITMAP>() as i32,
            Some(&mut bitmap as *mut _ as *mut _),
        );

        let width = bitmap.bmWidth;
        let height = if !icon_info.hbmColor.is_invalid() {
            bitmap.bmHeight.abs()
        } else {
            (bitmap.bmHeight / 2).abs()
        };

        let pixels = (width * height) as usize;
        let hdc = GetDC(None);

        let mut bitmap_info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };

        let mut bgra_buffer = vec![0u8; pixels * 4];

        let target_bitmap = if !icon_info.hbmColor.is_invalid() {
            icon_info.hbmColor
        } else {
            icon_info.hbmMask
        };

        GetDIBits(
            hdc,
            target_bitmap,
            0,
            height as u32,
            Some(bgra_buffer.as_mut_ptr() as *mut _),
            &mut bitmap_info,
            DIB_RGB_COLORS,
        );

        ReleaseDC(None, hdc);

        let mut rgba_buffer = vec![0u8; pixels * 4];
        for i in (0..bgra_buffer.len()).step_by(4) {
            rgba_buffer[i] = bgra_buffer[i + 2];
            rgba_buffer[i + 1] = bgra_buffer[i + 1];
            rgba_buffer[i + 2] = bgra_buffer[i];
            rgba_buffer[i + 3] = bgra_buffer[i + 3];
        }

        Icon::from_rgba(rgba_buffer, width as u32, height as u32).unwrap()
    }
}
