using System;
using System.IO;
using Microsoft.Win32;
using System.Windows.Forms;
using System.Reflection;


[assembly: AssemblyVersion("3.3.0.0")]
static class Setup {
    const string Id = "QingFormula.Ribbon";
    const string GuidKey = "{6C00A1F3-E996-4A41-AC97-52EAFBE9BD71}";
    const string Clsid = @"Software\Classes\CLSID\" + GuidKey;
    const string Prog = @"Software\Classes\" + Id;
    const string Word = @"Software\Microsoft\Office\Word\Addins\" + Id;
    const string Wps = @"Software\Kingsoft\Office\WPS\Addins\" + Id;
    const string Title = "轻公式 3.3  ·  原生功能区管理";
    static readonly string Dir = AppDomain.CurrentDomain.BaseDirectory;
    static string Dll(RegistryView view) {
        return Path.Combine(Dir,"QingFormula.Office"+(view==RegistryView.Registry32?"32":"64")+".dll");
    }
    static void CheckBinary(RegistryView view) {
        using(var file=new BinaryReader(File.Open(Dll(view),FileMode.Open,FileAccess.Read,FileShare.Read))) {
            if(file.ReadUInt16()!=0x5a4d) throw new IOException("文件格式错误："+Dll(view));
            file.BaseStream.Position=60;
            file.BaseStream.Position=file.ReadUInt32();
            if(file.ReadUInt32()!=0x4550 || file.ReadUInt16()!=(view==RegistryView.Registry32?0x14c:0x8664))
                throw new IOException("组件位数错误："+Dll(view));
        }
    }
    static readonly RegistryView[] Views = Environment.Is64BitOperatingSystem ?
        new[]{RegistryView.Registry32,RegistryView.Registry64} : new[]{RegistryView.Registry32};

    static RegistryKey User(RegistryView view) {
        return RegistryKey.OpenBaseKey(RegistryHive.CurrentUser,view);
    }
    static bool Empty(RegistryKey k,string path) {
        if(k.ValueCount!=0) return false;
        if(k.SubKeyCount==0) return true;
        if(path!=Clsid || k.SubKeyCount!=1) return false;
        using(var sub=k.OpenSubKey("InprocServer32"))
            return sub!=null && sub.ValueCount==0 && sub.SubKeyCount==0;
    }
    static void Check(RegistryKey root,string path,string value,string expected,bool install) {
        using(var k=root.OpenSubKey(path)) {
            // A partially created key can survive a failed installation.
            // Only take ownership when no data or child keys would be overwritten.
            if(install && k!=null && Empty(k,path)) return;
            if(k!=null && !String.Equals(k.GetValue(value) as string,expected,StringComparison.OrdinalIgnoreCase))
                throw new InvalidOperationException("注册信息不匹配，已停止以保护现有数据。\n"+root.View+" · "+path+
                    "\n已有字段："+String.Join(", ",k.GetValueNames())+"\n子项："+String.Join(", ",k.GetSubKeyNames()));
        }
    }
    static void Register(RegistryKey user) {
        using(var key=user.CreateSubKey(Prog)) {
            key.SetValue(null,Id);
            using(var sub=key.CreateSubKey("CLSID")) sub.SetValue(null,GuidKey);
        }
        using(var key=user.CreateSubKey(Clsid)) {
            key.SetValue(null,Id);
            using(var sub=key.CreateSubKey("ProgId")) sub.SetValue(null,Id);
            using(var server=key.CreateSubKey("InprocServer32")) {
                // Migrate this component's previous managed registration in place.
                foreach(string name in new[]{"Class","Assembly","RuntimeVersion","CodeBase"})
                    server.DeleteValue(name,false);
                using(var old=server.OpenSubKey("3.3.0.0",true)){
                    if(old!=null && Equals(old.GetValue("Class"),"QingFormula.Connect"))
                        foreach(string name in new[]{"Class","Assembly","RuntimeVersion","CodeBase"})
                            old.DeleteValue(name,false);
                }
                server.SetValue(null,Dll(user.View));
                server.SetValue("ThreadingModel","Apartment");
            }
        }
        foreach(string path in new[]{Word,Wps}) using(var addin=user.CreateSubKey(path)) {
            addin.SetValue("FriendlyName","轻公式");
            addin.SetValue("Description","轻公式 · 公式编辑、截图识别与论文排版");
            addin.SetValue("Owner",GuidKey);
            addin.SetValue("CommandLineSafe",0,RegistryValueKind.DWord);
            addin.SetValue("LoadBehavior",3,RegistryValueKind.DWord);
        }
    }
    static void Verify(RegistryKey root, bool install) {
        foreach(string path in new[]{Word,Wps,Prog,Clsid}) using(var k=root.OpenSubKey(path)){
            bool ok=(k!=null)==install;
            if(ok && install){
                if(path==Word || path==Wps) ok=Equals(k.GetValue("Owner"),GuidKey) &&
                    Equals(k.GetValue("LoadBehavior"),3) && Equals(k.GetValue("FriendlyName"),"轻公式");
                else if(path==Prog) {
                    using(var sub=k.OpenSubKey("CLSID")) ok=sub!=null && Equals(sub.GetValue(null),GuidKey);
                } else {
                    using(var sub=k.OpenSubKey("InprocServer32")) ok=sub!=null &&
                        Equals(sub.GetValue(null),Dll(root.View)) &&
                        Equals(sub.GetValue("ThreadingModel"),"Apartment");
                }
            }
            if(!ok) throw new IOException("注册结果与预期不符，请检查当前用户的写入权限。\n"+root.View+" · "+path);
        }
    }
    static bool Installed() {
        using(var root=User(RegistryView.Registry32))
        using(var key=root.OpenSubKey(Word)) return key!=null && (key.GetValue("Owner") as string)==GuidKey;
    }
    static void Apply(bool install) {
        if(install) {
            if(new Uri(Dir).IsUnc || !File.Exists(Path.Combine(Dir,"轻公式.exe")) ||
               !File.Exists(Path.Combine(Dir,@"ui\index.html")))
                throw new IOException("请将完整软件包解压到本地固定目录，再安装功能区。");
            foreach(var view in Views) CheckBinary(view);
        }
        foreach(var view in Views) using(var root=User(view)) {
            Check(root,Clsid,null,Id,install);
            Check(root,Prog,null,Id,install);
            Check(root,Word,"Owner",GuidKey,install);
            Check(root,Wps,"Owner",GuidKey,install);
        }
        foreach(var view in Views) using(var root=User(view)) {
            if(install) Register(root);
            else foreach(string path in new[]{Word,Wps,Prog,Clsid}) root.DeleteSubKeyTree(path,false);
        }
        foreach(var view in Views) using(var root=User(view)) Verify(root,install);
    }
    [STAThread] static int Main(string[] args) {
        bool interactive=args.Length==0;
        try {
            bool install;
            if(interactive) {
                var answer=MessageBox.Show((Installed()?"已注册轻公式功能区。":"尚未注册轻公式功能区。")+
                    "\n\n是　安装或修复 Word 和 WPS 文字功能区\n否　移除功能区，保留编辑器及模型\n取消　不做更改\n\n仅影响当前用户。安装后请勿移动软件目录。\n"+Dir,
                    Title,MessageBoxButtons.YesNoCancel,MessageBoxIcon.Question,MessageBoxDefaultButton.Button3);
                if(answer==DialogResult.Cancel) return 0;
                install=answer==DialogResult.Yes;
            } else if(args.Length==1 && (args[0]=="--install" || args[0]=="--remove")) install=args[0]=="--install";
            else return 2;
            Apply(install);
            if(interactive) MessageBox.Show((install?"当前账户的注册信息已写入并校验。":"已移除功能区注册。")+
                "\n请保存工作并重新启动 Word 和 WPS 文字以生效。"+(install?"\n若没有出现“轻公式”选项卡，请检查 COM 加载项和单位策略。":""),
                Title,MessageBoxButtons.OK,MessageBoxIcon.Information);
            return 0;
        } catch(Exception e) {
            if(interactive) MessageBox.Show(e.Message,Title,MessageBoxButtons.OK,MessageBoxIcon.Error);
            else Console.Error.WriteLine(e.Message);
            return 1;
        }
    }
}
