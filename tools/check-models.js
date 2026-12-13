async function checkModels(download){
 const log=text=>host.postMessage({action:'log',text});
 const wait=async(f,seconds=100)=>{for(let i=0;i<seconds*10;i++){
  if(f())return;
  if($('modelMsg').className==='bad')throw Error($('modelMsg').textContent);
  await new Promise(r=>setTimeout(r,100));
 }throw Error('timeout '+$('modelMsg').textContent+' '+$('ocrStatus').textContent);};
 const click=(i,label)=>{
  const b=[...$('modelRows').children[i].querySelectorAll('button')].find(b=>b.textContent===label);
  if(!b||b.disabled)throw Error('button unavailable '+label+' '+$('modelRows').innerText);
  b.click();
 };
 $('modelsBtn').click();await wait(()=>$('modelRows').children.length===2);
 if(download){
  for(const i of [1,0]){
   if($('modelRows').children[i].innerText.includes('移除')){
    click(i,'移除');click(i,'确认移除');await wait(()=>!$('modelRows').children[i].innerText.includes('移除'));
   }
  }
  await wait(()=>!features.current);
  log('removed, no model active');
 }
 for(const [i,id] of [[0,'lite'],[1,'full']]){
  if(download){
   if(id==='full'){
    $('modelSource').value='custom';$('modelSource').onchange();
    $('customUrl').value='https://hf-mirror.com/breezedeus/pix2text-mfr/resolve/bea257edb2653f2ae413b084f2ac0e8299d08df0';
   }
   click(i,'下载并启用');
  }else if(features.current!==id)click(i,'启用');
  await wait(()=>features.current===id&&$('transfer').hidden&&!$('modelRows').children[i].querySelector('button').disabled,220);
  log(id+' active');
  $('models').close();
  for(const sample of ['\\sqrt[n]{x}','\\frac{a+b}{c}',examples['求根公式']]){
   const base=await renderPNG(sample,12);
   const dt=new DataTransfer();dt.items.add(new File([Uint8Array.from(atob(base),x=>x.charCodeAt(0))],'shot.png',{type:'image/png'}));
   document.dispatchEvent(new ClipboardEvent('paste',{clipboardData:dt,bubbles:true,cancelable:true}));
   await wait(()=>!$('ocrResult').hidden||$('ocrStatus').className==='warn');
   if($('ocrUse').disabled||!$('ocrTex').value)throw Error($('ocrStatus').textContent);
   log(id+' result '+$('ocrTex').value);$('ocrUse').click();await new Promise(r=>setTimeout(r,100));
  }
  $('modelsBtn').click();
 }
 click(0,'启用');await wait(()=>features.current==='lite');log('switch back OK');$('models').close();
}
