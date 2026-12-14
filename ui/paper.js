'use strict';
const paperUI=(()=>{
 const body=document.body;
 function fold(value){
  $('keys').hidden=value;
  $('fold').setAttribute('aria-expanded',String(!value));
  $('fold').title=value?'展开符号栏':'收起符号栏';
  localStorage.setItem('folded',String(value));
 }
 fold(localStorage.getItem('folded')==='true');
 $('fold').onclick=()=>fold(!$('keys').hidden);
 const setMini=enabled=>host.postMessage({action:'mini',enabled,pin:$('pin').ariaPressed==='true'});
 $('mini').onclick=()=>setMini(!body.classList.contains('mini'));
 // Return temporarily to the normal window for dialogs that need room for comparison.
 let resume=false;
 const watch=new MutationObserver(()=>{
  const dialog=document.querySelector('dialog[open]');
  if(dialog&&body.classList.contains('mini')&&!resume){resume=true;setMini(false);}
  if(!dialog&&resume){resume=false;setMini(true);}
 });
 for(const d of document.querySelectorAll('dialog'))watch.observe(d,{attributes:true,attributeFilter:['open']});
 const defaults={font:'Cambria Math',size:12,color:'#000000'};
 let style={...defaults,size:+localStorage.getItem('size')||12};
 try{style={...style,...JSON.parse(localStorage.getItem('formulaStyle'))};}catch{}
 function paint(el,s){
  el.textContent='x² + y² = z²';
  el.style.fontFamily='"'+s.font.replace(/["\\]/g,'')+'",serif';
  el.style.color=s.color;el.style.fontSize=Math.max(12,Math.min(46,s.size*1.8))+'px';
 }
 function showStyle(){
  $('inkDot').style.background=style.color;$('styleLabel').textContent=style.size+' pt';
  $('styleBtn').title=style.font+' · '+style.color.toUpperCase();
  field.style.color=style.color;
  $('batchStyle').textContent=style.font+' · '+style.size+' pt · '+style.color.toUpperCase();
  paint($('batchPreview'),style);
 }
 function draft(){return {font:$('font').value.trim(),size:$('size').valueAsNumber||12,color:$('ink').value};}
 function preview(){
  const s=draft();
  paint($('stylePreview'),s);
  for(const b of $('swatches').children)b.setAttribute('aria-pressed',String(b.title===s.color));
 }
 function setDraft(s){
  $('font').value=s.font;$('size').value=s.size;$('ink').value=s.color;preview();
 }
 for(const color of ['#000000','#294a99','#007866','#c73634','#7242ad']){
  const b=button($('swatches'),'',()=>{$('ink').value=color;preview();});
  b.style.background=color;b.title=color;b.setAttribute('aria-label',color);
 }
 $('format').oninput=preview;
 $('resetStyle').onclick=()=>setDraft(defaults);
 $('styleBtn').onclick=$('editStyle').onclick=()=>{setDraft(style);$('format').showModal();};
 $('saveStyle').onclick=()=>{
  $('font').value=$('font').value.trim();
  if(!$('size').reportValidity()||!$('font').reportValidity())return;
  style=draft();localStorage.setItem('formulaStyle',JSON.stringify(style));showStyle();$('format').close();
 };
 showStyle();
 let context=null,review=null,pending=false;
 function enabled(){
  const off=pending||!review||review.readOnly;
  $('applyBatch').disabled=off||!review.count;
  $('markRef').disabled=off;
  $('updateRefs').disabled=$('addRef').disabled=$('refList').disabled=off||!review.entries.length;
  $('paper').querySelector('[data-close]').disabled=pending;
 }
 function sendPaper(op,extra={}){
  if(pending)return;
  pending=true;enabled();
  $('paperStatus').textContent=op==='inspect'?'正在检查文档…':'正在处理，请稍候…';
  host.postMessage({action:'paper',op,...context,...extra});
 }
 function tab(batch){
  $('refPane').hidden=batch;$('batchPane').hidden=!batch;
  $('refTab').setAttribute('aria-pressed',String(!batch));
  $('batchTab').setAttribute('aria-pressed',String(batch));
 }
 $('refTab').onclick=()=>tab(false);$('batchTab').onclick=()=>tab(true);
 $('paper').oncancel=e=>{if(pending)e.preventDefault();};
 $('paperBtn').onclick=()=>{
  const target=$('target').value;
  if(busy||!targets[target])return notify('请打开文档并在左下角选择目标软件。','error');
  context={target,expected:targets[target]};review=null;
  $('paperDoc').textContent=context.expected;
  $('refList').replaceChildren();$('refInfo').textContent='';$('applyBatch').textContent='统一格式';
  tab(false);$('paper').showModal();sendPaper('inspect');
 };
 $('updateRefs').onclick=()=>sendPaper('update');
 $('markRef').onclick=()=>sendPaper('mark');
 $('addRef').onclick=()=>{
  const r=review.entries[$('refList').selectedIndex];
  if(r)sendPaper('cite',{key:r.key,label:r.label});
 };
 $('applyBatch').onclick=()=>{
  if(!review||!review.count||pending)return;
  if(confirm('将“'+review.name+'”正文中的 '+review.count+' 个原生公式统一为 '+$('batchStyle').textContent+'。确认应用？'))sendPaper('batch',{...style,count:review.count});
 };
 host.addEventListener('message',({data})=>{
  if(typeof data.mini==='boolean'){
   body.classList.toggle('mini',data.mini);
   $('mini').setAttribute('aria-pressed',String(data.mini));
   $('mini').querySelector('span').textContent=data.mini?'展开':'迷你';
  }
  if(!data.paper)return;
  pending=false;
  if(data.done){$('paper').close();notify(data.done,'ok');return;}
  if(data.error){review=null;enabled();$('paperStatus').textContent=data.error+' 请关闭后重试。';return;}
  review=data;
  $('paperDoc').textContent=data.name+'　·　'+data.count+' 个原生公式';
  $('applyBatch').textContent='统一 '+data.count+' 个公式';
  $('paperStatus').textContent=data.readOnly?'当前文档为只读。':'';
  for(const [i,r] of data.entries.entries())$('refList').add(new Option(r.label+'　·　第 '+(i+1)+' 个编号',r.key));
  $('refInfo').textContent=data.entries.length?'引用将插入正文光标处。编号变化后，点“更新引用”刷新。':'请先开启编号插入公式，或在文档中选中已有编号，点“标记已有编号”。';
  enabled();
 });
 return {style:()=>({...style}),expand:()=>fold(false)};
})();
