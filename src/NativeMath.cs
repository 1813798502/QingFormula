using System;
using System.Collections.Generic;
using System.Linq;
using System.Xml.Linq;

// Convert presentation MathML locally. No Office files or automation are involved.
internal sealed class NativeMath {
    static readonly XNamespace M="http://schemas.openxmlformats.org/officeDocument/2006/math";
    static readonly XNamespace W="http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    static XElement E(string name, params object[] values)=>new XElement(M+name,values);
    static XElement P(string name,string value)=>E(name,new XAttribute(M+"val",value));
    static string Kind(XElement x)=>x.Name.LocalName;
    readonly int size;
    NativeMath(int size){this.size=size;}
    public static XElement Convert(XElement math,int size){
        if(math.Descendants().Take(16001).Count()>16000 || math.Descendants().Any(n=>n.Ancestors().Take(128).Count()>=128))
            throw new Exception("公式过长或嵌套过深，请拆成几条。");
        return E("oMath",new NativeMath(size).Sequence(math.Elements()));
    }
    XElement Text(string text,string variant="normal",bool literal=false){
        string style=variant switch {"italic"=>"i","bold"=>"b","bold-italic"=>"bi",_=>"p"};
        string script=variant switch {"double-struck"=>"double-struck","script"=>"script","fraktur"=>"fraktur","sans-serif"=>"sans-serif",_=>null};
        var pr=E("rPr",literal?E("nor"):null,script==null?null:P("scr",script),literal?null:P("sty",style));
        var fonts=new XElement(W+"rFonts",new XAttribute(W+"ascii","Cambria Math"),new XAttribute(W+"hAnsi","Cambria Math"));
        return E("r",pr,new XElement(W+"rPr",fonts,new XElement(W+"sz",new XAttribute(W+"val",size*2))),
              E("t",new XAttribute(XNamespace.Xml+"space","preserve"),text));
    }
    static bool IsLarge(string s)=>s.Length==1 && "∑∏∐∫∬∭∮∯∰⋃⋂⋁⋀⨁⨂".Contains(s);
    static string Val(XElement n,string attr)=>(string)n.Attribute(attr)??"";
    static XElement Fence(string l,string r,object body)=>E("d",E("dPr",P("begChr",l),P("endChr",r)),E("e",body));
    IEnumerable<XElement> Sequence(IEnumerable<XElement> nodes){
        var list=nodes.ToArray();
        for(int i=0;i<list.Length;i++){
            var x=list[i];
            var k=Kind(x);
            var c=x.Elements().ToArray();
            bool scripted=k is "munder" or "mover" or "munderover" or "msup" or "msub" or "msubsup";
            var op=scripted&&c.Length>0?c[0]:x;
            if(Kind(op)=="mo" && IsLarge(op.Value)){
                bool lo=k is "munder" or "munderover" or "msub" or "msubsup";
                bool hi=k is "mover" or "munderover" or "msup" or "msubsup";
                bool limits=k is "munder" or "mover" or "munderover";
                var props=E("naryPr",P("chr",op.Value),P("limLoc",limits?"undOvr":"subSup"),P("grow","1"),P("subHide",lo?"0":"1"),P("supHide",hi?"0":"1"));
                object arg=null;
                if(i+1<list.Length && Kind(list[i+1]) is "mi" or "mn" or "mrow" or "mfrac" or "msqrt" or "msup" or "msub" or "msubsup")
                    arg=Node(list[++i]);
                yield return E("nary",props,E("sub",lo?Node(c[1]):null),E("sup",hi?Node(c[^1]):null),E("e",arg));
            }else{
                object result=Node(x);
                if(result is XElement e)yield return e;
                else if(result is IEnumerable<XElement> group)foreach(var item in group)yield return item;
            }
        }
    }
    object Node(XElement x){
        var k=Kind(x);
        var a=x.Elements().ToArray();
        object At(int i)=>Node(a[i]);
        switch(k){
            case "mi":case "mn":case "mo":case "mtext":case "ms":{
                string t=x.Value.Replace("\u2061","").Replace("\u2062","").Replace("\u2063","");
                if(t.Length==0)return null;
                string variant=(string)x.AncestorsAndSelf().Attributes("mathvariant").FirstOrDefault();
                return Text(t,variant??(k=="mi"&&t.Length==1&&char.IsLetter(t[0])?"italic":"normal"),k=="mtext");
            }
            case "mspace":return Val(x,"width").StartsWith("-")?null:Text(Val(x,"width")=="1em"?"\u2003":"\u2009");
            case "mrow":case "mstyle":case "mpadded":case "mtd":case "math":
                if(a.Length>=2&&Kind(a[0])=="mo"&&Kind(a[^1])=="mo"&&
                  ((Val(a[0],"data-mjx-texclass")=="OPEN"&&Val(a[^1],"data-mjx-texclass")=="CLOSE")||
                  (Val(a[0],"fence")=="true"&&Val(a[^1],"fence")=="true")))
                    return Fence(a[0].Value,a[^1].Value,Sequence(a.Skip(1).Take(a.Length-2)));
                return Sequence(a);
            case "semantics":return At(0);
            case "mfrac":
                return E("f",E("fPr",P("type",Val(x,"linethickness") is "0" or "0px" or "0em" or "0pt"?"noBar":"bar")),E("num",At(0)),E("den",At(1)));
            case "msqrt":return E("rad",E("radPr",P("degHide","1")),E("deg"),E("e",Sequence(a)));
            case "mroot":return E("rad",E("radPr",P("degHide","0")),E("deg",At(1)),E("e",At(0)));
            case "msub":return E("sSub",E("e",At(0)),E("sub",At(1)));
            case "msup":return E("sSup",E("e",At(0)),E("sup",At(1)));
            case "msubsup":return E("sSubSup",E("e",At(0)),E("sub",At(1)),E("sup",At(2)));
            case "mover":case "munder":{
                bool top=k=="mover";
                string mark=a[1].Value;
                if(Kind(a[1])=="mo"){
                    if(mark is "¯" or "‾" or "_" or "―" or "\u0332" or "\u0305")
                        return E("bar",E("barPr",P("pos",top?"top":"bot")),E("e",At(0)));
                    if(mark is "⏞" or "⏟" or "⏜" or "⏝")
                        return E("groupChr",E("groupChrPr",P("chr",mark),P("pos",top?"top":"bot"),P("vertJc",top?"bot":"top")),E("e",At(0)));
                    string accent=mark switch {"^" or "ˆ"=>"\u0302","~" or "˜"=>"\u0303","˙"=>"\u0307","¨"=>"\u0308","→"=>"\u20D7","ˇ"=>"\u030C","´"=>"\u0301",_=>mark};
                    if(top&&accent.Length==1)return E("acc",E("accPr",P("chr",accent)),E("e",At(0)));
                }
                return E(top?"limUpp":"limLow",E("e",At(0)),E("lim",At(1)));
            }
            case "munderover":return E("limUpp",E("e",E("limLow",E("e",At(0)),E("lim",At(1)))),E("lim",At(2)));
            case "mtable":{
                int cols=a.Max(r=>r.Elements().Count());
                if(cols<1||cols>63)throw new Exception("不支持此矩阵的列数，请改用图片。");
                var mc=E("mc",E("mcPr",P("count",cols.ToString()),P("mcJc",Val(x,"columnalign").StartsWith("left")?"left":"center")));
                var mat=E("m",E("mPr",P("baseJc","center"),P("plcHide","1"),E("mcs",mc)));
                foreach(var row in a){
                    var cells=row.Elements().ToArray();
                    mat.Add(E("mr",Enumerable.Range(0,cols).Select(j=>E("e",j<cells.Length?Node(cells[j]):null))));
                }
                return mat;
            }
            default:throw new Exception("原生公式暂不支持 "+k+"，请尝试高清图片。");
        }
    }
}
