'use strict';
(()=>{
 const dlg=$('recognition'),canvas=$('ocrCanvas'),box=$('ocrBox'),status=$('ocrStatus');
 const ctx=canvas.getContext('2d',{willReadFrequently:true});
 const use=$('ocrUse'),source=$('ocrTex'),result=$('ocrResult'),view=$('ocrView');
 let worker=null,working=false,timeout,selection=null,pressed=null,loadId=0,warning=false;
 function say(s,k=''){status.className=k;status.textContent=s;}
 function open(){
  if(busy)return;
  if(!dlg.open){dlg.showModal();dlg.scrollTop=0;}
  $('ocrNote').textContent=tex.value.trim()?'确认后将替换编辑区当前公式。':'图片仅在本机处理。';
 }
 function stop(){
  clearTimeout(timeout);
  if(working&&worker){worker.terminate();worker=null;}
  working=false;
  $('ocrRetry').disabled=false;
 }
 let request=0,original=null;
 const options=$('ocrOptions');
 function invalidate(){
  request++;stop();use.disabled=true;result.hidden=true;source.value='';view.replaceChildren();
  options.replaceChildren();options.hidden=true;original=null;
 }
 function showChoices(choices){
  if(choices.length<2)return;
  options.hidden=false;options.append('点选公式');
  for(const code of choices){
   const b=document.createElement('button');b.title=code;b.setAttribute('aria-label',code);
   b.append(MathJax.tex2svg(code,{display:true}).querySelector('svg'));
   b.onclick=()=>{source.value=code;source.dispatchEvent(new Event('input'));};
   b.setAttribute('aria-pressed',String(source.value===code));options.append(b);
  }
 }
 function preview(){
  const code=unbox(source.value);
  view.replaceChildren();use.disabled=true;
  if(!code){say('请输入或重新识别公式。','warn');return;}
  try{
   const math=convert(code);
   const node=MathJax.tex2svg(normalize(code),{display:true}).querySelector('svg');
   if(!node||!math)throw Error('公式不完整');
   view.append(node);use.disabled=false;
   say(warning?'部分符号可能有误，请核对数字、括号和上下标。':'请核对识别结果。',warning?'warn':'');
  }catch(e){say(String(e.message).slice(0,135),'warn');view.textContent='请修改下方 LaTeX 后再确认';}
 }
 function loadWorker(){
  if(worker)return worker;
  const w=new Worker('ocr/worker.js?model='+features.current);
  w.onmessage=async({data})=>{
   if(w!==worker||!working)return;
   if(data.stage){say(data.stage,'busy');return;}
   clearTimeout(timeout);working=false;$('ocrRetry').disabled=false;
   if(data.error){
    w.terminate();worker=null;
    say('识别未完成。'+data.error.slice(0,180),'warn');return;
   }
   const current=request;
   let choices=[data.latex];
   try{choices=await compareFormulas(original,data.latex);}catch(err){console.warn('候选校对不可用',err);}
   if(current!==request||!dlg.open)return;
   source.value=choices[0];warning=data.uncertain||choices.length>1;result.hidden=false;preview();
   showChoices(choices);
   if(choices.length>1&&!use.disabled)say('小字或上下标容易混淆，请对照原图选择正确的公式。','warn');
  };
  w.onerror=e=>{
   if(w!==worker)return;
   stop();worker=null;
   say('无法加载离线识别模块，请完整解压 ui/ocr 文件夹。'+(e.message||''),'warn');
  };
  worker=w;return w;
 }
 // Trim the neutral background and exclude saturated selection handles in WPS.
 function preprocess(){
  const r=selection||{x:0,y:0,w:canvas.width,h:canvas.height};
  const {width:w,height:h,data:p}=ctx.getImageData(r.x,r.y,r.w,r.h);
  if(w*h>6000000)throw Error('请在原图上拖动框选一个公式。');
  // Estimate the paper and ink independently, including dimmed UI and dark mode.
  const bins=new Uint32Array(256);
  for(let i=0;i<p.length;i+=4)bins[(p[i]*77+p[i+1]*150+p[i+2]*29)>>8]++;
  function quantile(n){let i=0;while(i<255&&(n-=bins[i])>0)i++;return i;}
  const median=quantile(w*h*.5),dark=median<125;
  const paper=dark?255-median:median;
  const tail=Math.min(10,Math.max(2,w*h*.002));
  const ink=dark?255-quantile(w*h-tail):quantile(tail);
  if(paper-ink<20)throw Error('图片对比度太低，请换一张清晰截图。');
  let neutralCount=0,inkCount=0;
  const pixels=new Uint8Array(w*h);
  for(let i=0;i<w*h;i++){
   const red=p[i*4],green=p[i*4+1],blue=p[i*4+2];
   const light=(red*77+green*150+blue*29)>>8;
   const value=Math.round(Math.max(0,Math.min(255,255*((dark?255-light:light)-ink)/(paper-ink))));
   pixels[i]=value;
   if(value<165){
    inkCount++;
    if(Math.max(red,green,blue)-Math.min(red,green,blue)<60)neutralCount++;
   }
  }
  const filter=neutralCount>18&&neutralCount<inkCount*.94;
  let left=w,top=h,right=-1,bottom=-1,count=0;
  for(let y=0,i=0;y<h;y++)for(let x=0;x<w;x++,i++){
   if(filter&&Math.max(p[i*4],p[i*4+1],p[i*4+2])-Math.min(p[i*4],p[i*4+1],p[i*4+2])>88)pixels[i]=255;
   if(pixels[i]<(filter?97:172)){
    left=Math.min(left,x);right=Math.max(right,x);top=Math.min(top,y);bottom=Math.max(bottom,y);count++;
   }
  }
  if(count<12||right-left<2||bottom-top<4)throw Error('没有找到清晰的公式。请换图或重新框选。');
  const cw=right-left+1,ch=bottom-top+1;
  const crop=document.createElement('canvas');
  crop.width=cw;crop.height=ch;
  const c=crop.getContext('2d'),rgba=c.createImageData(cw,ch);
  for(let y=0,i=0;y<ch;y++)for(let x=0;x<cw;x++,i+=4){
   const v=pixels[(y+top)*w+x+left];
   rgba.data[i]=rgba.data[i+1]=rgba.data[i+2]=v>232?255:v;
   rgba.data[i+3]=255;
  }
  c.putImageData(rgba,0,0);
  original=crop;
  const resized=document.createElement('canvas');resized.width=resized.height=384;
  const d=resized.getContext('2d',{willReadFrequently:true});
  d.fillStyle='#fff';d.fillRect(0,0,384,384);
  d.imageSmoothingEnabled=true;d.imageSmoothingQuality='high';
  const pad=Math.min(24,Math.max(2,Math.round(ch*.09)));
  const px=384*pad/(cw+2*pad),py=384*pad/(ch+2*pad);
  d.drawImage(crop,px,py,384-2*px,384-2*py);
  const gray=new Uint8Array(384*384),out=d.getImageData(0,0,384,384).data;
  for(let i=0;i<gray.length;i++)gray[i]=out[4*i];
  return gray;
 }
 function detect(){
  invalidate();
  try{
   if(!features.current)throw Error('请点上方“安装模型”，下载并启用后再点“重新识别”。');
   const gray=preprocess();
   say(worker?'正在识别…':'正在加载本机公式识别模型…','busy');
   working=true;$('ocrRetry').disabled=true;
   loadWorker().postMessage({gray},[gray.buffer]);
   timeout=setTimeout(()=>{stop();say('识别超时，请缩小范围再试。','warn');},features.current==='full'?180000:60000);
  }catch(e){stop();say(e.message,'warn');}
 }
 async function accept(file){
  if(!file||busy||document.querySelector('dialog[open]:not(#recognition)'))return;
  open();invalidate();const id=++loadId;
  if(!/^image\/(png|bmp|jpeg|webp)$/i.test(file.type)||file.size>22*1024*1024){
   say('请选择 22 MB 以内的 PNG、JPG、BMP 或 WebP 图片。','warn');return;
  }
  try{
   const bitmap=await createImageBitmap(file);
   if(id!==loadId||!dlg.open){bitmap.close();return;}
   const factor=Math.min(1,3400/bitmap.width,2400/bitmap.height);
   canvas.width=Math.max(1,Math.round(bitmap.width*factor));
   canvas.height=Math.max(1,Math.round(bitmap.height*factor));
   ctx.fillStyle='white';ctx.fillRect(0,0,canvas.width,canvas.height);
   ctx.drawImage(bitmap,0,0,canvas.width,canvas.height);bitmap.close();
   selection=pressed=null;box.hidden=true;
   $('ocrPhoto').hidden=$('ocrBar').hidden=false;$('ocrEmpty').hidden=true;
   const small=canvas.width<=190&&canvas.height<=80;
   $('ocrPhoto').classList.toggle('small',small);
   canvas.style.setProperty('--preview-width',Math.round(canvas.width*Math.min(3,135/canvas.height))+'px');
   if(canvas.width*canvas.height>700000||(canvas.height>360&&canvas.height>canvas.width*1.4)){
    say('图片较大，请在原图上拖动框选单个公式。','warn');return;
   }
   detect();
  }catch(e){if(id===loadId)say('图片读取失败，请换一张截图。','warn');}
 }
 function point(e){
  const rect=canvas.getBoundingClientRect();
  return {x:Math.round(canvas.width*Math.max(0,Math.min(1,(e.clientX-rect.x)/rect.width))),
          y:Math.round(canvas.height*Math.max(0,Math.min(1,(e.clientY-rect.y)/rect.height)))};
 }
 function drag(p){
  const x=Math.min(pressed.x,p.x),y=Math.min(pressed.y,p.y),w=Math.abs(pressed.x-p.x),h=Math.abs(pressed.y-p.y);
  box.hidden=false;
  Object.assign(box.style,{left:x*100/canvas.width+'%',top:y*100/canvas.height+'%',width:w*100/canvas.width+'%',height:h*100/canvas.height+'%'});
  return {x,y,w,h};
 }
 canvas.onpointerdown=e=>{if(e.button!==0)return;canvas.setPointerCapture(e.pointerId);pressed=point(e);};
 canvas.onpointermove=e=>{if(pressed)drag(point(e));};
 canvas.onpointerup=e=>{
  if(!pressed)return;
  const r=drag(point(e));pressed=null;
  if(r.w<6||r.h<6){box.hidden=true;selection=null;invalidate();say('请按住鼠标左键拖动框选公式，或点“整张图”。');return;}
  selection=r;detect();
 };
 canvas.onpointercancel=()=>{pressed=null;box.hidden=true;selection=null;invalidate();say('请重新框选。');};
 $('ocrReset').onclick=()=>{selection=null;box.hidden=true;detect();};
 $('ocrRetry').onclick=detect;
 $('readImage').onclick=open;
 window.addEventListener('modelchange',()=>{
  if(worker){worker.terminate();worker=null;const cancelled=working;stop();if(cancelled)say('模型已切换，请重新识别。');}
 });
 function capture(){
  if(busy||document.querySelector('dialog[open]:not(#recognition)'))return;
  if(!features.current){$('modelsBtn').click();return;}
  host.postMessage({action:'capture'});
 }
 $('snip').onclick=capture;
 host.addEventListener('message',({data})=>{
  if(data.targets){
   $('snip').textContent=data.snipKey?'框选屏幕 · Ctrl + Alt + S':'框选屏幕';
   $('snipTip').textContent=data.snipKey?'按 Ctrl + Alt + S 直接框选，或按 Ctrl + V 粘贴':'快捷键被占用，请点上方“框选屏幕”或按 Ctrl + V 粘贴';
  }
  if(data.snip)capture();
  if(!data.capture)return;
  if(data.error){open();say(data.error,'warn');return;}
  if(data.image)accept(new File([Uint8Array.from(atob(data.image),c=>c.charCodeAt(0))],'snip.png',{type:'image/png'}));
 });
 $('ocrClose').onclick=$('ocrCancel').onclick=()=>dlg.close();
 $('pickFirst').onclick=$('ocrFile').onclick=()=>$('ocrInput').click();
 $('ocrInput').onchange=e=>{accept(e.target.files[0]);e.target.value='';};
 source.oninput=()=>{
  for(const b of options.querySelectorAll('button'))b.setAttribute('aria-pressed',String(source.value===b.title));
  warning=false;preview();
 };
 use.onclick=()=>{
  if(use.disabled)return;
  const value=unbox(source.value);dlg.close();loadTex(value);field.focus();
  notify('已放入编辑区，请核对目标文档。按 Ctrl + Enter 插入。','ok');
 };
 dlg.addEventListener('close',()=>{
  loadId++;invalidate();canvas.width=canvas.height=1;
  $('ocrEmpty').hidden=false;$('ocrBar').hidden=$('ocrPhoto').hidden=true;
  say('推荐白底、清晰的印刷公式。整页或多行内容请先框选。');
 });
 window.addEventListener('paste',e=>{
  if(document.querySelector('dialog[open]:not(#recognition)')||busy)return;
  const file=Array.from(e.clipboardData?.files||[]).find(f=>f.type.startsWith('image/'));
  if(file){e.preventDefault();e.stopImmediatePropagation();accept(file);}
 },true);
 window.addEventListener('dragover',e=>{if(e.dataTransfer.types.includes('Files')){e.preventDefault();$('ocrArea').classList.add('over');}});
 window.addEventListener('dragleave',()=> $('ocrArea').classList.remove('over'));
 window.addEventListener('drop',e=>{
  if(!e.dataTransfer.files.length)return;
  e.preventDefault();e.stopImmediatePropagation();$('ocrArea').classList.remove('over');accept(e.dataTransfer.files[0]);
 },true);
})();
