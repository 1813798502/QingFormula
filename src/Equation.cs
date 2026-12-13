using System;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Xml;
using System.Xml.Linq;

using System.Runtime.InteropServices;
using System.Text;

internal static class Equation {
    static readonly XNamespace MathML="http://www.w3.org/1998/Math/MathML";
    static readonly XNamespace M="http://schemas.openxmlformats.org/officeDocument/2006/math";
    static readonly XNamespace W="http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    [DllImport("oleaut32.dll", PreserveSig=false)]
    static extern void GetActiveObject(ref Guid clsid, IntPtr reserved, [MarshalAs(UnmanagedType.IUnknown)] out object app);
    static object Active(string id){
        var type=Type.GetTypeFromProgID(id,true);
        Guid clsid=type.GUID;
        GetActiveObject(ref clsid,IntPtr.Zero,out object app);
        return app;
    }
    public static string Current(bool wps){
        try{
            dynamic app=Connect(wps);
            return app.Visible?(string)app.ActiveDocument.Name:null;
        }catch{return null;}
    }
    public static XElement ConvertMath(string math,int size){
        XElement input;
        using(var reader=XmlReader.Create(new StringReader(math),new XmlReaderSettings{DtdProcessing=DtdProcessing.Prohibit,XmlResolver=null, MaxCharactersInDocument=2000000})){
            input=XElement.Load(reader);
        }
        if(input.Name!=MathML+"math"||input.Descendants(MathML+"merror").Any())throw new Exception("公式格式有误，请检查 LaTeX。");
        var eq=NativeMath.Convert(input,size);
        if(eq==null||!eq.Descendants(M+"t").Any())throw new Exception("公式无法转换，请检查输入或使用高清图片。");
        return new XElement(eq);
    }
    static void Add(ZipArchive zip,string name,string body){
        using(var file=new StreamWriter(zip.CreateEntry(name).Open(),new UTF8Encoding(false)))file.Write(body);
    }
    public static byte[] MakeDocument(string math,int size){
        var doc=new XElement(W+"document",new XAttribute(XNamespace.Xmlns+"w",W),new XAttribute(XNamespace.Xmlns+"m",M),
            new XElement(W+"body",new XElement(W+"p",ConvertMath(math,size))));
        using(var buf=new MemoryStream()){
            using(var zip=new ZipArchive(buf,ZipArchiveMode.Create,true)){
                Add(zip,"[Content_Types].xml",@"<Types xmlns=""http://schemas.openxmlformats.org/package/2006/content-types""><Default Extension=""rels"" ContentType=""application/vnd.openxmlformats-package.relationships+xml""/><Override PartName=""/word/document.xml"" ContentType=""application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml""/></Types>");
                Add(zip,"_rels/.rels",@"<Relationships xmlns=""http://schemas.openxmlformats.org/package/2006/relationships""><Relationship Id=""rId1"" Type=""http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument"" Target=""word/document.xml""/></Relationships>");
                Add(zip,"word/document.xml",doc.ToString(SaveOptions.DisableFormatting));
            }
            return buf.ToArray();
        }
    }
    public static object Connect(bool wps){
        try{
            var app=Active(wps?"kwps.Application":"Word.Application");
            if(((dynamic)app).Documents.Count>0)return app;
        }catch(COMException){}
        throw new Exception("请先打开 "+(wps?"WPS 文字":"Word")+" 文档，点一下插入位置，再切回轻公式。也可以导出 DOCX。");
    }
    public static string Insert(object instance,byte[] bytes,string expected=null){
        dynamic app=instance;
        dynamic doc=app.ActiveDocument;
        string name=doc.Name;
        if(expected!=null&&name!=expected)throw new Exception("当前文档已切换，请重新确认。");
        dynamic sel=app.Selection;
        if(doc.ReadOnly)throw new Exception("当前文档只读，请切换到可编辑的文档。");
        if(sel.Start!=sel.End)throw new Exception("已选中内容。请先在文档里单击插入位置，避免覆盖选区。");
        if(sel.OMaths.Count!=0)throw new Exception("光标在已有公式内，请移到公式外再插入。");
        string path=Path.Combine(Path.GetTempPath(),"QingEq-"+Guid.NewGuid().ToString("N")+".docx");
        try{
            File.WriteAllBytes(path,bytes);
            int start=sel.Start;
            dynamic undo=null;
            try{
                try{undo=app.UndoRecord;undo.StartCustomRecord("插入轻公式");}catch{undo=null;}
                sel.InsertFile(path);
                int end=sel.Start;
                dynamic inserted=sel.Range.Duplicate;
                inserted.SetRange(start,end);
                if(inserted.OMaths.Count<1)throw new Exception("未检测到原生公式，请检查文档，必要时撤销并改用导出 DOCX。");
                int mathEnd=inserted.OMaths.Item(1).Range.End;
                if(end==mathEnd+1){
                    dynamic tail=sel.Range.Duplicate;
                    tail.SetRange(mathEnd,end);
                    if((string)tail.Text=="\r"){
                        tail.Delete();
                        sel.SetRange(mathEnd,mathEnd);
                        if(sel.OMaths.Count>0){
                            sel.MoveRight(1,1);
                            if(sel.Start>mathEnd)sel.MoveLeft(1,1);
                            if(sel.Start!=mathEnd)sel.SetRange(mathEnd,mathEnd);
                        }
                    }
                }
            }finally{if(undo!=null)try{undo.EndCustomRecord();}catch{}}
            return name;
        }finally{try{File.Delete(path);}catch(IOException){}}
    }
}
