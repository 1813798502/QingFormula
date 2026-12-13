using System;
using System.IO;
using System.Drawing;
using System.Drawing.Imaging;
using System.Windows.Forms;
using System.Runtime.InteropServices;
using System.Text.Json;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.WinForms;
using System.Threading.Tasks;

internal class App : Form {
    [DllImport("user32.dll")] static extern bool RegisterHotKey(IntPtr h,int id,uint mods,uint key);
    [DllImport("user32.dll")] static extern bool UnregisterHotKey(IntPtr h,int id);
    [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
    readonly WebView2 browser=new WebView2{Dock=DockStyle.Fill};
    readonly JsonSerializerOptions json=new JsonSerializerOptions{IncludeFields=true};
    const string origin="https://qing.local/";
    bool hotkey=false;
#pragma warning disable 0649 // Fields are populated by System.Text.Json.
    internal class Request {
        public string action,latex,math,image,target,expected;
        public int size;
        public bool pin;
    }
#pragma warning restore 0649
    [STAThread] static void Main(){
        SetProcessDPIAware();
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        using(var app=new App())Application.Run(app);
    }
    public App(){
        Text="轻公式 2.0  ·  离线版";
        Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);
        StartPosition=FormStartPosition.CenterScreen;
        float scale;
        using(var g=CreateGraphics())scale=g.DpiX/96;
        var area=Screen.FromPoint(Cursor.Position).WorkingArea;
        MinimumSize=new Size(Math.Min(area.Width,(int)(710*scale)),Math.Min(area.Height,(int)(570*scale)));
        ClientSize=new Size(Math.Min(area.Width-24,(int)(922*scale)),Math.Min(area.Height-65,(int)(696*scale)));
        Controls.Add(browser);
        Shown+=async (s,e)=>await LoadUI();
        FormClosed+=(s,e)=>{if(hotkey)UnregisterHotKey(Handle,753);};
    }
    protected override void WndProc(ref Message msg){
        if(msg.Msg==0x312 && msg.WParam.ToInt32()==753){
            if(WindowState==FormWindowState.Minimized)WindowState=FormWindowState.Normal;
            Activate();browser.Focus();
        }
        base.WndProc(ref msg);
    }
    async Task LoadUI(){
        try{
            string data=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"QingEquationOffline");
#if TEST
            data=Path.GetFullPath("build\\test-profile");
#else
            hotkey=RegisterHotKey(Handle,753,0x4003,(uint)Keys.Q);
#endif
            string runtime=Path.Combine(AppContext.BaseDirectory,"WebView2");
            bool bundled=File.Exists(Path.Combine(runtime,"msedgewebview2.exe"));
            try{
                var env=await CoreWebView2Environment.CreateAsync(bundled?runtime:null,data);
                await browser.EnsureCoreWebView2Async(env);
            }catch when(bundled){
                var fallback=await CoreWebView2Environment.CreateAsync(null,data+"-system");
                await browser.EnsureCoreWebView2Async(fallback);
            }
            var core=browser.CoreWebView2;
            core.Settings.AreDevToolsEnabled=false;
            core.Settings.AreDefaultContextMenusEnabled=false;
            core.Settings.IsStatusBarEnabled=false;
            core.Settings.IsZoomControlEnabled=false;
            core.SetVirtualHostNameToFolderMapping("qing.local",Path.Combine(AppContext.BaseDirectory,"ui"),CoreWebView2HostResourceAccessKind.Deny);
            core.NavigationStarting+=(s,e)=>{e.Cancel=e.Uri!=origin+"index.html";};
            core.NewWindowRequested+=(s,e)=>{e.Handled=true;};
            core.PermissionRequested+=(s,e)=>{e.State=CoreWebView2PermissionState.Deny;};
            core.WebMessageReceived+=Receive;
#if TEST
            core.NavigationCompleted+=async (s,e)=>await Tests.Run(this,browser);
#endif
            core.Navigate(origin+"index.html");
        }catch(Exception e){
#if TEST
            File.WriteAllText("build\\fail.txt",e.ToString());
#else
            MessageBox.Show("请把整个压缩包解压到本地磁盘，确认 WebView2 和 ui 文件夹完整。\n"+e.Message,"轻公式");
#endif
            Close();
        }
    }
    internal static void CopyImage(byte[] png,int dpi){
        using(var ms=new MemoryStream(png))
        using(var img=new Bitmap(ms))
        using(var bitmap=new Bitmap(img.Width,img.Height,PixelFormat.Format24bppRgb)){
            bitmap.SetResolution(dpi,dpi);
            using(var g=Graphics.FromImage(bitmap)){g.Clear(Color.White);g.DrawImageUnscaled(img,0,0);}
            var data=new DataObject();
            var stream=new MemoryStream();
            img.SetResolution(dpi,dpi);
            img.Save(stream,ImageFormat.Png);stream.Position=0;
            data.SetData("PNG",false,stream);data.SetData(DataFormats.Bitmap,true,bitmap);
            Clipboard.SetDataObject(data,true,5,80);
        }
    }
    bool Save(string type,byte[] data){
        using(var dlg=new SaveFileDialog{FileName="公式."+type,Filter=type.ToUpper()+" 文件|*."+type,DefaultExt=type,RestoreDirectory=true}){
            if(dlg.ShowDialog(this)!=DialogResult.OK)return false;
            File.WriteAllBytes(dlg.FileName,data);
            return true;
        }
    }
    void Reply(string msg,bool ok){
        browser.CoreWebView2.PostWebMessageAsJson(JsonSerializer.Serialize(new {msg,ok,hotkey}));
    }
    void Receive(object sender,CoreWebView2WebMessageReceivedEventArgs args){
        if(args.Source!=origin+"index.html")return;
        try{
            var req=JsonSerializer.Deserialize<Request>(args.WebMessageAsJson,json);
            if(req.action=="ready"){
                browser.CoreWebView2.PostWebMessageAsJson(JsonSerializer.Serialize(new {
                    targets=true,word=Equation.Current(false),wps=Equation.Current(true),hotkey
                }));
                return;
            }
            if(req.action=="pin"){TopMost=req.pin;return;}
            if(req.action=="copy"){Clipboard.SetText(req.latex);Reply("已复制 LaTeX",true);return;}
            if(req.size<6||req.size>72)throw new Exception("请检查字号。");
            if(req.action=="png"||req.action=="savepng"){
                var bytes=Convert.FromBase64String(req.image);
                if(req.action=="png"){CopyImage(bytes,384);Reply("已复制高清图片，回到文档按 Ctrl + V 粘贴",true);}
                else if(Save("png",bytes))Reply("已保存透明 PNG 图片",true);
                else Reply("已取消保存",false);
                return;
            }
            byte[] doc=Equation.MakeDocument(req.math,req.size);
            if(req.action=="docx"){
                if(Save("docx",doc))Reply("已导出含可编辑公式的 DOCX",true);else Reply("已取消保存",false);
            }else if(req.action=="insert"){
                if(req.target!="word"&&req.target!="wps")throw new Exception("请在左下角选择 Word 或 WPS 文字。");
                bool wps=req.target=="wps";
                var current=Equation.Current(wps);
                if(current==null)throw new Exception("未连接到 "+(wps?"WPS 文字":"Word")+" 文档。请检查左下角的选择，或切回文档单击插入位置。");
                if(req.expected!=current)throw new Exception("目标文档有变化，请切回文档，再返回轻公式核对目标。");
                object app=Equation.Connect(wps);
                string name=Equation.Insert(app,doc,current);
                Reply("已插入 "+name+"，可在文档中直接编辑",true);
            }
        }catch(Exception ex){Reply(ex is COMException?"文档暂时不可用，请关闭弹窗或退出兼容模式。"+ex.Message:ex.Message,false);}
    }
}
