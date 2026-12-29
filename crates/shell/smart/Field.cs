using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.RegularExpressions;
using System.Windows.Automation;
using System.Windows.Automation.Text;

// Только активное доступное поле. Буфер обмена, перехват клавиатуры и журнал не используются.
sealed class Field {
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out int pid);
    [DllImport("user32.dll")] static extern IntPtr GetKeyboardLayout(uint thread);
    [DllImport("user32.dll")] static extern int GetKeyboardLayoutList(int count,[Out] IntPtr[] list);
    [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h,int msg,IntPtr wp,IntPtr lp);
    [DllImport("user32.dll")] static extern uint SendInput(uint count,Key[] input,int size);
    [StructLayout(LayoutKind.Explicit,Size=40)]
    struct Key{
        [FieldOffset(0)]public uint kind;
        [FieldOffset(10)]public ushort code;
        [FieldOffset(12)]public uint flags;
    }
    readonly IntPtr window;
    readonly AutomationElement element;
    readonly TextPattern pattern;
    readonly Native native;
    readonly int lang;
    TextPatternRange range;
    public string word,tail;
    string automatic;
    bool chromium;
    bool telegram;
    // У Qt оболочка поля и внутренний редактор имеют разные идентификаторы UIA.
    static bool Inner(AutomationElement e){
        return e!=null && e.Current.FrameworkId=="Qt" && e.Current.ControlType==ControlType.Edit &&
            e.Current.ClassName.EndsWith("Ui::InputField::Inner",StringComparison.Ordinal);
    }
    bool Focused(){
        var e=AutomationElement.FocusedElement;
        if(e==null || e.Current.ProcessId!=element.Current.ProcessId)return false;
        if(Automation.Compare(element,e))return true;
        if(!telegram || !Inner(element) || !e.Current.ClassName.EndsWith("Ui::InputField",StringComparison.Ordinal))return false;
        var parent=TreeWalker.RawViewWalker.GetParent(element);
        return parent!=null && Automation.Compare(parent,e);
    }
    internal static string QtLine(string left){
        // Qt может завершать строку неразрывным пробелом или разделителем абзаца.
        int line=left.LastIndexOfAny(new[]{'\n','\r','\u2029','\u2028'});
        return left.Substring(line+1);
    }
    public bool selected;
    public static bool test;
    public static string scope;
    public static Field Read(int action,string flags){
        var f=new Field();
        return f.Get(action,flags)?f:null;
    }
    Field(){
        window=GetForegroundWindow();
        int pid;
        var thread=GetWindowThreadProcessId(window,out pid);
        lang=(int)(GetKeyboardLayout(thread).ToInt64()&1023);
        if(pid<=0 || (test && pid.ToString()!=scope)){return;}
        using(var proc=Process.GetProcessById(pid)){
            telegram=proc.ProcessName.Equals("Telegram",StringComparison.OrdinalIgnoreCase);
            if(Words.Blocked(proc.ProcessName.ToLowerInvariant(),Program.flags[8]=='1',Program.flags[9]=='1')){return;}
        }
        if(Native.Standard()){
            try{native=new Native();return;}catch(NotSupportedException){}
        }
        element=AutomationElement.FocusedElement;
        if(telegram && element!=null){
            if(element.Current.ProcessId!=pid || element.Current.IsPassword)return;
            if(element.Current.ClassName.EndsWith("Ui::InputField",StringComparison.Ordinal)){
                var child=TreeWalker.RawViewWalker.GetFirstChild(element);
                while(child!=null && !Inner(child))child=TreeWalker.RawViewWalker.GetNextSibling(child);
                element=child;
            }
            if(!Inner(element))return;
        }
        if(element==null || !Safe()){return;}
        var control=element.Current.ControlType;
        chromium=element.Current.FrameworkId=="Chrome";
        if(chromium && (control!=ControlType.Edit || element.Current.ClassName=="OmniboxViewViews"))return;
        if(control!=ControlType.Edit && control!=ControlType.Document && control!=ControlType.ComboBox){return;}
        if(Regex.IsMatch(element.Current.Name??"","парол|password|passcode|secret|pin code|address and search|адресная строка|одноразов",RegexOptions.IgnoreCase)){return;}
        object raw;
        if(element.TryGetCurrentPattern(ValuePattern.Pattern,out raw) && ((ValuePattern)raw).Current.IsReadOnly){return;}
        if(element.TryGetCurrentPattern(TextPattern.Pattern,out raw))pattern=(TextPattern)raw;
    }
    bool Safe(){
        if(native!=null)return window==GetForegroundWindow() && native.Safe();
        return window==GetForegroundWindow() && (telegram?Focused():element.Current.HasKeyboardFocus) && element.Current.IsEnabled &&
            object.Equals(element.GetCurrentPropertyValue(AutomationElement.IsPasswordProperty,true),false);
    }
    bool Get(int action,string flags){
        if(action==0 && lang!=9 && lang!=25)return false;
        if(native!=null){
            selected=native.start!=native.end;
            tail="";
            if(selected){
                if(action==0 || action==1)return false;
                word=native.left.Substring(native.left.Length-(native.end-native.start));
            }else{
                if(action==2 || (action==0 && !string.IsNullOrWhiteSpace(native.right)))return false;
                if(action==0){
                    word=Words.Suffix(native.left,flags[7]=='1',out automatic);
                    return word!=null;
                }
                var m=Regex.Match(native.left,@"(?:^|\s)([^\s]{1,60}?)([.!?]?[ \u00a0]?)$");
                if(!m.Success)return false;
                word=m.Groups[1].Value;tail=m.Groups[2].Value;
            }
            return !Regex.IsMatch(word,@"[0-9@/\\:=#<>_$]|[a-zа-я]\.[a-zа-я]",RegexOptions.IgnoreCase);
        }
        if(pattern==null){return false;}
        var selection=pattern.GetSelection();
        if(selection.Length!=1){return false;}
        range=selection[0];
        if(object.Equals(range.GetAttributeValue(TextPattern.IsReadOnlyAttribute),true)){return false;}
        var text=range.GetText(513);
        selected=text.Length>0;
        tail="";
        if(selected){
            if(action==0 || action==1 || text.Length>512 || Regex.IsMatch(text,@"[\r\n\t]")){return false;}
            word=text;
        }else{
            if(action==2){return false;}
            var part=range.Clone();
            part.MoveEndpointByUnit(TextPatternRangeEndpoint.Start,TextUnit.Character,-192);
            string left=part.GetText(193);
            var right=range.Clone();
            right.MoveEndpointByUnit(TextPatternRangeEndpoint.End,TextUnit.Character,1);
            if(telegram)left=QtLine(left);
            if(action==0 && Regex.IsMatch(right.GetText(2),@"\S")){return false;}
            // Chromium может вернуть текст за пределами contenteditable. Ограничиваем поиск текущим полем.
            if(chromium){
                object val;
                if(!element.TryGetCurrentPattern(ValuePattern.Pattern,out val))return false;
                string value=((ValuePattern)val).Current.Value;
                if(string.IsNullOrEmpty(value) || value.Length>8192)return false;
                int cap=Math.Min(192,value.Length);
                var bounded=range.Clone();
                bounded.MoveEndpointByUnit(TextPatternRangeEndpoint.Start,TextUnit.Character,-cap);
                left=bounded.GetText(cap+1);
                if(!value.EndsWith(left,StringComparison.Ordinal))return false;
            }
            if(action==0){
                string source=Words.Suffix(left,flags[7]=='1',out automatic);
                if(source==null)return false;
                word=source;
                if(range.MoveEndpointByUnit(TextPatternRangeEndpoint.Start,TextUnit.Character,-source.Length)!=-source.Length)return false;
                return range.GetText(516)==source;
            }
            var match=Regex.Match(left,@"(?:^|\s)([^\s]{1,60})([.!?]?[ \u00a0]?)$");
            if(!match.Success){return false;}
            word=match.Groups[1].Value;
            tail=match.Groups[2].Value;
            if(action==0 && word.EndsWith(".") && !Regex.IsMatch(word,@"[а-яё]",RegexOptions.IgnoreCase)){
                word=word.Substring(0,word.Length-1);tail="."+tail;
            }
            if(range.MoveEndpointByUnit(TextPatternRangeEndpoint.Start,TextUnit.Character,-(word+tail).Length)!=-(word+tail).Length){return false;}
        }
        return !Regex.IsMatch(word,@"[0-9@/\\:=#<>_$]|[a-zа-я]\.[a-zа-я]",RegexOptions.IgnoreCase) &&
            !string.IsNullOrWhiteSpace(word) && range.GetText(516)==word+tail;
    }
    static Field previous;
    static int expires;
    static string corrected;
    public static void Forget(){previous=null;corrected=null;}
    public static void Expire(){if(previous!=null && (previous.window!=GetForegroundWindow() || unchecked(Environment.TickCount-expires)>=0))Forget();}
    public bool Apply(int action,string flags,int stamp){
        string updated;
        if(action==0 && previous!=null && previous.window==window && word==corrected)return false;
        if(action==3){
            Expire();
            if(previous!=null && !selected && corrected!=null && corrected.Contains(" ")){
                if(native!=null && native.left.EndsWith(corrected,StringComparison.Ordinal)){word=corrected;tail="";}
                if(native==null){
                    var last=pattern.GetSelection()[0].Clone();
                    last.MoveEndpointByUnit(TextPatternRangeEndpoint.Start,TextUnit.Character,-corrected.Length);
                    if(last.GetText(516)==corrected){word=corrected;tail="";range=last;}
                }
            }
            if(previous==null || (native!=null?previous.native==null||previous.native.h!=native.h:previous.native!=null||!Automation.Compare(previous.element,element)) || word!=corrected){return false;}
            updated=previous.word;
        }else if(action==4)updated=Words.Translit(word);
        else if(action==5)updated=word==word.ToUpperInvariant()?word.ToLowerInvariant():word.ToUpperInvariant();
        else if(action==0)updated=automatic??Words.Auto(word,flags[7]=='1');
        else updated=Words.Flip(word);
        if(string.IsNullOrEmpty(updated) || word==updated || !Safe() || native==null && range.GetText(516)!=word+tail){return false;}
        if(native!=null){
            if(!native.Replace(word+tail,updated+tail,stamp))return false;
        }else{
        var fresh=pattern.GetSelection();
        if(fresh.Length!=1 || range.CompareEndpoints(TextPatternRangeEndpoint.End,fresh[0],TextPatternRangeEndpoint.End)!=0 ||
            fresh[0].GetText(516)!=(selected?word:"") || Program.Input()!=stamp){return false;}
        string send=updated+tail;
        var input=new Key[send.Length*2];
        for(int i=0;i<send.Length;i++){
            input[i*2]=new Key{kind=1,code=send[i],flags=4};
            input[i*2+1]=new Key{kind=1,code=send[i],flags=6};
        }
        if(!Safe() || !Focused() || send.IndexOfAny(new[]{'\r','\n','\t','\u2028','\u2029'})>=0)return false;
        if(!selected)range.Select();
        // В Chrome и Electron событие выделения асинхронно.
        bool verified=false;
        for(int retry=0;retry<7;retry++){
            if(!Safe() || Program.Input()!=stamp)return false;
            var check=pattern.GetSelection();
            if(check.Length==1 && check[0].GetText(516)==word+tail){verified=true;break;}
            System.Threading.Thread.Sleep(12);
        }
        if(!verified || !Safe() || !Focused() || Program.Input()!=stamp)return false;
        if(SendInput((uint)input.Length,input,40)!=input.Length){return false;}
        }
        Forget();
        if(flags[4]=='1'){
            previous=this;corrected=updated;expires=unchecked(Environment.TickCount+15000);
        }
        if(flags[1]=='1' && action!=5 && window==GetForegroundWindow()){
            int wanted=Regex.IsMatch(updated,@"[а-яё]",RegexOptions.IgnoreCase)?25:9;
            var list=new IntPtr[64];
            int n=GetKeyboardLayoutList(list.Length,list);
            for(int i=0;i<n;i++)if((list[i].ToInt64()&1023)==wanted){
                if(lang!=wanted)PostMessage(window,0x50,IntPtr.Zero,list[i]);
                break;
            }
        }
        return true;
    }
}