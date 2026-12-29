//! Gives the program its icon, its manifest and what Explorer says about it.
fn main() {
    println!("cargo:rerun-if-changed=res");
    // Проверяем помощник ввода при сборке и связываем его с конкретной версией мода.
    println!("cargo:rerun-if-changed=smart");
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let net = std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap()).join("Microsoft.NET/Framework64/v4.0.30319");
    let mut cmd = std::process::Command::new(net.join("csc.exe"));
    cmd.args(["/nologo", "/target:winexe", "/optimize+", "/codepage:65001"]);
    for dll in ["UIAutomationClient", "UIAutomationTypes", "WindowsBase"] {
        cmd.arg(format!("/r:{}", net.join(format!("WPF/{dll}.dll")).display()));
    }
    cmd.arg(format!("/out:{}", out.join("Smooth-Input.exe").display()));
    cmd.arg("/resource:smart\\words.txt,words");
    cmd.arg("smart\\Native.cs");
    cmd.args(["smart\\Program.cs", "smart\\Words.cs", "smart\\Field.cs"]);
    let result = cmd.output().unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stdout));
    println!("cargo:rerun-if-changed=multitool");
    let sdk=std::path::Path::new("../../target/webview-sdk");
    if !sdk.join("WebView2Loader.dll").exists(){
        let status=std::process::Command::new("powershell.exe").args(["-NoProfile","-File","multitool/prepare.ps1"]).status().unwrap();
        assert!(status.success(),"Run multitool/prepare.ps1");
    }
    for file in ["Microsoft.Web.WebView2.Core.dll","Microsoft.Web.WebView2.WinForms.dll","WebView2Loader.dll","LICENSE.txt","NOTICE.txt"]{
        std::fs::copy(sdk.join(file),out.join(file)).unwrap();
    }
    let output=std::process::Command::new(net.join("csc.exe"))
        .args(["/nologo","/optimize+","/codepage:65001","/platform:x64","/target:winexe",r"/win32icon:res\app.ico"])
        .arg(format!("/r:{}",out.join("Microsoft.Web.WebView2.Core.dll").display()))
        .arg(format!("/r:{}",out.join("Microsoft.Web.WebView2.WinForms.dll").display()))
        .arg(format!("/out:{}",out.join("CRRL-Multitool.exe").display()))
        .args([r"/resource:multitool\tools.html,tools",r"/resource:multitool\qrcode.js,qr","/r:System.Net.Http.dll","/r:System.Web.Extensions.dll"]).arg(r"/resource:multitool\share.js,share").arg(r"/resource:multitool\compact.js,compact").arg(r"/resource:multitool\note.js,note").arg(r"multitool\Reclip.cs").arg(r"multitool\Desk.cs").output().unwrap();
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stdout));
    let mut r = winresource::WindowsResource::new();
    r.set_icon("res/app.ico")
        .set_manifest_file("res/smooth.manifest")
        .set("ProductName", "Smooth")
        .set("FileDescription", "Smooth - Creative Relab")
        .set("CompanyName", "Smooth contributors")
        .set("OriginalFilename", "smooth.exe")
        .set("InternalName", "smooth")
        .set("LegalCopyright", "Smooth contributors, GPL-3.0");
    if let Err(e) = r.compile() {
        // The program works without it, for those who build without the resource compiler.
        println!("cargo:warning=no icon: {e}");
    }
}
