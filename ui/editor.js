'use strict';
const $=id=>document.getElementById(id), field=$('field'), tex=$('tex'), host=window.chrome.webview;
const icons={
book:'M12 6Q7 2 2 5V20Q7 17 12 21Q17 17 22 20V5Q17 2 12 6V21',
mini:'M4 4H20V20H4ZM11 12H17V17H11Z',
up:'M6 15l6-6 6 6',
clock:'M3 11a9 9 0 1 1 2 7M3 5v6h6M12 7v5l3 2',
pin:'M9 4h6l-1 7 4 3v1H6v-1l4-3zM12 15v6M8 4h8',
help:'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M9.5 9a2.5 2.5 0 1 1 4 2c-1 .7-1.5 1-1.5 2M12 16h.01',
undo:'M8 5 3 10l5 5M4 10h10a6 6 0 0 1 6 6v2',
redo:'M16 5l5 5-5 5M20 10H10a6 6 0 0 0-6 6v2',
trash:'M4 6h16m-14 0 1 14h10l1-14M9 6V3h6v3M10 9v8m4-8v8',
copy:'M9 9h11v12H9zM5 15H4V3h11v2',
image:'M3 4h18v16H3zM3 17l5-5 4 4 4-5 5 6M9 8a1 1 0 1 1-2 0 1 1 0 1 1 2 0',
enter:'M20 5v10H4m5-5-5 5 5 5',down:'M6 9l6 6 6-6'
};
document.querySelectorAll('[data-icon]').forEach(el=>el.innerHTML='<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round"><path d="'+icons[el.dataset.icon]+'"/></svg>');
MathfieldElement.locale='zh-CN';
MathfieldElement.fontsDirectory='./fonts';
MathfieldElement.soundsDirectory=null;
field.mathVirtualKeyboardPolicy='manual';
field.smartFence=false;
field.menuItems=[];
const raw=String.raw;
const palettes={
'常用':raw`分式|\frac{?}{?}| \frac{a}{b}
平方根|\sqrt{?}|\sqrt{x}
多次根|\sqrt[?]{?}|\sqrt[n]{x}
上标|^{?}|x^n
下标|_{?}|x_i
上下标|_{?}^{?}|x_i^n
求和|\sum_{?}^{?}|\sum_{i=1}^n
连乘|\prod_{?}^{?}|\prod_i^n
定积分|\int_{?}^{?}|\int_a^b
极限|\lim_{?\to ?}|\lim_{x\to 0}
向量|\vec{?}|\vec{v}
平均值|\overline{?}|\overline{x}
圆括号|\left(?\right)|(x)
方括号|\left[?\right]|[x]
绝对值|\left\lvert ?\right\rvert|\lvert x\rvert
二阶矩阵|\begin{bmatrix}?&?\\?&?\end{bmatrix}|\begin{bmatrix}a&b\\c&d\end{bmatrix}
分段函数|\begin{cases}?&?\\?&?\end{cases}|\begin{cases}a\\b\end{cases}
偏导数|\frac{\partial ?}{\partial ?}|\frac{\partial y}{\partial x}
无穷大|\infty
圆周率|\pi
正负号|\pm
乘号|\times
小于等于|\leq
大于等于|\geq`,
'微积分':raw`不定积分|\int ?\,\mathrm{d}?|\int f\,dx
定积分|\int_{?}^{?}?\,\mathrm{d}?|\int_a^b
二重积分|\iint_{?}|\iint_D
三重积分|\iiint_{?}|\iiint_V
曲线积分|\oint_{?}|\oint_C
求和|\sum_{?}^{?}|\sum_{i=1}^n
连乘|\prod_{?}^{?}|\prod_i^n
极限|\lim_{?\to ?}|\lim_{x\to a}
导数|\frac{\mathrm{d}?}{\mathrm{d}?}|\frac{dy}{dx}
偏导数|\frac{\partial ?}{\partial ?}|\frac{\partial f}{\partial x}
二阶导数|\frac{\mathrm{d}^2?}{\mathrm{d}?^2}|\frac{d^2y}{dx^2}
二阶偏导|\frac{\partial^2 ?}{\partial ?^2}|\frac{\partial^2 f}{\partial x^2}
微分|\mathrm{d}
偏微分|\partial
梯度|\nabla
拉普拉斯|\nabla^2
增量|\Delta
无穷|\infty
趋向|\to
一阶导|^{\prime}|f'
二阶导|^{\prime\prime}|f''
一阶时间导数|\dot{?}|\dot{x}
二阶时间导数|\ddot{?}|\ddot{x}
等价|\sim`,
'矩阵与括号':raw`二阶方阵|\begin{bmatrix}?&?\\?&?\end{bmatrix}|\begin{bmatrix}a&b\\c&d\end{bmatrix}
圆括号矩阵|\begin{pmatrix}?&?\\?&?\end{pmatrix}|\begin{pmatrix}a&b\\c&d\end{pmatrix}
三阶矩阵|\begin{bmatrix}?&?&?\\?&?&?\\?&?&?\end{bmatrix}|\begin{bmatrix}1&0&0\\0&1&0\\0&0&1\end{bmatrix}
行列式|\begin{vmatrix}?&?\\?&?\end{vmatrix}|\begin{vmatrix}a&b\\c&d\end{vmatrix}
列向量|\begin{bmatrix}?\\?\\?\end{bmatrix}|\begin{bmatrix}a\\b\\c\end{bmatrix}
行向量|\begin{bmatrix}?&?&?\end{bmatrix}|\begin{bmatrix}a&b&c\end{bmatrix}
分段函数|\begin{cases}?&?\\?&?\end{cases}|\begin{cases}a\\b\end{cases}
二项式|\binom{?}{?}|\binom{n}{k}
圆括号|\left(?\right)|(x)
方括号|\left[?\right]|[x]
花括号|\left\{?\right\}|\{x\}
绝对值|\left\lvert ?\right\rvert|\lvert x\rvert
范数|\left\lVert ?\right\rVert|\lVert v\rVert
内积|\left\langle ?,?\right\rangle|\langle x,y\rangle
向上取整|\left\lceil ?\right\rceil|\lceil x\rceil
向下取整|\left\lfloor ?\right\rfloor|\lfloor x\rfloor
转置|^{\mathrm{T}}|A^{\mathrm T}
逆矩阵|^{-1}|A^{-1}
点乘|\cdot
叉乘|\times
省略号|\ldots
居中省略|\cdots
竖省略|\vdots
斜省略|\ddots`,
'希腊字母':raw`alpha beta gamma delta epsilon varepsilon zeta eta theta vartheta iota kappa lambda mu nu xi pi rho sigma tau upsilon phi varphi omega`.split(' ').map(x=>x+'|\\'+x).join('\n'),
'更多字母':raw`Gamma Delta Theta Lambda Xi Pi Sigma Upsilon Phi Psi Omega chi psi varsigma varrho varpi varkappa ell hbar aleph Re Im wp partial`.split(' ').map(x=>x+'|\\'+x).join('\n'),
'运算与关系':raw`pm mp times div cdot ast circ oplus otimes leq geq neq approx equiv sim simeq propto ll gg to rightarrow leftarrow Rightarrow Leftrightarrow`.split(' ').map(x=>x+'|\\'+x).join('\n'),
'集合与逻辑':raw`in notin ni subset supset subseteq supseteq emptyset cup cap setminus forall exists neg land lor implies iff therefore because mathbb{R} mathbb{N} mathbb{Z} mathbb{C}`.split(' ').map(x=>x+'|\\'+x).join('\n'),
'函数与标记':raw`正弦|\sin
余弦|\cos
正切|\tan
余切|\cot
反正弦|\arcsin
反余弦|\arccos
反正切|\arctan
自然对数|\ln
对数|\log_{?}|\log_a
指数|e^{?}|e^x
最大值|\max
最小值|\min
向量|\vec{?}|\vec{a}
长向量|\overrightarrow{?}|\overrightarrow{AB}
帽号|\hat{?}|\hat{x}
波浪号|\tilde{?}|\tilde{x}
上划线|\overline{?}|\overline{AB}
下划线|\underline{?}|\underline{AB}
上括号|\overbrace{?}^{?}|\overbrace{a+b}^{n}
下括号|\underbrace{?}_{?}|\underbrace{a+b}_{n}
粗体|\mathbf{?}|\mathbf{A}
正体|\mathrm{?}|\mathrm{abc}
文本|\text{?}|\text{abc}
角度|^{\circ}|30^\circ`
};
const examples={
'求根公式':raw`x=\frac{-b\pm\sqrt{b^2-4ac}}{2a}`,
'高斯积分':raw`\int_{-\infty}^{+\infty}e^{-x^2}\,\mathrm{d}x=\sqrt{\pi}`,
'均方根误差':raw`\mathrm{RMSE}=\sqrt{\frac{1}{n}\sum_{i=1}^{n}(y_i-\hat{y}_i)^2}`,
'矩阵':raw`A=\begin{bmatrix}a_{11}&a_{12}\\a_{21}&a_{22}\end{bmatrix}`,
'分段函数':raw`f(x)=\begin{cases}x^2&x\geq 0\\-x&x<0\end{cases}`
};
function button(parent,label,handler){
 const el=document.createElement('button');el.textContent=label;el.onclick=handler;parent.append(el);return el;
}
function selectTab(name){
 for(const b of $('tabs').children)b.classList.toggle('active',b.textContent===name);
 $('keys').replaceChildren();
 for(const row of palettes[name].split('\n')){
   const [title,code,show]=row.split('|');
   const b=button($('keys'),'',()=>{
    field.focus();
    field.insert(code.replaceAll('?','#?'),{format:'latex',selectionMode:'placeholder',insertionMode:'replaceSelection'});
    sync();
   });
   b.title=title+'   '+code.replaceAll('?','□');b.ariaLabel=title;
   b.onmousedown=e=>e.preventDefault();
   const svg=MathJax.tex2svg(show||code,{display:true}).querySelector('svg');
   b.append(svg);
 }
}
let last='',zoom=100,hotkey=false,busy=false;
const historyList=JSON.parse(localStorage.getItem('recent')||'[]');
function notify(s,kind=''){ $('msg').textContent=s;$('msg').className=kind; }
let targets={},manual=false;
function normal(){
 if(features.editing){notify('正在编辑 '+features.editing.doc+' 的原公式，核对后按 Ctrl + Enter 替换。','ok');return;}
 const id=$('target').value;
 const label=id==='wps'?'WPS 文字':'Word';
 if(id&&targets[id])notify(label+' · '+targets[id]);
 else if(id)notify('未检测到 '+label+' 文档。请切换到目标文档，单击插入位置后返回。');
 else if(targets.wps&&targets.word)notify('Word 和 WPS 文字均已打开，请在左下角选择目标软件。');
 else notify('请打开 Word 或 WPS 文档');
}
function unbox(s){
 s=s.trim();
 for(const [a,b] of [['$$','$$'],['$','$'],['\\[','\\]'],['\\(','\\)']]){
  if(s.startsWith(a)&&s.endsWith(b)&&s.length>=a.length+b.length)return s.slice(a.length,-b.length).trim();
 }
 return s;
}
function track(){ $('hint').hidden=!!tex.value.trim(); localStorage.setItem('draft',tex.value);normal(); }
function sync(){tex.value=field.value;track();}
function loadTex(value){
 tex.value=value;
 field.setValue(unbox(value),{silenceNotifications:true});
 track();
}
function replaceFormula(value){
 field.focus();field.executeCommand('selectAll');
 if(value)field.insert(value,{format:'latex',selectionMode:'after',insertionMode:'replaceAll'});
 else field.executeCommand('deleteBackward');
 sync();
}
field.addEventListener('input',sync);
tex.addEventListener('input',()=>{field.setValue(unbox(tex.value),{silenceNotifications:true});track();});
$('clear').onclick=()=>replaceFormula('');
$('undo').onclick=()=>{field.executeCommand('undo');sync();};
$('redo').onclick=()=>{field.executeCommand('redo');sync();};
function rescale(step){zoom=Math.max(60,Math.min(180,zoom+step));field.style.fontSize=31*zoom/100+'px';$('zoom').textContent=zoom+'%';}
$('minus').onclick=()=>rescale(-10);
$('plus').onclick=()=>rescale(10);
$('pin').onclick=()=>{
 const pin=$('pin').ariaPressed!=='true';$('pin').ariaPressed=String(pin);host.postMessage({action:'pin',pin});
};
$('export').onclick=()=>{$('menu').hidden=!$('menu').hidden;};
document.addEventListener('click',e=>{if(!e.target.closest('#export'))$('menu').hidden=true;});
$('close').onclick=()=>$('popup').close();
function popup(title){
 $('content').replaceChildren();$('title').textContent=title;$('popup').showModal();return $('content');
}
$('history').onclick=()=>{
 const panel=popup('最近使用');
 if(!historyList.length)panel.textContent='复制、导出或插入过的公式会保存在这台电脑上，最多 30 条。';
 historyList.forEach(x=>button(panel,x,()=>{$('popup').close();loadTex(x);}));
 if(historyList.length)button(panel,'清空最近记录',()=>{historyList.length=0;localStorage.removeItem('recent');$('popup').close();});
};
$('help').onclick=()=>{
 const panel=popup('使用帮助');
 for(const text of [
 '迷你模式保持窗口置顶，点“展开”返回。点击符号栏右侧箭头可收起模板。点底部带色点的字号设置输出格式。',
 '① 在 Word 或 WPS 文字里打开可编辑的 DOCX，单击需要放公式的位置，切回轻公式。'+(hotkey?'也可以按 Ctrl + Alt + Q 唤起窗口。':''),
 '② 选择模板，依次填写方框。按 Tab 跳到下一处，用方向键退出分式或上下标。也可以直接在下方粘贴 LaTeX。',
 '③ 在左下角选对软件和字号，确认该软件当前文档后按 Ctrl + Enter。插入的公式可直接在文档中修改。',
 '截图识别　Ctrl + Alt + S 框选屏幕，Esc 取消。也可粘贴或选择图片。在“识别模型”里切换、下载和移除模型。',
 '二次编辑　在文档中选中单个原生公式，点“读取公式”。修改后点“替换原公式”。如需保留原式另行插入，先点“退出替换”。',
 '编号　默认关闭。开启后，在空白段落中插入，序号按成功写入的次数递增。移动或删除公式后可修改下一序号。',
 '论文工具　可引用带书签的编号。旧文档可只选中编号文字，点“标记已有编号”。批量格式只应用于当前文档正文内的原生公式。',
 '演示文稿和表格可用“导出 → 复制高清图片”，然后按 Ctrl + V。图片可回到最近使用中修改并重新生成。导出菜单也能保存 DOCX 或透明 PNG。',
 '编辑器支持常用数学 LaTeX。自定义宏和特殊环境可能无法转换，请核对结果。当前草稿和最近 30 条公式只保存在本机。'
 ]){const p=document.createElement('p');p.textContent=text;panel.append(p);}
};

$('target').onchange=()=>{manual=!!$('target').value;host.postMessage({action:'ready'});normal();};
window.addEventListener('focus',()=>{if(window.initialized&&!busy)host.postMessage({action:'ready'});});
function normalize(latex){
 return latex.replace(/\\(?:bm|boldsymbol)\b/g,'\\mathbf');
}
function convert(latex){
 latex=normalize(latex);
 if(/\\(placeholder|prompt)\b/.test(latex)||/\\(?:frac|sqrt|dfrac|tfrac)\s*\{\s*\}/.test(latex))throw Error('请先填完模板里的空格。');
 const math=MathJax.tex2mml(latex,{display:true});
 const xml=new DOMParser().parseFromString(math,'application/xml');
 const err=xml.querySelector('merror,parsererror');
 if(err)throw Error('请检查 LaTeX。'+(err.getAttribute('data-mjx-error')||err.textContent).slice(0,120));
 return math;
}
async function renderPNG(latex,size,color="black"){
 const svg=MathJax.tex2svg(normalize(latex),{display:true}).querySelector('svg');
 const [, ,w,h]=svg.getAttribute('viewBox').split(/\s+/).map(Number);
 const scale=size*384/72/1000, width=Math.ceil(w*scale), height=Math.ceil(h*scale);
 if(!width||!height||width>16000||height>10000||width*height>12000000)throw Error('图片尺寸超出限制，请缩小字号或拆分公式。');
 svg.setAttribute('width',width);svg.setAttribute('height',height);
 svg.style.color=color;
 const image=new Image();
 const url=URL.createObjectURL(new Blob([new XMLSerializer().serializeToString(svg)],{type:'image/svg+xml'}));
 try{
  image.src=url;await image.decode();
  const canvas=document.createElement('canvas');canvas.width=width+16;canvas.height=height+16;
  const g=canvas.getContext('2d');g.drawImage(image,8,8);
  return canvas.toDataURL('image/png').split(',')[1];
 }finally{URL.revokeObjectURL(url);}
}
function lock(on){busy=on;for(const id of ['insert','copy','png','export','leaveEdit','readDoc'])$(id).disabled=on;features.refresh();}
async function send(action){
 if(busy)return;
 last=unbox(tex.value);
 if(!last)return notify('请先输入公式。','error');
 lock(true);
 try{
  const target=$('target').value;
  const request={action,latex:last,...paperUI.style(),target,expected:targets[target]};
  features.prepare(request);
  if(action!=='copy'){
   notify('正在转换公式…');
   request.math=convert(last);
   if(['png','savepng'].includes(action))request.image=await renderPNG(last,request.size,request.color);
  }
  host.postMessage(request);
 }catch(e){lock(false);notify(e.message,'error');}
}
function fromRibbon(app,cmd){
 if(busy||document.querySelector('dialog[open]'))return notify('请先完成当前操作，再使用功能区。','error');
 if(features.editing&&(features.editing.target!==app||features.editing.doc!==targets[app]||!['open','style','mini'].includes(cmd)))
  return notify('正在替换原公式，请先完成或退出替换。','error');
 manual=true;$('target').value=app;
 features.updateDoc();normal();
 if(cmd==='open'||cmd==='mini'){
  if(document.body.classList.contains('mini')!==(cmd==='mini'))$('mini').click();
  field.focus();return;
 }
 if(cmd==='reference'||cmd==='batch'){
  $('paperBtn').click();
  if(cmd==='batch'&&$('paper').open)$('batchTab').click();
  return;
 }
 const id={read:'readDoc',capture:'snip',number:'numberBtn',style:'styleBtn'}[cmd];
 if(id)$(id).click();
}
host.addEventListener('message',({data})=>{
 if(data.ribbonWake){if(window.initialized)host.postMessage({action:'ready'});return;}
 if(data.models||data.capture||data.snip||data.paper||typeof data.mini==="boolean")return;
 if(typeof data.hotkey==='boolean')hotkey=data.hotkey;
 if(data.targets){
  targets=data;
  if(data.ribbon)return fromRibbon(data.host,data.ribbon);
  if(!manual&&!features.editing)$('target').value=data.word&&!data.wps?'word':data.wps&&!data.word?'wps':'';
  features.updateDoc();
  if(!busy)normal();
  return;
 }
 if(features.result(data))return;
 if(!data.msg){normal();return;}
 lock(false);features.updateDoc();notify(data.msg,data.ok?'ok':'error');
 if(data.ok&&last){
  const i=historyList.indexOf(last);if(i>=0)historyList.splice(i,1);
  historyList.unshift(last);historyList.splice(30);
  localStorage.setItem('recent',JSON.stringify(historyList));
 }
});
for(const id of ['copy','insert','png','savepng','docx'])$(id).onclick=()=>send(id);
window.addEventListener('keydown',e=>{
 if(document.querySelector('dialog[open]'))return;
 if(e.key==='Escape')$('menu').hidden=true;
 if(e.ctrlKey&&e.key==='Enter'){e.preventDefault();e.stopPropagation();send('insert');}
},true);
window.addEventListener('DOMContentLoaded',()=>MathJax.startup.promise.then(()=>{
 for(const name of Object.keys(palettes))button($('tabs'),name,()=>{selectTab(name);paperUI.expand();});
 selectTab('常用');
 for(const [name,code] of Object.entries(examples))button($('samples'),name,()=>replaceFormula(code));
 loadTex(localStorage.getItem('draft')||'');
 host.postMessage({action:'ready'});
 window.initialized=true;
}).catch(e=>notify(e.message,'error')));

