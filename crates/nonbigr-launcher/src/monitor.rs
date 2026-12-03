//! Live measurements of this PC, once a second, from Windows' own performance counters (the
//! ones Task Manager shows): processor use, the graphics card's 3D engine use and its memory in
//! use, system memory in use, and, while one of the launcher's processes runs, that process's
//! memory and graphics memory. A counter Windows does not offer is shown as unavailable, never
//! as a number.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use windows_sys::Win32::System::Performance::{
    PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA,
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
};

/// Seconds of history kept for the graphs.
pub const HISTORY: usize = 120;

#[derive(Clone, Default, Debug)]
pub struct Sample {
    pub cpu: Option<f32>,
    pub gpu: Option<f32>,
    /// Bytes of dedicated graphics memory in use on the busiest card.
    pub vram: Option<u64>,
    pub ram_used: u64,
    pub ram_total: u64,
    /// The watched process (`watch`): its working set and dedicated graphics memory.
    pub proc_ram: Option<u64>,
    pub proc_vram: Option<u64>,
    /// The launcher's own working set (what it takes in memory, the game not counted).
    pub own_ram: Option<u64>,
}

#[derive(Default)]
pub struct Metrics {
    pub now: Sample,
    pub cpu: VecDeque<f32>,
    pub gpu: VecDeque<f32>,
    pub vram: VecDeque<f32>,
    pub ram: VecDeque<f32>,
    pub samples: u64,
}

fn push(q: &mut VecDeque<f32>, v: f32) {
    if q.len() == HISTORY {
        q.pop_front();
    }
    q.push_back(v);
}

pub struct Monitor {
    pub metrics: Arc<Mutex<Metrics>>,
    /// The process to follow (0: none).
    pub watch: Arc<AtomicU32>,
    stop: Arc<AtomicBool>,
}

impl Drop for Monitor {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

struct Query {
    q: PDH_HQUERY,
    cpu: Option<PDH_HCOUNTER>,
    gpu: Option<PDH_HCOUNTER>,
    vram: Option<PDH_HCOUNTER>,
    proc_vram: Option<PDH_HCOUNTER>,
}

impl Query {
    fn open() -> Option<Query> {
        let mut q: PDH_HQUERY = std::ptr::null_mut();
        // SAFETY: a null data source (live counters) and a valid out pointer.
        if unsafe { PdhOpenQueryW(std::ptr::null(), 0, &mut q) } != 0 {
            return None;
        }
        let add = |path: &str| {
            let w = wide(path);
            let mut c: PDH_HCOUNTER = std::ptr::null_mut();
            // SAFETY: an open query, a NUL-terminated path, a valid out pointer.
            (unsafe { PdhAddEnglishCounterW(q, w.as_ptr(), 0, &mut c) } == 0).then_some(c)
        };
        Some(Query {
            cpu: add(r"\Processor Information(_Total)\% Processor Utility").or_else(|| add(r"\Processor(_Total)\% Processor Time")),
            gpu: add(r"\GPU Engine(*engtype_3D)\Utilization Percentage"),
            vram: add(r"\GPU Adapter Memory(*)\Dedicated Usage"),
            proc_vram: add(r"\GPU Process Memory(*)\Dedicated Usage"),
            q,
        })
    }

    /// Every instance's value of a counter, by instance name.
    fn values(c: PDH_HCOUNTER) -> Vec<(String, f64)> {
        const NOCAP100: u32 = 0x8000;
        let (mut size, mut count) = (0u32, 0u32);
        // SAFETY: a size query (null buffer).
        let r = unsafe { PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE | NOCAP100, &mut size, &mut count, std::ptr::null_mut()) };
        if r != PDH_MORE_DATA || size == 0 {
            return Vec::new();
        }
        // The items, then the names they point at, in one buffer of `size` bytes.
        let mut buf = vec![0u64; (size as usize).div_ceil(8)];
        let items = buf.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
        // SAFETY: a buffer of at least `size` bytes, 8-aligned.
        if unsafe { PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE | NOCAP100, &mut size, &mut count, items) } != 0 {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(count as usize);
        for i in 0..count as usize {
            // SAFETY: `count` items were written at the buffer's start; each name is a
            // NUL-terminated string inside the same buffer.
            let item = unsafe { *items.add(i) };
            let status = item.FmtValue.CStatus;
            if status != PDH_CSTATUS_VALID_DATA && status != PDH_CSTATUS_NEW_DATA {
                continue;
            }
            let name = unsafe {
                let p = item.szName;
                let mut n = 0;
                while *p.add(n) != 0 {
                    n += 1;
                }
                String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
            };
            // SAFETY: the double member, as PDH_FMT_DOUBLE asked.
            out.push((name, unsafe { item.FmtValue.Anonymous.doubleValue }));
        }
        out
    }
}

impl Drop for Query {
    fn drop(&mut self) {
        // SAFETY: the query opened in `open`.
        unsafe { PdhCloseQuery(self.q) };
    }
}

/// The adapter part of a GPU counter instance (`luid_0x..._0x..._phys_0`).
fn adapter(instance: &str) -> &str {
    let start = instance.find("luid_").unwrap_or(0);
    let rest = &instance[start..];
    match rest.find("_phys_") {
        Some(p) => &rest[..p],
        None => rest,
    }
}

/// The 3D engine's use of the busiest card: per card, the processes' shares summed.
pub fn busiest_engine(values: &[(String, f64)]) -> Option<f32> {
    let mut per: Vec<(&str, f64)> = Vec::new();
    for (name, v) in values {
        let a = adapter(name);
        match per.iter_mut().find(|(k, _)| *k == a) {
            Some(e) => e.1 += v,
            None => per.push((a, *v)),
        }
    }
    per.iter().map(|(_, v)| v.clamp(0.0, 100.0) as f32).reduce(f32::max)
}

/// One process's value from a per-process GPU counter (`pid_1234_luid_...`), summed over cards.
pub fn of_process(values: &[(String, f64)], pid: u32) -> Option<u64> {
    let tag = format!("pid_{pid}_");
    let mut found = false;
    let sum: f64 = values
        .iter()
        .filter(|(n, _)| n.starts_with(&tag))
        .map(|(_, v)| {
            found = true;
            *v
        })
        .sum();
    found.then_some(sum as u64)
}

fn process_ram(pid: u32) -> Option<u64> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
    // SAFETY: a handle opened for querying, closed below; a zeroed structure with its size.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut m: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
        m.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
        let ok = K32GetProcessMemoryInfo(h, &mut m, m.cb) != 0;
        CloseHandle(h);
        ok.then_some(m.WorkingSetSize as u64)
    }
}

pub fn start() -> Monitor {
    let metrics = Arc::new(Mutex::new(Metrics::default()));
    let watch = Arc::new(AtomicU32::new(0));
    let stop = Arc::new(AtomicBool::new(false));
    let (m, w, s) = (metrics.clone(), watch.clone(), stop.clone());
    std::thread::Builder::new()
        .name("monitor".into())
        .spawn(move || {
            let query = Query::open();
            if let Some(q) = &query {
                // SAFETY: the open query; rates need a first collection to compare against.
                unsafe { PdhCollectQueryData(q.q) };
            }
            while !s.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_secs(1));
                let (total, free) = crate::system::ram();
                let mut sample = Sample { ram_used: total.saturating_sub(free), ram_total: total, ..Sample::default() };
                if let Some(q) = &query
                    // SAFETY: the open query.
                    && unsafe { PdhCollectQueryData(q.q) } == 0
                {
                    sample.cpu = q.cpu.map(Query::values).and_then(|v| v.first().map(|x| x.1.clamp(0.0, 100.0) as f32));
                    sample.gpu = q.gpu.map(Query::values).and_then(|v| busiest_engine(&v));
                    sample.vram = q.vram.map(Query::values).and_then(|v| v.iter().map(|x| x.1 as u64).max());
                    let pid = w.load(Ordering::Relaxed);
                    if pid != 0 {
                        sample.proc_vram = q.proc_vram.map(Query::values).and_then(|v| of_process(&v, pid));
                    }
                }
                let pid = w.load(Ordering::Relaxed);
                if pid != 0 {
                    sample.proc_ram = process_ram(pid);
                }
                sample.own_ram = process_ram(std::process::id());
                let Ok(mut g) = m.lock() else { break };
                if let Some(v) = sample.cpu {
                    push(&mut g.cpu, v);
                }
                if let Some(v) = sample.gpu {
                    push(&mut g.gpu, v);
                }
                if let Some(v) = sample.vram {
                    push(&mut g.vram, v as f32);
                }
                if total > 0 {
                    push(&mut g.ram, sample.ram_used as f32 / total as f32 * 100.0);
                }
                g.now = sample;
                g.samples += 1;
            }
        })
        .ok();
    Monitor { metrics, watch, stop }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_busiest_cards_engine_use_is_its_processes_summed() {
        let v = vec![
            ("pid_10_luid_0x0_0x1_phys_0_eng_0_engtype_3D".to_string(), 30.0),
            ("pid_11_luid_0x0_0x1_phys_0_eng_0_engtype_3D".to_string(), 25.0),
            ("pid_12_luid_0x0_0x2_phys_0_eng_0_engtype_3D".to_string(), 40.0),
        ];
        assert_eq!(busiest_engine(&v), Some(55.0));
        assert_eq!(busiest_engine(&[]), None);
    }

    #[test]
    fn a_processes_graphics_memory_is_found_by_its_id() {
        let v = vec![("pid_42_luid_0x0_0x1_phys_0".to_string(), 1024.0), ("pid_420_luid_0x0_0x1_phys_0".to_string(), 7.0)];
        assert_eq!(of_process(&v, 42), Some(1024));
        assert_eq!(of_process(&v, 7), None);
    }

    #[test]
    fn this_pcs_counters_answer() {
        let mon = start();
        std::thread::sleep(Duration::from_millis(2300));
        let m = mon.metrics.lock().unwrap();
        assert!(m.samples >= 1, "a sample a second");
        assert!(m.now.ram_total > 0 && m.now.ram_used > 0);
        assert!(m.now.cpu.is_some(), "the processor counter is on every Windows");
    }
}
