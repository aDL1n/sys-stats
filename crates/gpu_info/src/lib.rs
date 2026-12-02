use crate::nvidia::NvidiaTemperatureSensor;
use std::collections::HashMap;
use std::mem::MaybeUninit;
use std::{error::Error, slice};
use windows::Win32::Foundation::LUID;
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, DXGI_ADAPTER_DESC1, IDXGIFactory1};
use windows::Win32::System::Performance::{
    PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE,
    PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA, PdhAddEnglishCounterW, PdhCloseQuery,
    PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
};
use windows::core::PCWSTR;

mod nvidia;

pub trait TemperatureSensor {
    fn get(&self) -> u32;
    fn get_threshold(&self) -> u32;
}

pub struct Gpu {
    total_vram: u64,
    used_vram: u64,
    load_pct: u32,

    temperature_sensor: Option<Box<dyn TemperatureSensor>>,
    pdh: PdhQuery,
}

impl Gpu {
    fn new(device_index: u32) -> Result<Self, Box<dyn Error>> {

        let adapter_description = adapter_description(device_index)?;

        Ok(Self {
            total_vram: total_vram(device_index)?,
            used_vram: 0,
            load_pct: 0,

            temperature_sensor: NvidiaTemperatureSensor::new(device_index),

            pdh: PdhQuery::new(adapter_description.AdapterLuid)?,
        })
    }

    pub fn refresh(&mut self) -> Result<(), Box<dyn Error>> {
        let (load_pct, used_vram) = self.pdh.sample()?;

        self.load_pct = load_pct;
        self.used_vram = used_vram;

        Ok(())
    }

    pub fn total_vram(&self) -> u64 {
        self.total_vram
    }

    pub fn used_vram(&self) -> u64 {
        self.used_vram
    }

    pub fn load_pct(&self) -> u32 {
        self.load_pct
    }

    pub fn temperature(&self) -> u32 {
        self.temperature_sensor
            .as_ref()
            .map_or(0, |sensor| sensor.get())
    }

    pub fn temperature_threshold(&self) -> u32 {
        self.temperature_sensor
        .as_ref()
        .map_or(100, |sensor| sensor.get_threshold())
    }
}

pub fn gpu(device_index: u32) -> Result<Gpu, Box<dyn Error>> {
    Gpu::new(device_index)
}

fn adapter_description(device_index: u32) -> Result<DXGI_ADAPTER_DESC1, Box<dyn Error>> {
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
        let adapter = factory.EnumAdapters1(device_index)?;
        let description = adapter.GetDesc1()?;

        Ok(description)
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

struct PdhQuery {
    query: QueryGuard,

    adapter_luid: String,

    usage_counter: PDH_HCOUNTER,
    vram_counter: PDH_HCOUNTER,

    usage_buffer: Vec<MaybeUninit<PDH_FMT_COUNTERVALUE_ITEM_W>>,
    vram_buffer: Vec<MaybeUninit<PDH_FMT_COUNTERVALUE_ITEM_W>>,
}

impl PdhQuery {
    fn new(adapter_luid: LUID) -> Result<Self, Box<dyn Error>> {
        let mut query = PDH_HQUERY::default();

        check_pdh(
            unsafe { PdhOpenQueryW(None, 0, &mut query) },
            "PdhOpenQueryW",
        )?;

        let query = QueryGuard(query);

        let usage_counter = add_counter(query.0, "\\GPU Engine(*)\\Utilization Percentage")?;
        let vram_counter = add_counter(query.0, "\\GPU Adapter Memory(*)\\Dedicated Usage")?;

        check_pdh(
            unsafe { PdhCollectQueryData(query.0) },
            "PdhCollectQueryData(initial)",
        )?;

        Ok(Self {
            query,

            adapter_luid: format_luid(adapter_luid),

            usage_counter,
            vram_counter,

            usage_buffer: Vec::new(),
            vram_buffer: Vec::new(),
        })
    }

    fn sample(&mut self) -> Result<(u32, u64), Box<dyn Error>> {
        check_pdh(
            unsafe { PdhCollectQueryData(self.query.0) },
            "PdhCollectQueryData",
        )?;

        let usage = read_gpu_usage(
            self.usage_counter,
            &mut self.usage_buffer,
            self.adapter_luid.as_str(),
        )?;
        let vram = read_gpu_memory(
            self.vram_counter,
            &mut self.vram_buffer,
            self.adapter_luid.as_str(),
        )?;

        Ok((
            usage.clamp(0.0, 100.0).round() as u32,
            vram.max(0.0).round() as u64,
        ))
    }
}

fn read_gpu_usage(
    counter: PDH_HCOUNTER,
    buffer: &mut Vec<MaybeUninit<PDH_FMT_COUNTERVALUE_ITEM_W>>,
    adapter_luid: &str,
) -> Result<f64, Box<dyn Error>> {
    let mut engines: HashMap<String, f64> = HashMap::new();

    for_each_counter_value(counter, buffer, |instance_name, value| {
        let instance_name = instance_name.to_ascii_lowercase();

        if !instance_name.contains(adapter_luid) {
            return;
        }

        let Some(engine_start) = instance_name.find("_phys_") else {
            return;
        };

        let engine = instance_name[engine_start..].to_owned();

        *engines.entry(engine).or_default() += value.max(0.0);
    })?;

    Ok(engines.into_values().fold(0.0_f64, f64::max))
}

fn read_gpu_memory(
    counter: PDH_HCOUNTER,
    buffer: &mut Vec<MaybeUninit<PDH_FMT_COUNTERVALUE_ITEM_W>>,
    adapter_luid: &str,
) -> Result<f64, Box<dyn Error>> {
    let mut total = 0.0;

    for_each_counter_value(counter, buffer, |instance_name, value| {
        let instance_name = instance_name.to_ascii_lowercase();

        if instance_name.contains(adapter_luid) {
            total += value.max(0.0);
        }
    })?;

    Ok(total)
}

fn for_each_counter_value(
    counter: PDH_HCOUNTER,
    buffer: &mut Vec<MaybeUninit<PDH_FMT_COUNTERVALUE_ITEM_W>>,
    mut visitor: impl FnMut(&str, f64),
) -> Result<(), Box<dyn Error>> {
    let mut bytes = 0;
    let mut count = 0;

    let status = unsafe {
        PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut bytes, &mut count, None)
    };

    if status != PDH_MORE_DATA {
        return Err(format!(
            "PdhGetFormattedCounterArrayW(size): \
             0x{status:08X}"
        )
        .into());
    }

    let item_size = size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
    let required_items = (bytes as usize).div_ceil(item_size);

    if buffer.len() < required_items {
        buffer.resize_with(required_items, MaybeUninit::uninit);
    }

    bytes = (buffer.len() * item_size) as u32;

    check_pdh(
        unsafe {
            PdhGetFormattedCounterArrayW(
                counter,
                PDH_FMT_DOUBLE,
                &mut bytes,
                &mut count,
                Some(buffer.as_mut_ptr().cast()),
            )
        },
        "PdhGetFormattedCounterArrayW(values)",
    )?;

    let items = unsafe {
        slice::from_raw_parts(
            buffer.as_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>(),
            count as usize,
        )
    };

    for item in items {
        let status = item.FmtValue.CStatus;

        if status != PDH_CSTATUS_VALID_DATA && status != PDH_CSTATUS_NEW_DATA {
            continue;
        }

        let value = unsafe { item.FmtValue.Anonymous.doubleValue };

        if !value.is_finite() || item.szName.is_null() {
            continue;
        }

        let Ok(instance_name) = (unsafe { item.szName.to_string() }) else {
            continue;
        };

        visitor(&instance_name, value);
    }

    Ok(())
}

fn format_luid(luid: LUID) -> String {
    format!(
        "luid_0x{:08x}_0x{:08x}",
        luid.HighPart as u32,
        luid.LowPart,
    )
}


fn add_counter(query: PDH_HQUERY, path: &str) -> Result<PDH_HCOUNTER, Box<dyn Error>> {
    let wide_path: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();

    let mut counter = PDH_HCOUNTER::default();

    check_pdh(
        unsafe { PdhAddEnglishCounterW(query, PCWSTR(wide_path.as_ptr()), 0, &mut counter) },
        "PdhAddEnglishCounterW",
    )?;

    Ok(counter)
}

struct QueryGuard(PDH_HQUERY);

impl Drop for QueryGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = PdhCloseQuery(self.0);
        }
    }
}

fn check_pdh(status: u32, operation: &str) -> Result<(), Box<dyn Error>> {
    if status == 0 {
        Ok(())
    } else {
        Err(format!("{operation}: 0x{status:08X}").into())
    }
}
