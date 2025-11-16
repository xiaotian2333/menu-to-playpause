use windows::{
    core::*,
    Win32::Foundation::*,
    Win32::System::LibraryLoader::GetModuleHandleW,
    Win32::UI::Input::KeyboardAndMouse::*,
    Win32::UI::WindowsAndMessaging::*,
};

static mut KEYBOARD_HOOK: HHOOK = HHOOK(std::ptr::null_mut());

unsafe extern "system" fn keyboard_hook(
    n_code: i32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    if n_code >= 0 {
        let kv = &*(l_param.0 as *const KBDLLHOOKSTRUCT);

        // 检查是否是菜单键
        if kv.vkCode == VK_APPS.0 as u32 {
            // 处理按键按下和松开事件
            match w_param.0 as u32 {
                WM_KEYDOWN | WM_SYSKEYDOWN | WM_KEYUP | WM_SYSKEYUP => {
                    // 只在按下时模拟播放/暂停，避免重复触发
                    if w_param.0 as u32 == WM_KEYDOWN || w_param.0 as u32 == WM_SYSKEYDOWN {
                        let inputs = [
                            INPUT {
                                r#type: INPUT_KEYBOARD,
                                Anonymous: INPUT_0 {
                                    ki: KEYBDINPUT {
                                        wVk: VK_MEDIA_PLAY_PAUSE,
                                        wScan: 0,
                                        dwFlags: KEYBD_EVENT_FLAGS(0),
                                        time: 0,
                                        dwExtraInfo: 0,
                                    },
                                },
                            },
                            INPUT {
                                r#type: INPUT_KEYBOARD,
                                Anonymous: INPUT_0 {
                                    ki: KEYBDINPUT {
                                        wVk: VK_MEDIA_PLAY_PAUSE,
                                        wScan: 0,
                                        dwFlags: KEYBD_EVENT_FLAGS(KEYEVENTF_KEYUP.0),
                                        time: 0,
                                        dwExtraInfo: 0,
                                    },
                                },
                            },
                        ];

                        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
                    }
                    
                    // 关键修改：返回1表示已处理，不传递消息
                    return LRESULT(1);
                }
                _ => {}
            }
        }
    }

    // 对于其他按键，正常传递消息
    CallNextHookEx(Some(KEYBOARD_HOOK), n_code, w_param, l_param)
}

fn main() -> Result<()> {
    unsafe {
        let hook_proc: HOOKPROC = Some(keyboard_hook);
        let module = GetModuleHandleW(PCWSTR(std::ptr::null_mut()))?;
        let instance = HINSTANCE(module.0);
        
        KEYBOARD_HOOK = SetWindowsHookExW(WH_KEYBOARD_LL, hook_proc, Some(instance), 0)?;

        if KEYBOARD_HOOK.0.is_null() {
            panic!("键盘拦截失败 {:?}", GetLastError());
        }

        println!("✅ 菜单键已映射为音乐播放/暂停键。");

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        UnhookWindowsHookEx(KEYBOARD_HOOK)?;
    }

    Ok(())
}
    