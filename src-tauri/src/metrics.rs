//! App resource monitor.
//!
//! The monitor keeps one `sysinfo::System` alive so CPU deltas stay meaningful,
//! then reports the Tauri process plus its WebView2 descendants. Plugin runs
//! use forced samples before/after a command: the difference in cumulative
//! CPU-milliseconds and disk bytes is a run-window measurement of the whole
//! process tree. That is intentionally coarser than "CPU used by this plugin",
//! because Web Workers share the WebView2 renderer process.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use chrono::Utc;
use serde::Serialize;
use sysinfo::{Pid, Process, ProcessesToUpdate, System};

const SNAPSHOT_CACHE_MS: u64 = 700;
const HISTORY_LEN: usize = 120;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceProcess {
    pub pid: u32,
    pub name: String,
    /// `app`, `webview-browser`, `webview-renderer`, `webview-gpu`,
    /// `webview-utility`, `webview`, or `helper`.
    pub role: String,
    /// Percent of one CPU core; may exceed 100 on a busy process.
    pub cpu_percent: f32,
    pub cpu_time_ms: u64,
    pub private_bytes: u64,
    pub working_set_bytes: u64,
    pub read_bytes: u64,
    pub written_bytes: u64,
    pub run_time_secs: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceHistoryPoint {
    pub timestamp: i64,
    pub machine_cpu_percent: f32,
    pub private_bytes: u64,
    pub working_set_bytes: u64,
    pub processes: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceSnapshot {
    pub sampled_at: i64,
    pub app_pid: u32,
    pub uptime_secs: u64,
    pub cpu_count: usize,
    /// Sum of per-process CPU percentages (100 = one full core).
    pub process_cpu_percent: f32,
    /// Normalized to the whole machine (0–100).
    pub machine_cpu_percent: f32,
    /// Accumulated CPU time across the app process tree.
    pub cpu_time_total_ms: u64,
    pub private_bytes: u64,
    pub working_set_bytes: u64,
    pub read_bytes_total: u64,
    pub written_bytes_total: u64,
    pub read_bytes_per_sec: u64,
    pub written_bytes_per_sec: u64,
    pub system_cpu_percent: f32,
    pub system_memory_total: u64,
    pub system_memory_used: u64,
    pub processes: Vec<ResourceProcess>,
    pub history: Vec<ResourceHistoryPoint>,
}

struct CachedSample {
    at: Instant,
    snapshot: ResourceSnapshot,
}

struct MonitorInner {
    system: Option<System>,
    last: Option<CachedSample>,
    history: VecDeque<ResourceHistoryPoint>,
}

pub struct ResourceMonitor {
    inner: Mutex<MonitorInner>,
}

impl ResourceMonitor {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(MonitorInner {
                system: System::new_all().ok(),
                last: None,
                history: VecDeque::with_capacity(HISTORY_LEN),
            }),
        }
    }

    /// `force` bypasses the short cache. Plugin probes use it so a command that
    /// finishes inside the cache window still gets a real before/after delta.
    pub fn snapshot(&self, force: bool) -> Result<ResourceSnapshot, String> {
        let mut inner = self.inner.lock().map_err(|_| "resources lock poisoned")?;
        let MonitorInner {
            system,
            last,
            history,
        } = &mut *inner;
        if !force {
            if let Some(cached) = last.as_ref() {
                if cached.at.elapsed() < Duration::from_millis(SNAPSHOT_CACHE_MS) {
                    return Ok(cached.snapshot.clone());
                }
            }
        }

        let system = system
            .as_mut()
            .ok_or_else(|| "系统信息不可用".to_string())?;
        let now = Instant::now();
        system.refresh_memory();
        system.refresh_cpu_usage();
        system.refresh_processes(ProcessesToUpdate::All, true);

        let app_pid = sysinfo::get_current_pid().map_err(|error| error.to_string())?;
        let tree = process_tree(system, app_pid);
        let cpu_count = system.cpus().len().max(1);
        let sampled_at = Utc::now().timestamp_millis();

        let mut processes = Vec::with_capacity(tree.len());
        let mut process_cpu_percent = 0.0_f32;
        let mut cpu_time_total_ms = 0_u64;
        let mut private_bytes = 0_u64;
        let mut working_set_bytes = 0_u64;
        let mut read_bytes_total = 0_u64;
        let mut written_bytes_total = 0_u64;
        let mut uptime_secs = 0_u64;

        for pid in tree {
            let Some(process) = system.process(pid) else {
                continue;
            };
            let name = process.name().to_string_lossy().to_string();
            let cmd = command_line(process);
            let (private, working) = process_memory(pid.as_u32())
                .unwrap_or_else(|| (process.memory(), process.memory()));
            let cpu_percent = finite(process.cpu_usage());
            let cpu_time_ms = process.accumulated_cpu_time();
            let disk = process.disk_usage();
            process_cpu_percent += cpu_percent;
            cpu_time_total_ms = cpu_time_total_ms.saturating_add(cpu_time_ms);
            private_bytes = private_bytes.saturating_add(private);
            working_set_bytes = working_set_bytes.saturating_add(working);
            read_bytes_total = read_bytes_total.saturating_add(disk.total_read_bytes);
            written_bytes_total = written_bytes_total.saturating_add(disk.total_written_bytes);
            if pid == app_pid {
                uptime_secs = process.run_time();
            }
            processes.push(ResourceProcess {
                pid: pid.as_u32(),
                role: role_for(pid, app_pid, &name, &cmd),
                name,
                cpu_percent,
                cpu_time_ms,
                private_bytes: private,
                working_set_bytes: working,
                read_bytes: disk.total_read_bytes,
                written_bytes: disk.total_written_bytes,
                run_time_secs: process.run_time(),
            });
        }

        processes.sort_by(|left, right| {
            right
                .private_bytes
                .cmp(&left.private_bytes)
                .then_with(|| right.cpu_percent.total_cmp(&left.cpu_percent))
        });

        let (read_bytes_per_sec, written_bytes_per_sec) = last
            .as_ref()
            .map(|previous| {
                let elapsed = now.duration_since(previous.at).as_secs_f64().max(0.001);
                (
                    ((read_bytes_total.saturating_sub(previous.snapshot.read_bytes_total)) as f64
                        / elapsed) as u64,
                    ((written_bytes_total.saturating_sub(previous.snapshot.written_bytes_total))
                        as f64
                        / elapsed) as u64,
                )
            })
            .unwrap_or((0, 0));

        let machine_cpu_percent = finite(process_cpu_percent / cpu_count as f32);
        let snapshot = ResourceSnapshot {
            sampled_at,
            app_pid: app_pid.as_u32(),
            uptime_secs,
            cpu_count,
            process_cpu_percent,
            machine_cpu_percent,
            cpu_time_total_ms,
            private_bytes,
            working_set_bytes,
            read_bytes_total,
            written_bytes_total,
            read_bytes_per_sec,
            written_bytes_per_sec,
            system_cpu_percent: finite(system.global_cpu_usage()),
            system_memory_total: system.total_memory(),
            system_memory_used: system.used_memory(),
            processes,
            history: history.iter().cloned().collect(),
        };

        let point = ResourceHistoryPoint {
            timestamp: sampled_at,
            machine_cpu_percent,
            private_bytes,
            working_set_bytes,
            processes: snapshot.processes.len(),
        };
        if history.len() >= HISTORY_LEN {
            history.pop_front();
        }
        history.push_back(point);
        *last = Some(CachedSample {
            at: now,
            snapshot: snapshot.clone(),
        });
        Ok(snapshot)
    }
}

fn process_tree(system: &System, app_pid: Pid) -> HashSet<Pid> {
    let mut children: HashMap<Pid, Vec<Pid>> = HashMap::new();
    for (pid, process) in system.processes() {
        if let Some(parent) = process.parent() {
            children.entry(parent).or_default().push(*pid);
        }
    }

    // Normally WebView2 is a descendant of the Tauri process. Some builds
    // reparent the browser process, so also accept WebView2 processes whose
    // command line points at this app's identifier.
    let mut roots = vec![app_pid];
    for pid in system.processes().keys() {
        if system.process(*pid).is_some_and(is_app_webview) {
            roots.push(*pid);
        }
    }

    let mut tree = HashSet::new();
    let mut queue: VecDeque<Pid> = roots.into_iter().collect();
    while let Some(pid) = queue.pop_front() {
        if !tree.insert(pid) {
            continue;
        }
        if let Some(kids) = children.get(&pid) {
            queue.extend(kids.iter().copied());
        }
    }
    tree
}

fn is_app_webview(process: &Process) -> bool {
    let name = process.name().to_string_lossy().to_ascii_lowercase();
    if !name.contains("msedgewebview2") {
        return false;
    }
    let cmd = command_line(process).to_ascii_lowercase();
    cmd.contains("com.yebian.notes") || cmd.contains("yebian")
}

fn command_line(process: &Process) -> String {
    process
        .cmd()
        .iter()
        .map(|part| part.to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ")
}

fn role_for(pid: Pid, app_pid: Pid, name: &str, cmd: &str) -> String {
    if pid == app_pid {
        return "app".into();
    }
    let lower = cmd.to_ascii_lowercase();
    let name_lower = name.to_ascii_lowercase();
    // Some WebView2 children expose an empty command line. Fall back to the
    // executable name so they are not mislabeled as unrelated helpers.
    let is_webview = name_lower.contains("msedgewebview2") || lower.contains("msedgewebview2");
    if !is_webview {
        return "helper".into();
    }
    if lower.contains("--type=renderer") {
        "webview-renderer".into()
    } else if lower.contains("--type=gpu-process") {
        "webview-gpu".into()
    } else if lower.contains("--type=utility") {
        "webview-utility".into()
    } else if lower.contains("--type=") {
        "webview".into()
    } else if lower.contains("msedgewebview2") {
        "webview-browser".into()
    } else {
        "webview".into()
    }
}

fn finite(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

#[cfg(windows)]
fn process_memory(pid: u32) -> Option<(u64, u64)> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::ProcessStatus::{
        GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX,
    };
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let mut counters: PROCESS_MEMORY_COUNTERS_EX = std::mem::zeroed();
        let ok = GetProcessMemoryInfo(
            handle,
            &mut counters as *mut PROCESS_MEMORY_COUNTERS_EX as *mut _,
            std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
        );
        CloseHandle(handle);
        (ok != 0).then(|| (counters.PrivateUsage as u64, counters.WorkingSetSize as u64))
    }
}

#[cfg(not(windows))]
fn process_memory(_pid: u32) -> Option<(u64, u64)> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_classifies_webview_children() {
        assert_eq!(
            role_for(
                Pid::from_u32(1),
                Pid::from_u32(1),
                "yebian.exe",
                "yebian.exe"
            ),
            "app"
        );
        assert_eq!(
            role_for(
                Pid::from_u32(2),
                Pid::from_u32(1),
                "msedgewebview2.exe",
                "msedgewebview2.exe --type=renderer",
            ),
            "webview-renderer"
        );
        assert_eq!(
            role_for(
                Pid::from_u32(3),
                Pid::from_u32(1),
                "msedgewebview2.exe",
                "msedgewebview2.exe --type=gpu-process",
            ),
            "webview-gpu"
        );
        assert_eq!(
            role_for(
                Pid::from_u32(4),
                Pid::from_u32(1),
                "msedgewebview2.exe",
                "msedgewebview2.exe --type=utility",
            ),
            "webview-utility"
        );
        assert_eq!(
            role_for(Pid::from_u32(5), Pid::from_u32(1), "msedgewebview2.exe", "",),
            "webview"
        );
        assert_eq!(
            role_for(
                Pid::from_u32(6),
                Pid::from_u32(1),
                "helper.exe",
                "helper.exe"
            ),
            "helper"
        );
    }

    #[test]
    fn snapshot_includes_the_current_process() {
        let monitor = ResourceMonitor::new();
        let snapshot = monitor.snapshot(true).expect("snapshot");
        assert!(snapshot.app_pid > 0);
        let app = snapshot
            .processes
            .iter()
            .find(|process| process.pid == snapshot.app_pid)
            .expect("app process");
        assert_eq!(snapshot.uptime_secs, app.run_time_secs);
        assert!(snapshot.cpu_count >= 1);
        assert!(snapshot.private_bytes > 0);
    }
}
