using System;
using System.IO;
using System.Windows.Forms;
using System.Text.Json;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.WinForms;
using System.Threading.Tasks;
internal static class Tests{
    
    static WebView2 web;
    static async Task<string> Eval(string expression){
        string s=await web.ExecuteScriptAsync("(()=>{try{return "+expression+"}catch(e){return 'ERROR: '+e.stack}})()");
        return JsonSerializer.Deserialize<string>(s);
    }
    static async Task Shot(string name){
        using(var img=File.Create("build\\"+name+".png"))await web.CoreWebView2.CapturePreviewAsync(CoreWebView2CapturePreviewImageFormat.Png,img);
    }
    public static async Task Run(Form form, WebView2 browser){
        web=browser;
        try{
            using(var proc=System.Diagnostics.Process.GetProcessById((int)web.CoreWebView2.BrowserProcessId)){
                Console.WriteLine("Runtime "+Environment.Version+" WebView2 "+web.CoreWebView2.Environment.BrowserVersionString+" @ "+proc.MainModule.FileName);
                if(!proc.MainModule.FileName.StartsWith(Path.Combine(AppContext.BaseDirectory,"WebView2"),StringComparison.OrdinalIgnoreCase))throw new Exception("WebView2 is not bundled");
            }
            for(int i=0;i<25;i++){
                if(await Eval("String(window.initialized)")=="true")break;
                await Task.Delay(150);
            }
            Console.WriteLine(await Eval("[window.initialized,typeof MathJax.tex2mml,typeof MathfieldElement,typeof selectTab,document.querySelector('#msg').textContent].join('/')"));
            await Shot("empty");
            Console.WriteLine(await Eval("(()=>{replaceFormula('');$('keys').firstChild.click();return field.value})()"));
            Console.WriteLine("Template filled: "+await Eval("(()=>{field.insert('a');field.executeCommand('moveToNextPlaceholder');field.insert('b');return field.value})()"));
            Console.WriteLine(await Eval("(()=>{replaceFormula('');return field.value})()"));
            Console.WriteLine(await Eval("Object.keys(palettes).map(x=>{selectTab(x);return x+':'+$('keys').querySelectorAll('[data-mml-node=merror]').length}).join(',')"));
            await Eval("selectTab('常用')");
            for(int i=0;i<5;i++){
                string n=i.ToString();
                Console.WriteLine(await Eval("(()=>{document.querySelectorAll('#samples button')["+n+"].click();return tex.value;})()"));
                string m=await Eval("convert(tex.value)");
                if(m==null||!m.StartsWith("<math"))throw new Exception(m??"Null conversion");
                File.WriteAllText("build\\"+n+".mml",m);
                File.WriteAllBytes("build\\"+n+".docx",Equation.MakeDocument(m,12));
                await Eval("(()=>{window.img='';renderPNG(tex.value,12).then(x=>window.img=x).catch(e=>window.img='ERROR: '+e);return 'wait';})()");
                await Task.Delay(220);
                string png=await Eval("window.img");
                if(string.IsNullOrEmpty(png)||png.StartsWith("ERROR"))throw new Exception(png??"png null");
                File.WriteAllBytes("build\\eq"+n+".png",Convert.FromBase64String(png));
                if(i==2)await Shot("filled");
            }
            Console.WriteLine(await Eval("(()=>{let errors=[]; for(const x of Object.keys(palettes)){selectTab(x); for(const b of $('keys').children){replaceFormula('');b.click();let v=tex.value.replace(/\\\\placeholder\\{\\}/g,'{x}');try{convert(v)}catch(e){errors.push([b.title,v,e.message])}}}return JSON.stringify(errors)})()"));
            await Eval("(()=>{host.postMessage({action:'insert',size:0});})()");
            await Task.Delay(400);
            Console.WriteLine("Bridge: "+await Eval("$('msg').textContent"));
            string[] batch=JsonSerializer.Deserialize<string[]>(await Eval("JSON.stringify(Object.values(palettes).flatMap(list=>list.split('\\n').map(row=>convert(row.split('|')[1].replaceAll('?','{x}')))))"));
            int passed=0;
            foreach(var math in batch){
                try{Equation.MakeDocument(math,12);passed++;}
                catch(Exception e){Console.WriteLine(e.Message+" "+math);}
            }
            Console.WriteLine("Native conversion "+passed+"/"+batch.Length);
            if(Environment.GetEnvironmentVariable("CHECK_OFFICE")=="1"){
                foreach(string id in new[]{"kwps.Application","Word.Application"})TestOffice(id);
            }
            Console.WriteLine("Finished");
        }catch(Exception e){Console.WriteLine(e.ToString());}
        finally{form.Close();}
    }
    static void TestOffice(string id){
        dynamic a=Activator.CreateInstance(Type.GetTypeFromProgID(id));
        Console.WriteLine(id+" "+a.Path);
        int initial=a.Documents.Count;
        dynamic d=null;
        try{
            d=a.Documents.Add();
            d.Content.Text="AB";
            d.Range(1,1).Select();
            object active=a;
            if(!Object.ReferenceEquals((object)a.ActiveDocument,(object)d))throw new Exception("Unexpected active document");
            for(int i=0;i<5;i++){
                if(i>0){a.Selection.TypeText(" + ");Console.WriteLine("after typing caret="+a.Selection.Start+" in="+a.Selection.OMaths.Count+" expected="+(d.Content.End-2));}
                Equation.Insert(active,File.ReadAllBytes("build\\"+i+".docx"),(string)d.Name);
                Console.WriteLine("eq="+d.OMaths.Count+" paragraphs="+d.Paragraphs.Count+" caret="+a.Selection.Start+" in="+a.Selection.OMaths.Count+" expected="+(d.Content.End-2));
            }
            string text=d.Content.Text;
            if(d.OMaths.Count!=5||d.Paragraphs.Count!=1||!text.StartsWith("A")||!text.EndsWith("B\r"))throw new Exception("Roundtrip failed");
            File.WriteAllText("build\\"+id+"-out.xml",(string)d.Content.WordOpenXML);
            Console.WriteLine("Inline roundtrip passed.");
            foreach (var before in new[]{"","正文"}){
                d.Close(0);
                d=a.Documents.Add();
                d.Content.Text=before;
                d.Range(before.Length,before.Length).Select();
                Equation.Insert(active,File.ReadAllBytes("build\\0.docx"),(string)d.Name);
                Console.WriteLine("At end "+before+": "+a.Selection.Start+" expected "+(d.Content.End-1));
                a.Selection.TypeText("后文");
                string xml=d.Content.WordOpenXML;
                File.WriteAllText("build\\"+id+"-end-"+before.Length+".xml",xml);
                Console.WriteLine("math="+d.OMaths.Count+" paragraphs="+d.Paragraphs.Count+" plain text after formula="+(xml.LastIndexOf("后文")>xml.LastIndexOf("</m:oMath>")));
            }
            d.Content.Text="123";
            d.Range(0,2).Select();
            try{Equation.Insert(active,File.ReadAllBytes("build\\1.docx"));}catch(Exception e){Console.WriteLine("Selection guard: "+e.Message);}
            if(d.Content.Text!="123\r")throw new Exception("Selection protection failed");
        }catch(Exception e){Console.WriteLine(e);if(d!=null)File.WriteAllText("build\\"+id+"-err.xml",(string)d.Content.WordOpenXML);}
        finally{if(d!=null)d.Close(0);if(initial==0 && a.Documents.Count==0)a.Quit();}
    }
}

