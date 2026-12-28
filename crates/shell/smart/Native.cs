using System;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.RegularExpressions;

// Стандартные Windows Edit и RichEdit: сохраняем выделение и встроенную отмену.
sealed class Native {
    [StructLayout(LayoutKind.Sequential)]struct Gui{
        public int size,flags;
        public IntPtr active,focus,capture,menu,move,caret;
        public int left,top,right,bottom;
    }
    [DllImport("user32.dll")]static extern bool GetGUIThreadInfo(uint thread,ref Gui gui);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern int GetClassName(IntPtr w,StringBuilder name,int n);
    [DllImport("user32.dll",EntryPoint="GetWindowLongW")]static extern int Style(IntPtr w,int n);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern IntPtr SendMessageTimeout(IntPtr w,int msg,IntPtr wp,IntPtr lp,int flags,int ms,out IntPtr ret);
    static int Call(IntPtr w,int m,int wp,IntPtr lp){
        IntPtr ret;
        if(SendMessageTimeout(w,m,(IntPtr)wp,lp,2,100,out ret)==IntPtr.Zero)throw new TimeoutException();
        return (int)ret;
    }
    static IntPtr Focus(){
        var gui=new Gui{size=Marshal.SizeOf(typeof(Gui))};
        return GetGUIThreadInfo(0,ref gui)?gui.focus:IntPtr.Zero;
    }
    public readonly IntPtr h;
    public readonly int start,end;
    public readonly string left,right;
    public bool Safe(){return h==Focus() && (Style(h,-16)&0x8000820)==0 && Call(h,0xd2,0,IntPtr.Zero)==0;}
    public static bool Standard(){
        var cls=new StringBuilder(160);GetClassName(Focus(),cls,160);
        return Regex.IsMatch(cls.ToString(),@"^(WindowsForms\d+\.)?(EDIT|RICHEDIT(?:20[AW]|50W|D2DPT|D2D)?)(\.|$)",RegexOptions.IgnoreCase);
    }
    public Native(){
        h=Focus();
        if(!Standard()||!Safe())throw new InvalidOperationException();
        int n=Call(h,14,0,IntPtr.Zero);
        if(n<1)throw new InvalidOperationException();
        if(n>8192)throw new NotSupportedException();
        var ptr=Marshal.AllocHGlobal((n+2)*2);
        try{
            int sel=Call(h,0xb0,0,IntPtr.Zero);
            start=sel&65535;end=sel>>16;
            int len=Call(h,13,n+1,ptr);
            if(end>len||start>end||end-start>512)throw new InvalidOperationException();
            int pos=Math.Max(0,start-192);
            left=Marshal.PtrToStringUni(ptr+2*pos,end-pos);
            right=end<len?Marshal.PtrToStringUni(ptr+2*end,1):"";
            if(left.Contains("\r") || left.Contains("\n")){
                if(Style(h,-16)==0)throw new InvalidOperationException();
                var cls=new StringBuilder(160); GetClassName(h,cls,160);
                if(cls.ToString().ToLowerInvariant().Contains("rich"))throw new NotSupportedException();
            }
        }finally{Marshal.FreeHGlobal(ptr);}
    }
    public bool Replace(string source,string dest,int stamp){
        var now=new Native();
        if(now.h!=h||now.start!=start||now.end!=end||now.left!=left||now.right!=right||
            !left.EndsWith(source,StringComparison.Ordinal)||!Safe())return false;
        var ptr=Marshal.StringToHGlobalUni(dest);
        try{
            Call(h,0xb1,end-source.Length,(IntPtr)end);
            if(!Safe() || Call(h,0xb0,0,IntPtr.Zero)!=((end<<16)|(end-source.Length)))return false;
            Call(h,0xc2,1,ptr);
            return true;
        }finally{Marshal.FreeHGlobal(ptr);}
    }
}
