//! 启动锁：用系统 LocalAuthentication 要一次「设备所有者认证」。
//!
//! 为什么不是自己存密码：macOS 的 `LAContext` 会弹系统原生面板（Touch ID），
//! 指纹不过时面板上自带「输入密码」，回退到的是**你的登录密码**。于是这个功能
//! 不需要我们保存任何密钥、也不需要「修改密码」界面——改密码是系统设置里的事。
//!
//! 策略用 `deviceOwnerAuthentication` 而不是 `WithBiometrics`：后者在「没录指纹 /
//! 外接键盘没有 Touch ID / 指纹被锁」时会直接失败，把人关在门外；前者这几种情况
//! 都能退回密码，最坏结果是「要输一次开机密码」。
//!
//! 这层只挡「别人在已解锁的 Mac 上双击 App」：Finder 打开 iCloud 里的 `.md`、
//! 终端 `cat`、备份工具都照样能读。日记本体是纯文件，这是那条取舍的必然代价。

use crate::error::{AppError, Result};
use block2::RcBlock;
use objc2::rc::autoreleasepool;
use objc2::runtime::Bool;
use objc2_foundation::{NSError, NSString};
use objc2_local_authentication::{LAContext, LAPolicy};
use std::sync::mpsc;

/// 这台机器能不能做设备所有者认证（有 Touch ID 或设了登录密码即可）。
///
/// 只在启动时问一次：不支持就干脆不锁，否则会把「没有指纹也没有密码」的机器
/// 锁死在自己家里。
pub fn is_supported() -> bool {
    autoreleasepool(|_| unsafe {
        let ctx = LAContext::new();
        ctx.canEvaluatePolicy_error(LAPolicy::DeviceOwnerAuthentication)
            .is_ok()
    })
}

/// 弹一次系统解锁面板，阻塞到用户完成或取消。
///
/// 必须在阻塞线程里调用（要等用户操作），所以由命令层用 `spawn_blocking` 包起来。
pub fn authenticate() -> Result<()> {
    let (tx, rx) = mpsc::channel::<std::result::Result<(), String>>();

    // 上下文必须活到回调回来为止：Apple 明写「评估期间上下文被释放，评估会被取消」。
    // 所以它在 autoreleasepool 外面创建、在 recv 之后才析构。
    let ctx = autoreleasepool(|_| unsafe { LAContext::new() });

    autoreleasepool(|_| unsafe {
        let reason = NSString::from_str("解锁 viviDiary，查看你的日记");

        // 回调可能落在系统自己的队列上，所以只把结果塞进 channel，不碰别的状态
        let reply = RcBlock::new(move |success: Bool, error: *mut NSError| {
            let out = if success.as_bool() {
                Ok(())
            } else if error.is_null() {
                Err("解锁未通过".to_string())
            } else {
                Err(describe(&*error))
            };
            let _ = tx.send(out);
        });

        ctx.evaluatePolicy_localizedReason_reply(LAPolicy::DeviceOwnerAuthentication, &reason, &reply);
    });

    // 系统可能永远不回调（极端情况下上下文被销毁），不能无限等
    let out = match rx.recv_timeout(std::time::Duration::from_secs(120)) {
        Ok(Ok(())) => Ok(()),
        Ok(Err(msg)) => Err(AppError::Locked(msg)),
        Err(_) => Err(AppError::Locked("解锁超时，再点一次".into())),
    };
    drop(ctx);
    out
}

/// 把 `LAError` 翻成人话。认不出来的就交回系统给的描述，别自己编。
fn describe(err: &NSError) -> String {
    match err.code() {
        -1 => "指纹不匹配".into(),
        -2 => "已取消".into(),
        -3 => "已改用密码".into(),
        -4 => "系统打断了这次解锁".into(),
        -5 => "这台 Mac 没有设置登录密码".into(),
        -6 => "这台 Mac 不支持 Touch ID".into(),
        -7 => "还没有录入指纹（去「系统设置 → 触控 ID」）".into(),
        -8 => "指纹暂时被锁定，请用密码解锁".into(),
        -9 => "解锁被应用取消".into(),
        -10 => "解锁会话已失效，再点一次".into(),
        _ => err.localizedDescription().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 问一次策略能不能评估：不弹面板、不要求按手指，只是证明
    /// `LAContext` 在这台机器上真的能建起来（链接、autoreleasepool、消息发送都对）。
    /// 不断言返回值——CI 的 runner 没有登录界面，那里本来就是 false。
    #[test]
    fn can_query_the_policy_without_prompting() {
        let _ = is_supported();
    }

    /// 只测「错误码 → 人话」这一段：真正弹面板得有人按手指，进不了单测。
    #[test]
    fn maps_known_la_error_codes() {
        let mk = |code: isize| unsafe {
            NSError::errorWithDomain_code_userInfo(
                &NSString::from_str("com.apple.LocalAuthentication"),
                code,
                None,
            )
        };
        assert_eq!(describe(&mk(-2)), "已取消");
        assert_eq!(describe(&mk(-7)), "还没有录入指纹（去「系统设置 → 触控 ID」）");
        assert_eq!(describe(&mk(-8)), "指纹暂时被锁定，请用密码解锁");
    }
}
