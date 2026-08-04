use std::mem::MaybeUninit;
use std::time::Duration;
use std::{error::Error, slice, thread};
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1};
use windows::Win32::System::Performance::{
    PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE,
    PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA, PdhAddEnglishCounterW, PdhCloseQuery,
    PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
};
use windows::core::PCWSTR;

mod nvidia;

pub trait GpuInfo {
    fn total_vram(&self) -> u64;
    fn used_vram(&self) -> u64;
    fn load_pct(&self) -> u32;
    fn temperature(&self) -> u32;
}

pub fn gpu(device_index: u32) -> Result<Box<dyn GpuInfo>, Box<dyn Error>> {
    if let Ok(gpu) = nvidia::gpu(device_index) {
        return Ok(Box::new(gpu));
    }

    let total_vram = total_vram(device_index)?;

    Ok(Box::new(WindowsGpuInfo { total_vram }))
}

struct WindowsGpuInfo {
    total_vram: u64,
}

impl GpuInfo for WindowsGpuInfo {
    fn total_vram(&self) -> u64 {
        self.total_vram
    }

    fn used_vram(&self) -> u64 {
        counter_values("\\GPU Adapter Memory(*)\\Dedicated Usage", false)
            .map(|values| values.into_iter().sum::<f64>().round() as u64)
            .unwrap_or_else(|error| {
                eprintln!("PDH VRAM error: {error}");
                0
            })
    }

    fn load_pct(&self) -> u32 {
        counter_values("\\GPU Engine(*)\\Utilization Percentage", true)
            .map(|values| values.into_iter().sum::<f64>().clamp(0.0, 100.0).round() as u32)
            .unwrap_or_else(|error| {
                eprintln!("PDH load error: {error}");
                0
            })
    }

    fn temperature(&self) -> u32 {
        0
    }
}

fn total_vram(device_index: u32) -> Result<u64, Box<dyn Error>> {
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
        let adapter = factory.EnumAdapters1(device_index)?;
        let description = adapter.GetDesc1()?;

        Ok(description.DedicatedVideoMemory as u64)
    }
}

struct QueryGuard(PDH_HQUERY);

impl Drop for QueryGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = PdhCloseQuery(self.0);
        }
    }
}

fn counter_values(counter_path: &str, second_sample: bool) -> Result<Vec<f64>, Box<dyn Error>> {
    let mut query = PDH_HQUERY::default();

    check_pdh(
        unsafe { PdhOpenQueryW(None, 0, &mut query) },
        "PdhOpenQueryW",
    )?;

    let query = QueryGuard(query);

    let wide_path: Vec<u16> = counter_path
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    let mut counter = PDH_HCOUNTER::default();

    check_pdh(
        unsafe { PdhAddEnglishCounterW(query.0, PCWSTR(wide_path.as_ptr()), 0, &mut counter) },
        "PdhAddEnglishCounterW",
    )?;

    check_pdh(
        unsafe { PdhCollectQueryData(query.0) },
        "PdhCollectQueryData",
    )?;

    if second_sample {
        thread::sleep(Duration::from_millis(100));

        check_pdh(
            unsafe { PdhCollectQueryData(query.0) },
            "PdhCollectQueryData(second)",
        )?;
    }

    let mut buffer_size = 0_u32;
    let mut item_count = 0_u32;

    let status = unsafe {
        PdhGetFormattedCounterArrayW(
            counter,
            PDH_FMT_DOUBLE,
            &mut buffer_size,
            &mut item_count,
            None,
        )
    };

    if status != PDH_MORE_DATA {
        return Err(format!("PdhGetFormattedCounterArrayW(size): 0x{status:08X}").into());
    }

    let item_size = size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
    let capacity = (buffer_size as usize + item_size - 1) / item_size;

    let mut buffer = Vec::<MaybeUninit<PDH_FMT_COUNTERVALUE_ITEM_W>>::with_capacity(capacity);

    check_pdh(
        unsafe {
            PdhGetFormattedCounterArrayW(
                counter,
                PDH_FMT_DOUBLE,
                &mut buffer_size,
                &mut item_count,
                Some(buffer.as_mut_ptr().cast()),
            )
        },
        "PdhGetFormattedCounterArrayW(values)",
    )?;

    let items = unsafe {
        slice::from_raw_parts(
            buffer.as_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>(),
            item_count as usize,
        )
    };

    let values = items
        .iter()
        .filter(|item| {
            item.FmtValue.CStatus == PDH_CSTATUS_VALID_DATA
                || item.FmtValue.CStatus == PDH_CSTATUS_NEW_DATA
        })
        .map(|item| unsafe { item.FmtValue.Anonymous.doubleValue })
        .filter(|value| value.is_finite())
        .collect();

    Ok(values)
}

fn check_pdh(status: u32, operation: &str) -> Result<(), Box<dyn Error>> {
    if status == 0 {
        Ok(())
    } else {
        Err(format!("{operation}: 0x{status:08X}").into())
    }
}
