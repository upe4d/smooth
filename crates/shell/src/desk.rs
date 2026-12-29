//! Автономное окно запускается по клику, список сайтов не зависит от избранного Пуска.
use crate::state::State;
use std::{fs,io,process::Command,path::PathBuf};
fn dir()->PathBuf {smooth_platform::util::data_dir().join("Multitool-1.4")}
pub fn sync(st:&State)->io::Result<()>{
    let dir=dir();fs::create_dir_all(&dir)?;
    let mut list=String::new();
    if st.cfg.relab.desk_enabled {
        for t in &crate::catalog::window_tools(&st.catalog) {
            if st.cfg.relab.desk_tools.contains(&t.id){list.push_str(&format!("{}\t{}\t{}\n",t.id,t.ru,t.en))}
        }
    }
    let tmp=dir.join("selected.tmp");
    fs::write(&tmp,list)?;
    fs::rename(tmp,dir.join("selected.txt"))
}
pub fn launch(st:&State)->io::Result<()>{
    if !st.cfg.relab.desk_enabled{return Ok(())}
    sync(st)?;
    let dir=dir();
    macro_rules! put {($file:literal)=>{{
        let bytes=include_bytes!(concat!(env!("OUT_DIR"),"/",$file));
        let path=dir.join($file);
        if fs::read(&path).ok().as_deref()!=Some(bytes.as_slice()){fs::write(&path,bytes)?;}
    }}}
    put!("Microsoft.Web.WebView2.Core.dll");
    put!("Microsoft.Web.WebView2.WinForms.dll");
    put!("WebView2Loader.dll");
    put!("LICENSE.txt");put!("NOTICE.txt");
    put!("CRRL-Multitool.exe");
    if smooth_core::i18n::language_code()!="ru" && !dir.join("language.txt").exists(){fs::write(dir.join("language.txt"),"en")?;}
    Command::new(dir.join("CRRL-Multitool.exe")).current_dir(dir).spawn()?;
    Ok(())
}
