//! Universal Windows mouse settings (works with ANY connected mouse).

use serde::{Deserialize, Serialize};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetDoubleClickTime, SetDoubleClickTime, SwapMouseButton,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, SystemParametersInfoW, SM_SWAPBUTTON, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE,
    SPI_GETMOUSE, SPI_GETMOUSESPEED, SPI_GETWHEELSCROLLLINES, SPI_SETMOUSE, SPI_SETMOUSESPEED,
    SPI_SETWHEELSCROLLLINES,
};

pub const WHEEL_PAGESCROLL: u32 = u32::MAX;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WinMouseSettings {
    /// 1..=20 (default Windows = 10)
    pub pointer_speed: u32,
    /// Enhance pointer precision (acceleration)
    pub enhance_precision: bool,
    /// Lines per wheel notch (1..=100), ignored if `scroll_one_page` is true
    pub scroll_lines: u32,
    /// Scroll one full screen at a time instead of lines
    pub scroll_one_page: bool,
    /// Double-click interval in ms (200..=900, default = 500)
    pub double_click_ms: u32,
    /// Swap left and right primary mouse buttons
    pub swap_buttons: bool,
}

impl Default for WinMouseSettings {
    fn default() -> Self {
        Self {
            pointer_speed: 10,
            enhance_precision: false,
            scroll_lines: 3,
            scroll_one_page: false,
            double_click_ms: 500,
            swap_buttons: false,
        }
    }
}

pub fn read_system_mouse() -> WinMouseSettings {
    let mut s = WinMouseSettings::default();
    unsafe {
        let mut speed: u32 = 10;
        if SystemParametersInfoW(
            SPI_GETMOUSESPEED,
            0,
            &mut speed as *mut u32 as *mut _,
            0,
        ) != 0
        {
            s.pointer_speed = speed.clamp(1, 20);
        }

        let mut accel: [i32; 3] = [0; 3];
        if SystemParametersInfoW(
            SPI_GETMOUSE,
            0,
            accel.as_mut_ptr() as *mut _,
            0,
        ) != 0
        {
            s.enhance_precision = accel[2] != 0;
        }

        let mut lines: u32 = 3;
        if SystemParametersInfoW(
            SPI_GETWHEELSCROLLLINES,
            0,
            &mut lines as *mut u32 as *mut _,
            0,
        ) != 0
        {
            if lines == WHEEL_PAGESCROLL {
                s.scroll_one_page = true;
            } else {
                s.scroll_one_page = false;
                s.scroll_lines = lines.clamp(1, 100);
            }
        }

        s.double_click_ms = GetDoubleClickTime().clamp(200, 900);
        s.swap_buttons = GetSystemMetrics(SM_SWAPBUTTON) != 0;
    }
    s
}

pub fn apply_system_mouse(s: &WinMouseSettings) -> Result<(), String> {
    let flags = SPIF_UPDATEINIFILE | SPIF_SENDCHANGE;
    unsafe {
        let speed = s.pointer_speed.clamp(1, 20) as usize;
        if SystemParametersInfoW(SPI_SETMOUSESPEED, 0, speed as *mut _, flags) == 0 {
            return Err("Failed to update Windows pointer speed".into());
        }

        let mut accel: [i32; 3] = if s.enhance_precision {
            [6, 10, 1]
        } else {
            [0, 0, 0]
        };
        if SystemParametersInfoW(SPI_SETMOUSE, 0, accel.as_mut_ptr() as *mut _, flags) == 0 {
            return Err("Failed to update Enhance Pointer Precision".into());
        }

        let lines = if s.scroll_one_page {
            WHEEL_PAGESCROLL
        } else {
            s.scroll_lines.clamp(1, 100)
        };
        if SystemParametersInfoW(SPI_SETWHEELSCROLLLINES, lines, std::ptr::null_mut(), flags) == 0 {
            return Err("Failed to update scroll wheel lines".into());
        }

        SetDoubleClickTime(s.double_click_ms.clamp(200, 900));
        SwapMouseButton(if s.swap_buttons { 1 } else { 0 });
    }
    Ok(())
}
