using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows.Forms;

// Обычные горячие клавиши и уведомление о времени последнего действия.
// Символы клавиатуры не перехватываются.
static class Program{

    public static volatile string flags="0000000000";
    static volatile bool done;
    [DllImport("user32.dll")] static extern bool RegisterHotKey(IntPtr h,int id,uint mods,int key);
    [DllImport("user32.dll")] static extern bool UnregisterHotKey(IntPtr h,int id);
    [DllImport("user32.dll")] static extern short GetAsyncKeyState(int key);
    [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref Last info);
    [StructLayout(LayoutKind.Sequential)]struct Last{public int size,stamp;}
    public static int Input(){var last=new Last{size=8};return GetLastInputInfo(ref last)?last.stamp:0;}
    sealed class Hotkeys:NativeWindow{
        public int pending;
        public IntPtr target;
        public Hotkeys(){CreateHandle(new CreateParams());}
        protected override void WndProc(ref Message msg){
            if(msg.Msg==0x312){pending=msg.WParam.ToInt32();target=Field.GetForegroundWindow();}
            base.WndProc(ref msg);
        }
        public void Update(string f){
            for(int i=1;i<=5;i++){
                UnregisterHotKey(Handle,i);
                if(f[i+1]=='1')RegisterHotKey(Handle,i,0x4003," JKUTL"[i]);
            }
        }
    }
    static bool Held(){
        foreach(int k in new[]{1,2,16,17,18,91,92})if(GetAsyncKeyState(k)<0)return true;
        return false;
    }
    [MTAThread]static int Main(string[] args){
        if(args.Length==1 && args[0]=="--test"){
            string converted;
            return Field.QtLine("test\u2029ghbdtn")=="ghbdtn" &&
            Words.Suffix(Field.QtLine("test\nруддщ цщкдв\u00a0"),false,out converted)!=null && converted=="hello world\u00a0" &&
            Words.Suffix("rcnfnb rfr gkfuby gjlrk.xty? ctqxfc ",false,out converted)!=null && converted=="кстати как плагин подключен? сейчас " &&
            Words.Flip(".kz")=="юля" && Words.Auto(".kz",false)==null &&
            Words.Suffix("домен .KZ ",false,out converted)==null && Words.Suffix("ghbdtn test.kz",false,out converted)==null &&
            Words.Suffix("файл .php",false,out converted)==null && Words.Suffix("index.html",false,out converted)==null &&
            Words.Suffix(".kz ghbdtn",false,out converted)=="ghbdtn" && converted=="привет" &&
            Words.Suffix("example.com",false,out converted)==null && Words.Suffix("gjlrk.xty",false,out converted)==null &&
            Words.Suffix("hello world",false,out converted)==null && Words.Suffix("ссылка https://example.com",false,out converted)==null &&
            Words.Suffix("c.lf yjde. ghjuhfvve?",false,out converted)!=null && converted=="сюда новую программу?" &&
            Words.Suffix("руддщ цщкдв",false,out converted)!=null && converted=="hello world" &&
            Words.Suffix("ghbdtn vbh",false,out converted)=="ghbdtn vbh" && converted=="привет мир" && Words.Flip("руддщ")=="hello" && Words.Auto("ghbdtn",false)=="привет" && Words.Auto("руддщ",false)=="hello"
            && Words.Auto("hello",false)==null && Words.Translit("Привет")=="Privet" && Words.Translit("privet")=="привет"
            && Words.Blocked("code",false,true) && Words.Auto("a@b",false)==null ?0:1;
        }
        if(args.Length==0)return 2;
        if(args.Length>1){Field.scope=args[1];Field.test=true;}
        Words.Auto("ghbdtn",false);
        var hot=new Hotkeys();
        var reader=new Thread(delegate(){
            try{
                string line;
                while((line=Console.ReadLine())!=null)if(line.Length==10)flags=line;
            }finally{done=true;}
        });
        reader.IsBackground=true;reader.Start();
        int last=Input(),after=Environment.TickCount;
        string config="";
        IntPtr front=Field.GetForegroundWindow();
        while(!done){
            Application.DoEvents();
            Thread.Sleep(35);
            try{
                if(config!=flags){config=flags;hot.Update(config);Field.Forget();}
                Field.Expire();
                int action=hot.pending;
                int stamp=Input();
                var current=Field.GetForegroundWindow();
                if(action!=0 && hot.target!=current){hot.pending=0;continue;}
                if(current!=front){front=current;Field.Forget();if(action==0){last=stamp;continue;}}
                if(Held()){if(GetAsyncKeyState(1)<0 || GetAsyncKeyState(2)<0)last=stamp;continue;}
                if(action==0 && (config[0]!='1'||stamp==last || unchecked(Environment.TickCount-stamp)<230 || unchecked(Environment.TickCount-after)<0))continue;
                hot.pending=0;last=stamp;
                if(action>0 && config[action+1]!='1')continue;
                if(config[7]=='1'||config[8]=='1')Words.Load(args[0]);
                var field=Field.Read(action,config);
                if(field!=null && field.Apply(action,config,stamp)){
                    Thread.Sleep(55);
                    last=Input();after=unchecked(Environment.TickCount+160);
                }
            }catch(Exception){ /* Поле закрыто или не поддерживает замену. */ }
        }
        hot.Update("0000000000");hot.DestroyHandle();return 0;
    }
}
