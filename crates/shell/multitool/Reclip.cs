using System;
using System.Net.Http;
using System.Threading.Tasks;
using System.Web.Script.Serialization;
using System.Text;
using System.Windows.Forms;
using Microsoft.Web.WebView2.WinForms;

partial class Desk {
    // Адрес сервера фиксирован. Не запускаем команды из поля ввода.
    static readonly HttpClient client=new HttpClient(new HttpClientHandler{AllowAutoRedirect=false}){BaseAddress=new Uri("https://tools.crrl.ru/reclip/api/")};
    static async Task<dynamic> Api(string route,object body){
        var json=new JavaScriptSerializer();
        using(var response=body==null?await client.GetAsync(route):await client.PostAsync(route,new StringContent(json.Serialize(body),Encoding.UTF8,"application/json"))){
            response.EnsureSuccessStatusCode();
            var data=json.DeserializeObject(await response.Content.ReadAsStringAsync()) as System.Collections.Generic.Dictionary<string,object>;
            if(data==null||data.ContainsKey("error")&&data["error"]!=null)throw new Exception();
            return data;
        }
    }
    static async void Download(WebView2 view,string msg,bool russian){
        string result=russian?"Не удалось скачать. Проверьте ссылку и доступность видео.":"Could not download. Check the URL and video availability.";
        try{
            string format=msg.Substring(0,5),url=msg.Substring(5);
            if((format!="video"&&format!="audio")||new Uri(url).Scheme!="https")throw new Exception();
            var info=await Api("info",new{url});
            var formats=info.ContainsKey("formats")?info["formats"] as object[]:null;
            object fid=formats!=null&&formats.Length>0?((dynamic)formats[0])["id"]:null;
            if(view.IsDisposed)return;
            var job=await Api("download",new{url,format,format_id=fid,title=info.ContainsKey("title")?info["title"]:""});
            string token=(string)job["job_id"];
            if(!System.Text.RegularExpressions.Regex.IsMatch(token,"^[A-Za-z0-9_-]{1,128}$"))throw new Exception();
            for(int i=0;i<180;i++){
                await Task.Delay(2000);if(view.IsDisposed)return;
                var state=await Api("status/"+token,null);
                if(state["status"]=="error")break;
                if(state["status"]!="done")continue;
                using(var dialog=new SaveFileDialog{FileName=format=="video"?"Reclip.mp4":"Reclip.mp3",Filter="Files|*.*"}){
                    if(dialog.ShowDialog(view.FindForm())!=DialogResult.OK){result=russian?"Отменено":"Cancelled";break;}
                    using(var r=await client.GetAsync("file/"+token,HttpCompletionOption.ResponseHeadersRead)){
                        r.EnsureSuccessStatusCode();
                        string tmp=dialog.FileName+"."+Guid.NewGuid()+".part";
                        try{
                            using(var file=System.IO.File.Open(tmp,System.IO.FileMode.CreateNew,System.IO.FileAccess.Write)){
                                await r.Content.CopyToAsync(file);if(file.Length==0)throw new Exception();
                            }
                            if(System.IO.File.Exists(dialog.FileName))System.IO.File.Replace(tmp,dialog.FileName,null);
                            else System.IO.File.Move(tmp,dialog.FileName);
                        }finally{if(System.IO.File.Exists(tmp))System.IO.File.Delete(tmp);}
                    }
                    result=russian?"Файл сохранён":"File saved";
                }
                break;
            }
        }catch(Exception){}
        if(!view.IsDisposed)view.CoreWebView2.PostWebMessageAsString(result);
    }
}
