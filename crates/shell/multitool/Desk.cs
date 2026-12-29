using System;
using System.IO;
using System.Drawing;
using System.Windows.Forms;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.WinForms;

partial class Desk:Form {
    [DllImport("user32.dll")] static extern bool SetProcessDpiAwarenessContext(IntPtr context);
    [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr h,int cmd);
    [DllImport("user32.dll")] static extern bool IsIconic(IntPtr h);
    [DllImport("user32.dll")] static extern IntPtr FindWindow(string cls,string title);
    const string Title="CRRL Multitool · Creative Relab";
    static string root=AppDomain.CurrentDomain.BaseDirectory;
    static string state=Path.Combine(root,"window.txt");
    static bool ru=!File.Exists(Path.Combine(root,"language.txt"))||File.ReadAllText(Path.Combine(root,"language.txt"))!="en";
    static string L(string a,string b){return ru?a:b;}
    Panel rail=new Panel(),part=new Panel(),head=new Panel();
    Label name=new Label(),status=new Label();
    List<Button> choices=new List<Button>();
    Dictionary<string,WebView2> tabs=new Dictionary<string,WebView2>();
    Color bg=Color.FromArgb(24,23,20),accent=Color.FromArgb(255,208,48);
    Button pin,menu,lang;
    bool collapsed;
    string list="",current="";
    [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr hwnd);
    [DllImport("dwmapi.dll")] static extern int DwmSetWindowAttribute(IntPtr h,int id,ref int value,int size);
    int S(int n){return (int)Math.Round(n*GetDpiForWindow(Handle)/96.0);}
    Button Make(string text,Control parent){
        var b=new Button{UseVisualStyleBackColor=false,Text=text,FlatStyle=FlatStyle.Flat,ForeColor=Color.WhiteSmoke,BackColor=bg,Cursor=Cursors.Hand,TextAlign=ContentAlignment.MiddleLeft,AutoEllipsis=true,Padding=new Padding(S(6),0,0,0)};
        b.FlatAppearance.BorderSize=0;b.UseVisualStyleBackColor=false;b.FlatAppearance.MouseOverBackColor=Color.FromArgb(48,47,41);
        parent.Controls.Add(b);return b;
    }
    // Запоминаем только обычные границы. Не растягиваем на весь экран при запуске.
    public Desk(){
        AutoScaleMode=AutoScaleMode.None;Text=Title;Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);Font=new Font("Segoe UI",9.5f);BackColor=bg;ForeColor=Color.WhiteSmoke;
        StartPosition=FormStartPosition.Manual;int dark=1;DwmSetWindowAttribute(Handle,20,ref dark,4);MinimumSize=new Size(S(320),S(260));
        var a=Screen.FromPoint(Cursor.Position).WorkingArea;
        int w=Math.Min(S(1170),a.Width*78/100),h=Math.Min(S(750),a.Height*76/100);
        Bounds=new Rectangle(a.X+(a.Width-w)/2,a.Y+(a.Height-h)/2,w,h);
        try{
            var b=Array.ConvertAll(File.ReadAllLines(state),int.Parse);
            var r=new Rectangle(b[0],b[1],b[2],b[3]);
            foreach(var screen in Screen.AllScreens) if(screen.WorkingArea.Contains(r) && r.Width<screen.WorkingArea.Width && r.Height<screen.WorkingArea.Height){Bounds=r;break;}
        }catch{}
        Controls.Add(part);Controls.Add(rail);Controls.Add(head);rail.Controls.Add(strip);
        strip.Paint+=(s,e)=>{
            if(MaxOffset()==0)return;
            int width=S(5),height=ThumbHeight();
            using(var brush=new SolidBrush(strip.Capture?accent:strip.ClientRectangle.Contains(strip.PointToClient(Cursor.Position))?Color.FromArgb(179,164,108):Color.FromArgb(89,86,75))){
                int x=(strip.Width-width)/2,y=ThumbY();
                e.Graphics.SmoothingMode=System.Drawing.Drawing2D.SmoothingMode.AntiAlias;
                e.Graphics.FillRectangle(brush,x,y+width/2,width,height-width);
                e.Graphics.FillEllipse(brush,x,y,width,width);
                e.Graphics.FillEllipse(brush,x,y+height-width,width,width);
            }
        };
        strip.MouseDown+=(s,e)=>{if(e.Button!=MouseButtons.Left||MaxOffset()==0)return;
            grip=e.Y-ThumbY();if(grip<0||grip>=ThumbHeight())grip=ThumbHeight()/2;
            strip.Capture=true;Drag(e.Y);};
        strip.MouseMove+=(s,e)=>{if(strip.Capture)Drag(e.Y);};
        strip.MouseUp+=(s,e)=>{strip.Capture=false;strip.Invalidate();};
        strip.MouseEnter+=(s,e)=>strip.Invalidate();strip.MouseLeave+=(s,e)=>strip.Invalidate();
        rail.MouseWheel+=(s,e)=>Shift(offset-e.Delta*S(76)/120);
        head.BackColor=bg;
        menu=Make("☰  "+L("Инструменты","Tools"),head);menu.Click+=(s,e)=>{collapsed=!collapsed;Fit();};
        lang=Make(ru?"EN":"RU",head);
        lang.Click+=(s,e)=>{

            ru=!ru;
            try{File.WriteAllText(Path.Combine(root,"language.txt"),ru?"ru":"en");}catch{}
            lang.Text=ru?"EN":"RU";pin.Text=L("Поверх окон","Keep on top");menu.Text="☰  "+L("Инструменты","Tools");
            list="";ReadList();
        };
        pin=Make(L("Поверх окон","Keep on top"),head);pin.Click+=(s,e)=>{TopMost=!TopMost;pin.ForeColor=TopMost?accent:Color.White;};
        name.TextAlign=ContentAlignment.MiddleLeft;name.AutoEllipsis=true;name.Font=new Font(Font,FontStyle.Bold);head.Controls.Add(name);
        status.TextAlign=ContentAlignment.MiddleCenter;status.Dock=DockStyle.Fill;part.Controls.Add(status);
        Resize+=(s,e)=>Fit(); Shown+=(s,e)=>{Fit();ReadList();};
        FormClosing+=(s,e)=>{try{var r=WindowState==FormWindowState.Normal?Bounds:RestoreBounds;File.WriteAllLines(state,Array.ConvertAll(new[]{r.X,r.Y,r.Width,r.Height},x=>x.ToString()));}catch{}};
        var timer=new Timer{Interval=900};timer.Tick+=(s,e)=>ReadList();timer.Start();
    }
    // Полоса меню имеет широкую область захвата и тонкий видимый бегунок.
    Panel strip=new Panel{Cursor=Cursors.Hand};
    int offset,grip;
    int MaxOffset(){return Math.Max(0,S(16+choices.Count*38)-rail.Height);}
    int ThumbHeight(){int h=strip.Height;return Math.Min(h,Math.Max(S(28),h*h/Math.Max(1,h+MaxOffset())));}
    int ThumbY(){return offset*(strip.Height-ThumbHeight())/Math.Max(1,MaxOffset());}
    void Drag(int y){Shift((y-grip)*MaxOffset()/Math.Max(1,strip.Height-ThumbHeight()));}
    void Shift(int value){
        offset=Math.Max(0,Math.Min(MaxOffset(),value));rail.SuspendLayout();
        for(int i=0;i<choices.Count;i++)choices[i].Top=S(10+i*38)-offset;
        rail.ResumeLayout();strip.Invalidate();
    }
    void Fit(){
        if(WindowState==FormWindowState.Minimized)return;
        int w=ClientSize.Width,h=ClientSize.Height,t=S(48),side=S(229);
        bool narrow=w<S(800);
        head.SetBounds(0,0,w,t);menu.SetBounds(0,0,S(158),t);pin.SetBounds(w-S(145),0,S(145),t);
        lang.SetBounds(w-S(196),0,S(50),t);
        name.SetBounds(S(248),0,Math.Max(0,w-S(455)),t);
        menu.Width=Math.Min(S(158),Math.Max(S(40),w-S(200)));menu.Text=w<S(375)?"☰":"☰  "+L("Инструменты","Tools");
        rail.Visible=narrow?collapsed:!collapsed;
        rail.SetBounds(0,t,Math.Min(side,w),Math.Max(0,h-t));rail.BringToFront();strip.SetBounds(rail.Width-S(17),S(8),S(15),Math.Max(0,rail.Height-S(16)));Shift(offset);
        int left=rail.Visible&&!narrow?side:0;
        part.SetBounds(left,t,Math.Max(0,w-left),Math.Max(0,h-t));
    }
    void ReadList(){
        string data;try{data=File.ReadAllText(Path.Combine(root,"selected.txt"));}catch{return;}
        if(data==list && choices.Count>0)return;
        list=data;foreach(var b in choices)b.Dispose();choices.Clear();
        var ids=new HashSet<string>();
        offset=0;
        foreach(var line in data.Split('\n')){
            var fields=line.Trim().Split('\t');
            if(fields.Length!=3||!System.Text.RegularExpressions.Regex.IsMatch(fields[0],"^[a-z0-9-]{1,56}$"))continue;
            string id=fields[0];ids.Add(id);
            var b=Make(!ru?fields[2]:id=="reclip"?"Скачать видео":id=="number-base-converter"?"Системы счисления":id=="image-converter"?"Формат картинки":fields[1],rail);b.Tag=id;b.SetBounds(S(8),S(10+choices.Count*38),S(201),S(34));
            b.Font=new Font("Segoe UI",9f);
            var shape=new System.Drawing.Drawing2D.GraphicsPath();
            int d=S(18);foreach(int j in new[]{0,1,2,3})shape.AddArc(j==1||j==2?b.Width-d:0,j>=2?b.Height-d:0,d,d,180+j*90,90);
            shape.CloseFigure();b.Region=new Region(shape);shape.Dispose();
            b.Text="   "+b.Text;b.Paint+=(sender,args)=>{if(current==id)args.Graphics.FillRectangle(Brushes.Gold,S(7),S(9),S(3),S(16));};
            b.Click+=(s,e)=>{if(ClientSize.Width<S(800)){collapsed=false;Fit();}SelectPage(b);};choices.Add(b);
            b.Enter+=(s,e)=>{if(b.Top<0)Shift(offset+b.Top-S(6));else if(b.Bottom>rail.Height)Shift(offset+b.Bottom-rail.Height+S(6));};
        }
        foreach(var key in new List<string>(tabs.Keys))if(!ids.Contains(key.Substring(3))){tabs[key].Dispose();tabs.Remove(key);}
        var chosen=choices.Find(b=>(string)b.Tag==current)??choices.Find(b=>(string)b.Tag=="unit-converter")??choices.Find(b=>(string)b.Tag=="percentage-calculator");
        if(choices.Count==0){status.Text=L("Выберите инструменты в Модах Smooth","Choose tools in Smooth Mods");status.BringToFront();return;}
        Shift(chosen==null?0:Math.Max(0,chosen.Bottom-rail.Height+S(6)));SelectPage(chosen??choices[0]);
    }
    // Каждую страницу открываем только по запросу. Сохраняем ввод при переключении.
    async void SelectPage(Button button){
        string id=(string)button.Tag;string key=(ru?"ru:":"en:")+id;current=id;name.Text=L("Мультитул","Multitool");
        foreach(var b in choices){b.BackColor=b==button?Color.FromArgb(56,50,31):bg;b.ForeColor=b==button?accent:Color.WhiteSmoke;}
        foreach(var item in tabs)item.Value.Visible=item.Key==key;
        if(tabs.ContainsKey(key)){tabs[key].BringToFront();return;}
        status.Text=L("Загрузка…","Loading…");status.BringToFront();
        var view=new WebView2{Dock=DockStyle.Fill,DefaultBackgroundColor=bg,CreationProperties=new CoreWebView2CreationProperties{UserDataFolder=Path.Combine(root,"Profile")}};
        tabs[key]=view;part.Controls.Add(view);
        try{
            await view.EnsureCoreWebView2Async(null);if(view.IsDisposed)return;
            var web=view.CoreWebView2;
            web.Settings.AreHostObjectsAllowed=false;
            web.Settings.AreDevToolsEnabled=false;
            web.NewWindowRequested+=(s,e)=>{e.Handled=true;};
            bool notes=id=="privatebin", imagePage=id=="share-image";
            string source=imagePage?"https://tools.crrl.ru/i/":notes?"https://tools.crrl.ru/n/":"https://tools.crrl.ru/api/v1/short.html"+(ru?"":"?en");
            web.NavigationStarting+=(s,e)=>{if(imagePage?e.Uri!=source:notes?!e.Uri.StartsWith(source,StringComparison.Ordinal):id=="shortener"?e.Uri!=source:e.Uri!="about:blank"&&!e.Uri.StartsWith("data:"))e.Cancel=true;};
            web.WebMessageReceived+=(s,e)=>{
                if(id=="shortener"||notes||imagePage)return;
                string msg=e.TryGetWebMessageAsString();
                if(id=="reference"&&msg=="popup"){Popup(id,key.StartsWith("ru:"));return;}
                if(id=="currency-converter" && msg=="rates"){Rates(view);return;}
                if(id=="reclip" && msg!="details"){Download(view,msg,key.StartsWith("ru:"));return;}
                if(msg!="details")return;
                string path=id=="reclip"?id:"browsery/tools/"+id;
                System.Diagnostics.Process.Start("https://tools.crrl.ru/"+path+"/");
            };
            web.NavigationCompleted+=(s,e)=>{if(id==current && key.StartsWith(ru?"ru:":"en:") && !view.IsDisposed){
                if(!e.IsSuccess){status.Text=L("Нет связи. Выберите ещё раз.","No connection. Select again.");status.BringToFront();tabs.Remove(key);view.Dispose();return;}
                view.Visible=true;view.BringToFront();
            }};
            // Только локальная разметка, без навигации и всплывающих окон сайта.
            if(notes||imagePage){
                web.NavigationCompleted+=async(sender,args)=>{
                    if(args.IsSuccess&&!view.IsDisposed)try{await web.ExecuteScriptAsync("(()=>{const useRussian="+(key.StartsWith("ru:")?"true":"false")+";"+Resource(imagePage?"share":"note")+"})();");}catch(InvalidOperationException){}
                };
                web.Navigate(source);
            }else if(id=="shortener"){
                web.NavigationCompleted+=async(sender,args)=>{
                    if(args.IsSuccess&&!view.IsDisposed)try{await web.ExecuteScriptAsync(Resource("compact"));}catch(InvalidOperationException){}
                };
                web.Navigate(source);
            }else web.NavigateToString(Resource("tools").Replace("__ID__",id).Replace("__RU__",ru?"true":"false").Replace("/*QR_LIB*/",id=="qr-generator"?Resource("qr"):""));
        }catch(Exception){if(!view.IsDisposed){tabs.Remove(key);view.Dispose();status.Text=L("Проверьте установку Microsoft Edge WebView2","Check Microsoft Edge WebView2");status.BringToFront();}}
    }
    // Загружаем справочник целиком. Сумма и выбранная пара остаются на компьютере.
    static readonly System.Net.Http.HttpClient ratesClient=new System.Net.Http.HttpClient{Timeout=TimeSpan.FromSeconds(15),MaxResponseContentBufferSize=1048576};
    static async void Rates(WebView2 view){
        string result="null";
        try{
            var data=await ratesClient.GetByteArrayAsync("https://www.cbr.ru/scripts/XML_daily.asp");
            var doc=new System.Xml.XmlDocument{XmlResolver=null};
            using(var reader=System.Xml.XmlReader.Create(new MemoryStream(data),new System.Xml.XmlReaderSettings{DtdProcessing=System.Xml.DtdProcessing.Prohibit,XmlResolver=null}))doc.Load(reader);
            var inv=System.Globalization.CultureInfo.InvariantCulture;
            var date=DateTime.ParseExact(doc.DocumentElement.GetAttribute("Date"),"dd.MM.yyyy",inv);
            var rates=new Dictionary<string,decimal>{{"RUB",1m}};
            foreach(System.Xml.XmlNode row in doc.SelectNodes("/ValCurs/Valute")){
                string code=row["CharCode"].InnerText;
                decimal nominal=decimal.Parse(row["Nominal"].InnerText,inv);
                decimal value=decimal.Parse(row["Value"].InnerText.Replace(',','.'),inv);
                if(nominal>0 && value>0 && System.Text.RegularExpressions.Regex.IsMatch(code,"^[A-Z]{3}$"))rates[code]=value/nominal;
            }
            if(rates.ContainsKey("USD")&&rates.ContainsKey("EUR"))
                result=new System.Web.Script.Serialization.JavaScriptSerializer().Serialize(new{date=date.ToString("yyyy-MM-dd"),rates});
        }catch(Exception){}
        if(!view.IsDisposed && view.CoreWebView2!=null)view.CoreWebView2.PostWebMessageAsJson(result);
    }
    // У каждого сервиса своё окно. Повторный клик возвращает открытое окно.
    Dictionary<string,Form> windows=new Dictionary<string,Form>();
    async void Popup(string id,bool russian){
        Form previous;
        if(windows.TryGetValue(id,out previous)&&!previous.IsDisposed){
            if(previous.WindowState==FormWindowState.Minimized)previous.WindowState=FormWindowState.Normal;
            previous.Activate();return;
        }
        string url="https://tools.crrl.ru/reference/";
        var area=Screen.FromControl(this).WorkingArea;
        var popup=new Form{Text=L("Справочник кода","Code reference")+" · Creative Relab",Icon=Icon,BackColor=bg,StartPosition=FormStartPosition.CenterParent,Size=new Size(Math.Min(S(1180),area.Width*85/100),Math.Min(S(800),area.Height*84/100))};
        windows[id]=popup;popup.FormClosed+=(s,e)=>windows.Remove(id);
        var browser=new WebView2{Dock=DockStyle.Fill,DefaultBackgroundColor=bg,CreationProperties=new CoreWebView2CreationProperties{UserDataFolder=Path.Combine(root,"Profile")}};
        popup.Controls.Add(browser);popup.Show(this);
        int dark=1;DwmSetWindowAttribute(popup.Handle,20,ref dark,4);
        try{
            await browser.EnsureCoreWebView2Async(null);if(browser.IsDisposed)return;
            var web=browser.CoreWebView2;
            web.Settings.AreHostObjectsAllowed=false;web.Settings.IsWebMessageEnabled=false;
            web.NavigationStarting+=(s,e)=>{if(!e.Uri.StartsWith(url,StringComparison.Ordinal))e.Cancel=true;};
            web.NewWindowRequested+=(s,e)=>{e.Handled=true;if(e.Uri.StartsWith(url,StringComparison.Ordinal))web.Navigate(e.Uri);};
            web.Navigate(url);
        }catch(Exception){if(!popup.IsDisposed){popup.Close();MessageBox.Show(this,russian?"Не удалось открыть окно":"Could not open window");}}
    }
    static string Resource(string name){
        using(var reader=new StreamReader(typeof(Desk).Assembly.GetManifestResourceStream(name)))return reader.ReadToEnd();
    }
    [STAThread] static void Main(){
        System.Net.ServicePointManager.SecurityProtocol=System.Net.SecurityProtocolType.Tls12;try{SetProcessDpiAwarenessContext(new IntPtr(-4));}catch{}
        bool first;using(var mutex=new System.Threading.Mutex(true,"Local\\SmoothRelabMultitool",out first)){
            if(!first){var h=FindWindow(null,Title);if(IsIconic(h))ShowWindow(h,9);SetForegroundWindow(h);return;}
            Application.EnableVisualStyles();Application.Run(new Desk());
        }
    }
}
