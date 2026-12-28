using System;
using System.Collections.Generic;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.RegularExpressions;

// Локальные словари проверки орфографии Windows, только проверка целого слова.
[ComImport, Guid("8e018a9d-2415-4677-bf08-794ea61f94bb"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface Factory {
    void Languages(out IntPtr list);
    void Supports([MarshalAs(UnmanagedType.LPWStr)] string lang,out int supported);
    void Create([MarshalAs(UnmanagedType.LPWStr)] string lang,out Checker checker);
}
[ComImport, Guid("b6fd0b71-e2bc-4653-8d05-f197e412770b"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface Checker {
    void Lang(out IntPtr name);
    void Check([MarshalAs(UnmanagedType.LPWStr)] string text,out Errors errors);
}
[ComImport, Guid("803e3bd4-2828-4410-8290-418d1d73c762"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
interface Errors { [PreserveSig] int Next(out IntPtr error); }

static class Words {
    static readonly HashSet<string> common=new HashSet<string>();
    static readonly Checker en,ru;
    static readonly string latin="\u0060qwertyuiop[]asdfghjkl;',.zxcvbnm~QWERTYUIOP{}ASDFGHJKL:\"<>ZXCVBNM";
    static readonly string russian="ёйцукенгшщзхъфывапролджэбюячсмитьЁЙЦУКЕНГШЩЗХЪФЫВАПРОЛДЖЭБЮЯЧСМИТЬ";
    static readonly string abc="абвгдеёжзийклмнопрстуфхцчшщъыьэюя";
    static readonly string[] table="a b v g d e yo zh z i y k l m n o p r s t u f kh ts ch sh shch '' y ' eh yu ya".Split(' ');
    static readonly Dictionary<string,string> replacements=new Dictionary<string,string>();
    static readonly HashSet<string> skip=new HashSet<string>();
    static readonly HashSet<string> apps=new HashSet<string>();
    static DateTime modified;
    static Words(){
        using(var reader=new StreamReader(Assembly.GetExecutingAssembly().GetManifestResourceStream("words")))
            foreach(var s in Regex.Split(reader.ReadToEnd(),@"\s+"))common.Add(s);
        try{
            var factory=(Factory)Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("7ab36653-1796-484b-bdfa-e74f1dB7c1dc")));
            try{factory.Create("en-US",out en);}catch(COMException){}
            try{factory.Create("ru-RU",out ru);}catch(COMException){}
        }catch(COMException){}
    }
    public static void Load(string file){
        var time=File.GetLastWriteTimeUtc(file);
        if(modified==time)return;
        var lines=File.Exists(file)?File.ReadAllLines(file):new string[0];
        skip.Clear();apps.Clear();replacements.Clear();
        foreach(var line in lines){
            if(line.TrimStart().StartsWith("#"))continue;
            var pair=line.Split('=');
            if(pair.Length!=2)continue;
            string k=pair[0].Trim().ToLowerInvariant(),v=pair[1].Trim();
            if(k=="app")apps.Add(Path.GetFileNameWithoutExtension(v.ToLowerInvariant()));
            else if(k=="skip")skip.Add(v.ToLowerInvariant());
            else if(Regex.IsMatch(v,@"^[a-zA-Zа-яА-ЯёЁ-]{1,48}$"))replacements[k]=v;
        }
        modified=time;
    }
    public static bool Blocked(string app,bool custom,bool code){
        return Regex.IsMatch(app,@"^(keepass.*|1password|bitwarden|dashlane|lastpass|credentialuibroker|logonui|consent|smooth(-relab|-input)?)$") ||
          (custom && apps.Contains(app)) || (code && Regex.IsMatch(app,@"^(code(-insiders)?|cursor|devenv|idea64|phpstorm64|webstorm64|pycharm64|rider64|powershell(_ise)?|pwsh|cmd|windowsterminal|conhost|mintty|wezterm-gui|putty|notepad\+\+|sublime_text|codex)$"));
    }
    static bool Valid(string s){
        if(common.Contains(s))return true;
        if(!Regex.IsMatch(s,@"^([a-z]+|[а-яё]+)$"))return false;
        var check=s[0]<'а'?en:ru;
        if(check==null)return false;
        Errors errors=null;
        try{
            check.Check(s,out errors);
            IntPtr err;
            int hr=errors.Next(out err);
            if(err!=IntPtr.Zero)Marshal.Release(err);
            return hr==1;
        }catch(COMException){return false;}
        finally{if(errors!=null)Marshal.ReleaseComObject(errors);}
    }
    public static string Flip(string text){
        return Regex.Replace(text,@"\S+",m=>{
            bool fromRu=Regex.IsMatch(m.Value,@"[а-яё]",RegexOptions.IgnoreCase);
            var src=fromRu?russian:latin;
            var dst=fromRu?latin:russian;
            var b=new StringBuilder();
            foreach(char ch in m.Value){
                int pos=src.IndexOf(ch);
                b.Append(pos<0?ch:dst[pos]);
            }
            return b.ToString();
        });
    }
    public static string Auto(string word,bool custom){
        if(!Regex.IsMatch(word,@"^(?:[a-zA-Z\[\];',\x60]+|[а-яА-ЯёЁ]+)$") || word.Length>40)return null;
        var lower=word.ToLowerInvariant();
        string value;
        if(custom && skip.Contains(lower))return null;
        if(custom && replacements.TryGetValue(lower,out value))return value;
        if(word.Length<3 || Valid(lower))return null;
        var other=Flip(word);
        var target=other.ToLowerInvariant();
        if(custom && skip.Contains(target))return null;
        return Valid(target)?other:null;
    }
    public static string Translit(string text){
        return Regex.Replace(text,@"[а-яё]+|[a-z]+",m=>{
            var s=m.Value.ToLowerInvariant();
            bool caps=m.Value.Length>1 && m.Value==m.Value.ToUpperInvariant();
            var b=new StringBuilder();
            for(int i=0;i<s.Length;i++){
                string add=s[i].ToString();
                int j=abc.IndexOf(s[i]),size=1;
                if(j>=0)add=table[j];
                else{
                    for(int k=0;k<table.Length;k++)
                        if(table[k].Length>=size && s.IndexOf(table[k],i,StringComparison.Ordinal)==i){add=abc[k].ToString();size=table[k].Length;}
                    if(s[i]=='h')add="х";
                    if(s[i]=='y' && size==1)add="й";
                }
                if(caps)add=add.ToUpperInvariant();
                else if(char.IsUpper(m.Value[i]))add=char.ToUpperInvariant(add[0])+add.Substring(1);
                b.Append(add);i+=size-1;
            }
            return b.ToString();
        },RegexOptions.IgnoreCase);
    }
}
