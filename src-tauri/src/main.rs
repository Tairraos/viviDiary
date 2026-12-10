// Windows 下不弹控制台窗口；macOS 无影响，保留以求跨平台一致。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    vividiary_lib::run()
}
