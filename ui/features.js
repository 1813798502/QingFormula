'use strict';
const features=(()=>{
 const pref=(key,fallback)=>{try{return JSON.parse(localStorage.getItem(key))??fallback;}catch{return fallback;}};
 const styles=['（{序}）','({序})','[{序}]','式（{序}）','（{章}-{序}）','({章}.{序})','[{章}-{序}]','式 {章}.{序}','自定义'];
 const defaults={on:false,chapter:1,next:1,style:0,pattern:'式（{章}-{序}）'};
 let editing=null,pending=null,docKey='',settings={...defaults};
 const names={lite:'轻量',full:'高精度'};
 const title=id=>names[id]||'未安装';
 let state=null,jobTimer,testing='',current=localStorage.getItem('ocrModel')||'lite',confirmRemove='';
 for(const b of document.querySelectorAll('[data-close]'))b.onclick=()=>b.closest('dialog').close();
 function pattern(s){return s.style===styles.length-1?s.pattern:styles[s.style];}
 function label(s){return pattern(s).replaceAll('{序}',s.next).replaceAll('{章}',s.chapter);}
 function refresh(){
  const b=$('numberBtn');
  b.textContent=editing?'保留编号':settings.on?'编号 '+label(settings):'编号 · 关';
  b.title=editing?'替换时保留原编号':b.textContent;
  b.disabled=!!editing||busy;b.setAttribute('aria-pressed',String(settings.on&&!editing));
  $('insert').lastChild.textContent=editing?'替换原公式':'插入公式';
  $('readDoc').hidden=!!editing;$('leaveEdit').hidden=!editing;
  $('target').disabled=!!editing||busy;
 }
 function updateDoc(){
  if(editing||busy)return;
  const id=$('target').value;
  const key='numbers:'+((targets[id]&&id+'|'+targets[id])||'export');
  if(key!==docKey){docKey=key;settings=pref(key,{...defaults});}
  refresh();
 }
 function values(){return {on:$('numOn').checked,style:+$('numStyle').value,chapter:+$('numChapter').value,next:+$('numNext').value,pattern:$('numPattern').value.trim()};}
 function preview(){
  const v=values();
  $('numFields').disabled=!v.on;
  $('numPatternRow').hidden=$('numTip').hidden=v.style!==styles.length-1;
  $('chapterRow').hidden=!pattern(v).includes('{章}');
  $('numPreview').textContent=v.on?label(v):'';
 }
 styles.forEach((p,i)=>$('numStyle').add(new Option(p.replace('{章}','2').replace('{序}','1'),i)));
 $('numberBtn').onclick=()=>{
  updateDoc();
  $('numOn').checked=settings.on;
  for(const f of ['Style','Chapter','Next','Pattern'])$('num'+f).value=settings[f.toLowerCase()];
  preview();$('numbers').showModal();
 };
 $('numbers').oninput=preview;
 $('numChapter').onchange=()=>{if(+$('numChapter').value!==settings.chapter)$('numNext').value=1;preview();};
 $('saveNumber').onclick=()=>{
  const s=values();
  if(s.on){
   for(const k of ['numNext','numChapter'])if(!$(k).value||!$(k).checkValidity()){$(k).required=true;$(k).reportValidity();return;}
   if(!pattern(s).includes('{序}')||label(s).match(/[{}]/)||label(s).length>40){
    $('numPattern').setCustomValidity('请包含 {序}，仅支持 {章} 和 {序}，总长不超过 40 个字符。');$('numPattern').reportValidity();return;
   }
  }
  settings=s.on?s:{...settings,on:false};localStorage.setItem(docKey,JSON.stringify(settings));
  $('numbers').close();refresh();
 };
 $('numPattern').oninput=()=>$('numPattern').setCustomValidity('');
 $('readDoc').onclick=()=>{
  const target=$('target').value,expected=targets[target];
  if(!expected)return notify('请先选择 Word 或 WPS，并在目标文档中选中一个原生公式。','error');
  lock(true);host.postMessage({action:'read',target,expected});
 };
 $('leaveEdit').onclick=()=>{editing=null;updateDoc();normal();};
 function prepare(r){
  pending=null;
  if(r.action==='insert'&&editing){
   if(r.expected!==editing.doc||r.target!==editing.target)throw Error('已切换文档，请返回原文档或退出替换。');
   r.action='replace';
  }else if(!editing&&settings.on&&['docx','insert'].includes(r.action)){
   if(settings.next>999999)throw Error('请重新设置起始编号。');
   r.number=label(settings);pending=docKey;
  }
 }
 function result(data){
  if(data.read){
   lock(false);
   try{
    convert(data.read);
    if(tex.value.trim()&&tex.value!==data.read&&!confirm('读取文档公式将覆盖当前编辑区，是否继续？'))return;
    editing={doc:data.doc,target:data.target};
    loadTex(data.read);refresh();
   }catch(e){editing=null;notify('此公式暂时无法还原。'+e.message,'error');}
   return true;
  }
  if(data.replaced)editing=null;
  if(data.numbered&&pending){settings.next++;localStorage.setItem(pending,JSON.stringify(settings));}
  pending=null;
  return false;
 }
 function message(text,error=false){$('modelMsg').textContent=text;$('modelMsg').className=error?'bad':'';}
 const mb=n=>(n/1000000).toFixed(1)+' MB';
 function modelLabel(){
  $('ocrModel').textContent=current?'本机离线 · '+title(current):'请安装模型';
  $('modelsBtn').title=current?'当前模型 · '+title(current):'未安装模型';
 }
 function render(){
  if(!state)return;
  const container=$('modelRows');container.replaceChildren();
  $('links').replaceChildren();
  const disabled=!!(state.job||testing);
  for(const id of ['lite','full']){
   const info=state[id],row=document.createElement('section'),desc=document.createElement('div');
   const active=current===id&&info.ready;
   row.className='modelRow'+(active?' activeModel':'');
   const label=document.createElement('b');label.textContent=names[id]+(id==='lite'?' · INT8':' · FP32')+(active?'　使用中':'');
   const hint=document.createElement('small');
   hint.textContent=mb(info.total)+' · '+(id==='lite'?'识别更快，适合日常使用':'原始浮点精度，速度较慢')+(info.ready?' · 已安装':info.size?' · 不完整':'');
   desc.append(label,hint);row.append(desc);
   const action=button(row,info.ready&&!active?'启用':info.ready?'校验修复':$('modelSource').value==='local'?'导入并启用':info.size?'继续下载':'下载并启用',()=>{
    if(info.ready&&!active){activate(id);return;}
    const source=$('modelSource').value;
    const url=$('customUrl').value.trim();
    if(source==='custom'&&!/^https:\/\/[^\s?#@]+$/i.test(url))return message('请填写对应的 HTTPS 模型目录地址。',true);
    message('准备下载并校验…');confirmRemove='';
    host.postMessage({action:'modelInstall',model:id,source:source==='custom'?url:source});
   });
   action.disabled=disabled;
   if(!active)action.className='primary';
   if(info.size)button(row,confirmRemove===id?'确认移除':'移除',()=>{
    if(confirmRemove!==id){confirmRemove=id;message('再次点击确认移除 '+names[id]+' 模型。以后可重新下载。');render();return;}
    confirmRemove='';host.postMessage({action:'modelRemove',model:id});
   }).disabled=disabled;
   container.append(row);
   const link=document.createElement('p');
   link.textContent=names[id]+' · https://huggingface.co/'+info.repo+'\n'+(id==='full'?'encoder_model.onnx、decoder_model.onnx':'encoder_model_quantized.onnx、decoder_model_quantized.onnx、decoder_with_past_model_quantized.onnx');
   $('links').append(link);
  }
  $('modelSource').disabled=$('customUrl').disabled=disabled;
  $('transfer').hidden=!state.job;
  if(state.job){
   const {id,bytes,total}=state.job;
   $('meter').max=total;$('meter').value=bytes;
   message('正在下载并校验'+names[id]+'模型　'+mb(bytes)+' / '+mb(total));
  }
  modelLabel();
 }
 function activate(id){
  if(testing)return;
  testing=id;render();message('正在加载并检查'+title(id)+'模型…');
  const w=new Worker('ocr/worker.js?model='+id);
  const timer=setTimeout(()=>finish(false),90000);
  function finish(ok){
   clearTimeout(timer);w.terminate();testing='';
   if(ok){
    current=id;localStorage.setItem('ocrModel',id);
    window.dispatchEvent(new Event('modelchange'));
    message('已启用'+title(id)+'模型，之后可离线识别。');
   }else message('模型未能加载，请移除后重新下载。',true);
   render();
  }
  w.onerror=()=>finish(false);
  w.onmessage=e=>finish(!!e.data.ready);
  w.postMessage({init:true});
 }
 function models(data){
  clearTimeout(jobTimer);
  if(data.lite)state=data;
  if(data.error)message(data.error,true);
  if(!state)return;
  if(!state[current]?.ready){
   current=['lite','full'].find(k=>state[k].ready&&k!==data.installed&&k!==testing&&k!==state.job?.id)||'';
   localStorage.setItem('ocrModel',current);
   window.dispatchEvent(new Event('modelchange'));
  }
  if(data.removed)message('已移除'+title(data.removed)+'模型。'+(current?'当前使用'+title(current)+'模型。':'请先安装一个模型。'));
  render();
  if(data.job)jobTimer=setTimeout(()=>host.postMessage({action:'modelList'}),450);
  else if(data.installed)activate(data.installed);
 }
 $('cancelJob').onclick=()=>host.postMessage({action:'modelCancel'});
 $('modelSource').onchange=()=>{
  $('customRow').hidden=$('modelSource').value!=='custom';
  $('localTip').hidden=$('modelSource').value!=='local';render();
 };
 $('modelsBtn').onclick=$('ocrModel').onclick=()=>{
  confirmRemove='';if(!testing)message('模型保存在程序目录 ui/ocr 内。请将程序解压至可写位置。');
  render();$('models').showModal();host.postMessage({action:'modelList'});
 };
 host.addEventListener('message',({data})=>{if(data.models)models(data);});
 host.postMessage({action:'modelList'});modelLabel();
 return {prepare,result,updateDoc,refresh,get editing(){return editing;},get current(){return current;}};
})();
