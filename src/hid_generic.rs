//! Generic Win32 HID bridge exposing standard WebHID semantics (`HIDDevice`)
//! to the embedded `@openmouse/protocol` driver engine (65+ mouse brands).
//!
//! Keeps Cosmic Byte Sentinel (`248A:5B2E/5B2F`) cleanly isolated in `hid_win.rs`
//! so verified M019 handling stays first-class while every other supported mouse
//! communicates natively over Win32 HID without Chromium permission prompts.

use serde::Serialize;
use std::collections::{BTreeSet, HashMap};
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use windows_sys::core::GUID;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW,
    SetupDiGetDeviceInterfaceDetailW, DIGCF_DEVICEINTERFACE, DIGCF_PRESENT,
    SP_DEVICE_INTERFACE_DATA, SP_DEVICE_INTERFACE_DETAIL_DATA_W,
};
use windows_sys::Win32::Devices::HumanInterfaceDevice::{
    HidD_FreePreparsedData, HidD_GetAttributes, HidD_GetFeature, HidD_GetHidGuid,
    HidD_GetManufacturerString, HidD_GetPreparsedData, HidD_GetProductString, HidD_SetFeature,
    HidD_SetOutputReport, HidP_Feature, HidP_GetButtonCaps, HidP_GetCaps, HidP_GetValueCaps,
    HidP_Input, HidP_Output, HIDD_ATTRIBUTES, HIDP_BUTTON_CAPS, HIDP_CAPS, HIDP_VALUE_CAPS,
};
use windows_sys::Win32::Foundation::{
    CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, ReadFile, WriteFile, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::Win32::System::IO::CancelIoEx;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenericReportInfo {
    pub report_id: u8,
    pub byte_len: u16,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenericHidDeviceInfo {
    pub path: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub version: u16,
    pub product_name: String,
    pub manufacturer: String,
    pub usage_page: u16,
    pub usage: u16,
    pub input_len: u16,
    pub output_len: u16,
    pub feature_len: u16,
    pub input_reports: Vec<GenericReportInfo>,
    pub output_reports: Vec<GenericReportInfo>,
    pub feature_reports: Vec<GenericReportInfo>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenericInputEvent {
    pub path: String,
    pub report_id: u8,
    pub data: Vec<u8>,
}

fn wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn read_hid_string(h: HANDLE, is_manufacturer: bool) -> String {
    let mut buf = [0u16; 128];
    let ok = unsafe {
        if is_manufacturer {
            HidD_GetManufacturerString(h, buf.as_mut_ptr() as *mut _, (buf.len() * 2) as u32)
        } else {
            HidD_GetProductString(h, buf.as_mut_ptr() as *mut _, (buf.len() * 2) as u32)
        }
    };
    if ok != 0 {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        OsString::from_wide(&buf[..len])
            .to_string_lossy()
            .trim()
            .to_string()
    } else {
        String::new()
    }
}

unsafe fn collect_report_ids(
    pp: isize,
    report_type: i32,
    btn_count: u16,
    val_count: u16,
    total_len: u16,
) -> Vec<GenericReportInfo> {
    if total_len == 0 {
        return Vec::new();
    }
    let mut ids = BTreeSet::<u8>::new();
    if btn_count > 0 {
        let mut len = btn_count;
        let mut caps: Vec<HIDP_BUTTON_CAPS> = vec![std::mem::zeroed(); btn_count as usize];
        let st = HidP_GetButtonCaps(report_type, caps.as_mut_ptr(), &mut len, pp);
        if st >= 0 {
            for c in caps.iter().take(len as usize) {
                ids.insert(c.ReportID);
            }
        }
    }
    if val_count > 0 {
        let mut len = val_count;
        let mut caps: Vec<HIDP_VALUE_CAPS> = vec![std::mem::zeroed(); val_count as usize];
        let st = HidP_GetValueCaps(report_type, caps.as_mut_ptr(), &mut len, pp);
        if st >= 0 {
            for c in caps.iter().take(len as usize) {
                ids.insert(c.ReportID);
            }
        }
    }
    if ids.is_empty() {
        ids.insert(0);
    }
    let body_len = total_len.saturating_sub(1);
    ids.into_iter()
        .map(|report_id| GenericReportInfo {
            report_id,
            byte_len: body_len,
        })
        .collect()
}

pub fn enumerate_all_hid() -> Vec<GenericHidDeviceInfo> {
    let mut out = Vec::new();
    unsafe {
        let mut guid = GUID {
            data1: 0,
            data2: 0,
            data3: 0,
            data4: [0; 8],
        };
        HidD_GetHidGuid(&mut guid);
        let hdev = SetupDiGetClassDevsW(
            &guid,
            std::ptr::null(),
            std::ptr::null_mut(),
            DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
        );
        if hdev == INVALID_HANDLE_VALUE as isize {
            return out;
        }
        let mut index = 0u32;
        loop {
            let mut did: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
            did.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
            if SetupDiEnumDeviceInterfaces(hdev, std::ptr::null(), &guid, index, &mut did) == 0 {
                break;
            }
            index += 1;

            let mut required = 0u32;
            SetupDiGetDeviceInterfaceDetailW(
                hdev,
                &did,
                std::ptr::null_mut(),
                0,
                &mut required,
                std::ptr::null_mut(),
            );
            if required == 0 {
                continue;
            }
            let mut raw = vec![0u8; required as usize];
            let detail = raw.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
            (*detail).cbSize = if cfg!(target_pointer_width = "64") { 8 } else { 6 };
            if SetupDiGetDeviceInterfaceDetailW(
                hdev,
                &did,
                detail,
                required,
                &mut required,
                std::ptr::null_mut(),
            ) == 0
            {
                continue;
            }
            let path_ptr = (*detail).DevicePath.as_ptr();
            let mut plen = 0usize;
            while *path_ptr.add(plen) != 0 {
                plen += 1;
            }
            let path = String::from_utf16_lossy(std::slice::from_raw_parts(path_ptr, plen));

            let wide = wide_null(&path);
            let h = CreateFileW(
                wide.as_ptr(),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            );
            if h == INVALID_HANDLE_VALUE {
                continue;
            }

            let mut attrs: HIDD_ATTRIBUTES = std::mem::zeroed();
            attrs.Size = std::mem::size_of::<HIDD_ATTRIBUTES>() as u32;
            let got_attrs = HidD_GetAttributes(h, &mut attrs) != 0;

            let mut caps: HIDP_CAPS = std::mem::zeroed();
            let mut pp = std::mem::zeroed();
            let (got_caps, in_reps, out_reps, feat_reps) = if HidD_GetPreparsedData(h, &mut pp) != 0
            {
                let ok = HidP_GetCaps(pp, &mut caps) != 0;
                let ir = if ok {
                    collect_report_ids(
                        pp,
                        HidP_Input,
                        caps.NumberInputButtonCaps,
                        caps.NumberInputValueCaps,
                        caps.InputReportByteLength,
                    )
                } else {
                    Vec::new()
                };
                let or = if ok {
                    collect_report_ids(
                        pp,
                        HidP_Output,
                        caps.NumberOutputButtonCaps,
                        caps.NumberOutputValueCaps,
                        caps.OutputReportByteLength,
                    )
                } else {
                    Vec::new()
                };
                let fr = if ok {
                    collect_report_ids(
                        pp,
                        HidP_Feature,
                        caps.NumberFeatureButtonCaps,
                        caps.NumberFeatureValueCaps,
                        caps.FeatureReportByteLength,
                    )
                } else {
                    Vec::new()
                };
                HidD_FreePreparsedData(pp);
                (ok, ir, or, fr)
            } else {
                (false, Vec::new(), Vec::new(), Vec::new())
            };

            let product_name = read_hid_string(h, false);
            let manufacturer = read_hid_string(h, true);
            CloseHandle(h);

            if !got_attrs || !got_caps || attrs.VendorID == 0 {
                continue;
            }

            out.push(GenericHidDeviceInfo {
                path,
                vendor_id: attrs.VendorID,
                product_id: attrs.ProductID,
                version: attrs.VersionNumber,
                product_name,
                manufacturer,
                usage_page: caps.UsagePage,
                usage: caps.Usage,
                input_len: caps.InputReportByteLength,
                output_len: caps.OutputReportByteLength,
                feature_len: caps.FeatureReportByteLength,
                input_reports: in_reps,
                output_reports: out_reps,
                feature_reports: feat_reps,
            });
        }
        SetupDiDestroyDeviceInfoList(hdev);
    }
    out.sort_by_key(|d| (d.vendor_id, d.product_id, d.usage_page, d.usage));
    out
}

struct OpenDev {
    handle: isize,
    in_len: usize,
    out_len: usize,
    feat_len: usize,
    stop: Arc<AtomicBool>,
}

pub struct GenericHidManager {
    open_devs: Mutex<HashMap<String, OpenDev>>,
    events: Arc<Mutex<Vec<GenericInputEvent>>>,
}

impl GenericHidManager {
    pub fn new() -> Self {
        Self {
            open_devs: Mutex::new(HashMap::new()),
            events: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn drain_input_events(&self) -> Vec<GenericInputEvent> {
        self.events
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default()
    }

    pub fn open(&self, path: &str) -> Result<(), String> {
        if self.open_devs.lock().map(|m| m.contains_key(path)).unwrap_or(false) {
            return Ok(());
        }
        let info = enumerate_all_hid()
            .into_iter()
            .find(|d| d.path.eq_ignore_ascii_case(path))
            .ok_or_else(|| "HID interface no longer present".to_string())?;

        let wide = wide_null(path);
        let h = unsafe {
            CreateFileW(
                wide.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            )
        };
        if h == INVALID_HANDLE_VALUE {
            return Err(format!(
                "Cannot open HID device {:04X}:{:04X} (may be locked by OS or another app)",
                info.vendor_id, info.product_id
            ));
        }

        let stop = Arc::new(AtomicBool::new(false));
        let in_len = info.input_len as usize;
        let out_len = info.output_len as usize;
        let feat_len = info.feature_len as usize;
        let h_raw = h as isize;

        if in_len > 0 {
            let stop_c = Arc::clone(&stop);
            let ev_q = Arc::clone(&self.events);
            let path_c = path.to_string();
            let _ = thread::Builder::new()
                .name("omnimouse-hid-in".into())
                .spawn(move || {
                    let mut buf = vec![0u8; in_len.max(64)];
                    let mut read_bytes = 0u32;
                    while !stop_c.load(Ordering::Relaxed) {
                        let ok = unsafe {
                            ReadFile(
                                h_raw as HANDLE,
                                buf.as_mut_ptr() as *mut _,
                                in_len as u32,
                                &mut read_bytes,
                                std::ptr::null_mut(),
                            )
                        };
                        if ok == 0 || stop_c.load(Ordering::Relaxed) {
                            break;
                        }
                        if read_bytes > 0 {
                            let n = (read_bytes as usize).min(buf.len());
                            let report_id = buf[0];
                            let data = buf[1..n].to_vec();
                            if let Ok(mut q) = ev_q.lock() {
                                q.push(GenericInputEvent {
                                    path: path_c.clone(),
                                    report_id,
                                    data,
                                });
                                if q.len() > 256 {
                                    let drain = q.len() - 256;
                                    q.drain(0..drain);
                                }
                            }
                        }
                    }
                });
        }

        if let Ok(mut m) = self.open_devs.lock() {
            m.insert(
                path.to_string(),
                OpenDev {
                    handle: h_raw,
                    in_len,
                    out_len,
                    feat_len,
                    stop,
                },
            );
        }
        Ok(())
    }

    pub fn close(&self, path: &str) {
        if let Ok(mut m) = self.open_devs.lock() {
            if let Some(dev) = m.remove(path) {
                dev.stop.store(true, Ordering::Relaxed);
                unsafe {
                    if dev.in_len > 0 {
                        CancelIoEx(dev.handle as HANDLE, std::ptr::null());
                    }
                    CloseHandle(dev.handle as HANDLE);
                }
            }
        }
    }

    pub fn close_all(&self) {
        let keys: Vec<String> = self
            .open_devs
            .lock()
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default();
        for k in keys {
            self.close(&k);
        }
    }

    pub fn send_feature(&self, path: &str, report_id: u8, data: &[u8]) -> Result<(), String> {
        let (h_raw, feat_len) = {
            let m = self.open_devs.lock().map_err(|_| "HID lock error".to_string())?;
            let dev = m.get(path).ok_or_else(|| "HID device not open".to_string())?;
            (dev.handle, dev.feat_len.max(1 + data.len()))
        };
        let mut buf = vec![0u8; feat_len];
        buf[0] = report_id;
        let copy = data.len().min(feat_len.saturating_sub(1));
        buf[1..1 + copy].copy_from_slice(&data[..copy]);
        let ok = unsafe { HidD_SetFeature(h_raw as HANDLE, buf.as_ptr() as *const _, feat_len as u32) };
        if ok != 0 {
            Ok(())
        } else {
            Err(format!("HidD_SetFeature failed for report 0x{report_id:02X}"))
        }
    }

    pub fn receive_feature(&self, path: &str, report_id: u8) -> Result<Vec<u8>, String> {
        let (h_raw, feat_len) = {
            let m = self.open_devs.lock().map_err(|_| "HID lock error".to_string())?;
            let dev = m.get(path).ok_or_else(|| "HID device not open".to_string())?;
            if dev.feat_len == 0 {
                return Err("Device reports zero feature report length".into());
            }
            (dev.handle, dev.feat_len)
        };
        let mut buf = vec![0u8; feat_len];
        buf[0] = report_id;
        let ok = unsafe { HidD_GetFeature(h_raw as HANDLE, buf.as_mut_ptr() as *mut _, feat_len as u32) };
        if ok != 0 {
            Ok(buf)
        } else {
            Err(format!("HidD_GetFeature failed for report 0x{report_id:02X}"))
        }
    }

    pub fn send_report(&self, path: &str, report_id: u8, data: &[u8]) -> Result<(), String> {
        let (h_raw, out_len) = {
            let m = self.open_devs.lock().map_err(|_| "HID lock error".to_string())?;
            let dev = m.get(path).ok_or_else(|| "HID device not open".to_string())?;
            (dev.handle, dev.out_len.max(1 + data.len()))
        };
        let mut buf = vec![0u8; out_len];
        buf[0] = report_id;
        let copy = data.len().min(out_len.saturating_sub(1));
        buf[1..1 + copy].copy_from_slice(&data[..copy]);
        let mut written = 0u32;
        let ok = unsafe {
            WriteFile(
                h_raw as HANDLE,
                buf.as_ptr() as *const _,
                out_len as u32,
                &mut written,
                std::ptr::null_mut(),
            )
        };
        if ok != 0 {
            return Ok(());
        }
        let fb = unsafe { HidD_SetOutputReport(h_raw as HANDLE, buf.as_ptr() as *const _, out_len as u32) };
        if fb != 0 {
            Ok(())
        } else {
            Err(format!("Output report 0x{report_id:02X} failed"))
        }
    }
}

impl Drop for GenericHidManager {
    fn drop(&mut self) {
        self.close_all();
    }
}
