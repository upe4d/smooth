//! Резервный путь для Intel, AMD и систем без NVML. Счётчики ограничены одним адаптером.
use super::Gpu;
use std::collections::BTreeMap;
use windows::core::HSTRING;
use windows::Wdk::Graphics::Direct3D::*;
use windows::Win32::Foundation::LUID;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::Performance::*;

struct Query(PDH_HQUERY);
impl Drop for Query {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.0);
        }
    }
}

pub(super) struct Counters {
    query: Query,
    engine: PDH_HCOUNTER,
    dedicated: PDH_HCOUNTER,
    shared: PDH_HCOUNTER,
    id: LUID,
    prefix: String,
    name: String,
    memory: u64,
}

fn adapter() -> Option<DXGI_ADAPTER_DESC1> {
    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }.ok()?;
    for index in 0..32 {
        let Ok(device) = (unsafe { factory.EnumAdapters1(index) }) else { break };
        let Ok(info) = (unsafe { device.GetDesc1() }) else { continue };
        if info.Flags & (DXGI_ADAPTER_FLAG_SOFTWARE.0 | DXGI_ADAPTER_FLAG_REMOTE.0) as u32 == 0 && info.VendorId != 0 && info.DedicatedVideoMemory + info.SharedSystemMemory > 0 {
            return Some(info);
        }
    }
    None
}

impl Counters {
    pub(super) fn new() -> Option<Self> {
        let device = adapter()?;
        let mut h = PDH_HQUERY::default();
        if unsafe { PdhOpenQueryW(None, 0, &mut h) } != 0 {
            return None;
        }
        let query = Query(h);
        let add = |path: &str| {
            let mut counter = PDH_HCOUNTER::default();
            if unsafe { PdhAddEnglishCounterW(h, &HSTRING::from(path), 0, &mut counter) } == 0 {
                counter
            } else {
                PDH_HCOUNTER::default()
            }
        };
        let engine = add(r"\GPU Engine(*)\Utilization Percentage");
        let dedicated = add(r"\GPU Adapter Memory(*)\Dedicated Usage");
        let shared = add(r"\GPU Adapter Memory(*)\Shared Usage");
        let id = device.AdapterLuid;
        let prefix = format!("luid_0x{:08x}_0x{:08x}_", id.HighPart, id.LowPart);
        let n = device.Description.iter().position(|v| *v == 0).unwrap_or(device.Description.len());
        let name = String::from_utf16_lossy(&device.Description[..n]);
        let memory = device.DedicatedVideoMemory as u64;
        unsafe {
            PdhCollectQueryData(h);
        }
        Some(Self { query, engine, dedicated, shared, id, prefix, name, memory })
    }

    fn values(&self, counter: PDH_HCOUNTER) -> Vec<(String, f64)> {
        let mut out = vec![];
        if counter.0.is_null() {
            return out;
        }
        let (mut size, mut count) = (0u32, 0u32);
        unsafe {
            if PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, None) != PDH_MORE_DATA || size == 0 || size > 16 * 1024 * 1024 {
                return out;
            }
            // PDH записывает структуры и строки в один выровненный буфер.
            let mut storage = vec![0u64; (size as usize).div_ceil(8)];
            let ptr = storage.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            if PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, Some(ptr)) != 0 || count as usize > size_of_val(&storage[..]) / size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>() {
                return out;
            }
            for item in std::slice::from_raw_parts(ptr, count as usize) {
                if item.szName.is_null() || !matches!(item.FmtValue.CStatus, PDH_CSTATUS_VALID_DATA | PDH_CSTATUS_NEW_DATA) {
                    continue;
                }
                let value = item.FmtValue.Anonymous.doubleValue;
                if !value.is_finite() || value < 0.0 {
                    continue;
                }
                let Ok(mut name) = item.szName.to_string() else { continue };
                name.make_ascii_lowercase();
                if let Some(key) = name.split_once(&self.prefix).map(|(_, key)| key) {
                    out.push((key.to_owned(), value));
                }
            }
        }
        out
    }

    pub(super) fn sample(&self) -> Option<Gpu> {
        let mut result = Gpu { name: self.name.clone(), memory_total: (self.memory > 0).then_some(self.memory), ..Default::default() };
        if unsafe { PdhCollectQueryData(self.query.0) } == 0 {
            let bytes = |h| {
                let v = self.values(h);
                (!v.is_empty()).then(|| v.iter().map(|(_, value)| *value as u64).sum())
            };
            result.utilization = busiest(self.values(self.engine));
            result.memory_used = bytes(self.dedicated);
            result.shared_used = bytes(self.shared);
        }
        if let Some(data) = sensors(self.id) {
            result.temperature = (1..=1500).contains(&data.Temperature).then_some((data.Temperature.saturating_add(5)) / 10);
            // Windows отдаёт десятые доли процента мощности. Ватты получаем только из NVML.
            result.power_percent = (1..=2000).contains(&data.Power).then_some(data.Power as f32 / 10.0);
            result.memory_clock_mhz = (1_000_000..=50_000_000_000).contains(&data.MemoryFrequency).then_some((data.MemoryFrequency / 1_000_000) as u32);
        }
        Some(result)
    }
}

/// Складываем вклад процессов внутри одного движка, затем выбираем наиболее загруженный.
fn busiest(entries: Vec<(String, f64)>) -> Option<u32> {
    let mut engines = BTreeMap::<String, f64>::new();
    for (key, value) in entries {
        let name = key.split_once("_engtype_").map_or(key.as_str(), |(s, _)| s);
        *engines.entry(name.to_string()).or_default() += value;
    }
    engines.into_values().reduce(f64::max).map(|x| x.round().clamp(0.0, 100.0) as u32)
}

fn sensors(id: LUID) -> Option<D3DKMT_ADAPTER_PERFDATA> {
    let mut req = D3DKMT_OPENADAPTERFROMLUID { AdapterLuid: id, hAdapter: 0 };
    unsafe {
        D3DKMTOpenAdapterFromLuid(&mut req).ok().ok()?;
        let mut data = D3DKMT_ADAPTER_PERFDATA::default();
        let mut info = D3DKMT_QUERYADAPTERINFO {
            hAdapter: req.hAdapter,
            Type: KMTQAITYPE_ADAPTERPERFDATA,
            pPrivateDriverData: std::ptr::addr_of_mut!(data).cast(),
            PrivateDriverDataSize: size_of_val(&data) as u32,
        };
        let status = D3DKMTQueryAdapterInfo(&mut info);
        let _ = D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: req.hAdapter });
        status.ok().ok().map(|_| data)
    }
}

#[test]
fn engines_are_not_added_together() {
    assert_eq!(busiest(vec![]), None);
    assert_eq!(busiest(vec![("a".into(), 20.0), ("b".into(), 39.0), ("a".into(), 24.0)]), Some(44));
    assert_eq!(busiest(vec![("b".into(), 101.0)]), Some(100));
}
