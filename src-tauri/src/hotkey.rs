//! Global F13 hotkey listener. Emits "hotkey-pressed" event to the front-end.
use anyhow::Result;
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
};
use tauri::{AppHandle, Emitter};

pub fn install(app: AppHandle) -> Result<GlobalHotKeyManager> {
    let manager = GlobalHotKeyManager::new()?;
    let f13 = HotKey::new(Some(Modifiers::empty()), Code::F13);
    manager.register(f13)?;

    std::thread::spawn(move || {
        let receiver = GlobalHotKeyEvent::receiver();
        loop {
            match receiver.recv() {
                Ok(event) => {
                    if event.state == HotKeyState::Pressed {
                        let _ = app.emit("hotkey-pressed", ());
                    }
                }
                Err(e) => {
                    eprintln!("hotkey channel err: {}", e);
                    break;
                }
            }
        }
    });
    Ok(manager)
}
