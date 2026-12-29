//! Значки Lobe Icons. Выбор поставщика адаптирован из AlexeyHRDesign/smooth, 73ae2e1.
//! Сохраняем декодированные значки в потоке отрисовки.
use smooth_compose::Bitmap;
use std::{cell::RefCell,collections::HashMap,rc::Rc};
thread_local! { static ICONS:RefCell<HashMap<String,Rc<Bitmap>>>=RefCell::new(HashMap::new()); }
pub fn icon(name:&str,dark:bool)->Option<Rc<Bitmap>>{
    let key=logo_key(name,dark)?;
    ICONS.with(|cache|{
        let mut map=cache.borrow_mut();
        if let Some(b)=map.get(&key){return Some(b.clone())}
        let data:&[u8]=match key.as_str(){
        "agent:dark/antigravity" => include_bytes!("../../res/agents/dark/antigravity-color.png"),
        "agent:dark/claude" => include_bytes!("../../res/agents/dark/claude-color.png"),
        "agent:dark/codex" => include_bytes!("../../res/agents/dark/codex.png"),
        "agent:dark/cursor" => include_bytes!("../../res/agents/dark/cursor.png"),
        "agent:dark/deepseek" => include_bytes!("../../res/agents/dark/deepseek-color.png"),
        "agent:dark/gemini" => include_bytes!("../../res/agents/dark/gemini-color.png"),
        "agent:dark/githubcopilot" => include_bytes!("../../res/agents/dark/githubcopilot.png"),
        "agent:dark/grok" => include_bytes!("../../res/agents/dark/grok.png"),
        "agent:dark/kimi" => include_bytes!("../../res/agents/dark/kimi-color.png"),
        "agent:dark/openai" => include_bytes!("../../res/agents/dark/openai.png"),
        "agent:dark/opencode" => include_bytes!("../../res/agents/dark/opencode.png"),
        "agent:dark/qwen" => include_bytes!("../../res/agents/dark/qwen-color.png"),
        "agent:dark/windsurf" => include_bytes!("../../res/agents/dark/windsurf.png"),
        "agent:light/cursor" => include_bytes!("../../res/agents/light/cursor.png"),
        "agent:light/githubcopilot" => include_bytes!("../../res/agents/light/githubcopilot.png"),
        "agent:light/grok" => include_bytes!("../../res/agents/light/grok.png"),
        "agent:light/openai" => include_bytes!("../../res/agents/light/openai.png"),
        "agent:light/opencode" => include_bytes!("../../res/agents/light/opencode.png"),
        "agent:light/windsurf" => include_bytes!("../../res/agents/light/windsurf.png"),
        _=>return None,
        };
        let p=smooth_platform::image::decode(data,48).ok()?;
        let icon=Bitmap::new(p.w,p.h,p.bgra);
        map.insert(key,icon.clone());
        Some(icon)
    })
}
#[cfg(test)]
#[test]
fn provider_assets(){
    use windows::Win32::System::Com::*;
    unsafe{CoInitializeEx(None,COINIT_APARTMENTTHREADED).ok().unwrap()};
    for name in ["claude","codex","gemini","deepseek","qwen","antigravity","kimi","cursor","githubcopilot","grok","openai","opencode","windsurf"]{
        for dark in [true,false]{assert!(icon(name,dark).is_some(),"{name}");}
    }
}
pub fn logo_key(name: &str, dark: bool) -> Option<String> {
    let normalized: String = name.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
    let name = match normalized.as_str() {
        "claudeagent" | "claudecode" | "anthropic" => "claude",
        "openaicodex" | "codexcli" => "codex",
        "geminicli" | "googlegemini" => "gemini",
        "copilot" | "githubcopilotcli" => "githubcopilot",
        "chatgpt" => "openai",
        n => n,
    };
    let theme = match name {
        "claude" | "codex" | "gemini" | "deepseek" | "qwen" | "antigravity" | "kimi" => "dark",
        "cursor" | "githubcopilot" | "grok" | "openai" | "opencode" | "windsurf" => {
            if dark {
                "dark"
            } else {
                "light"
            }
        }
        _ => return None,
    };
    Some(format!("agent:{theme}/{name}"))
}
