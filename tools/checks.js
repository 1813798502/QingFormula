(async()=>{
 try{
  for(let i=0;!window.initialized&&i<150;i++)await new Promise(resolve=>setTimeout(resolve,50));
  if(!window.initialized)throw Error('UI did not initialize');
  // Verify real button routing without reading a document or starting a capture.
  const assert=(ok,msg)=>{if(!ok)throw Error('Ribbon: '+msg);};
  const savedTargets=targets, savedManual=manual, savedApp=$('target').value;
  targets={word:'sample.docx',wps:'sample.wps'};
  for(const app of ['word','wps']){
    fromRibbon(app,'open');
    assert($('target').value===app,'target '+app);
    fromRibbon(app,'number');assert($('numbers').open,'numbers');
    fromRibbon(app==='word'?'wps':'word','style');
    assert($('target').value===app&&!$('format').open,'modal protection');
    $('numbers').close();
    fromRibbon(app,'style');assert($('format').open,'style');$('format').close();
    for(const [cmd,id] of Object.entries({read:'readDoc',capture:'snip',mini:'mini',reference:'paperBtn',batch:'paperBtn'})){
      const button=$(id), original=button.onclick;
      let clicks=0;
      button.onclick=()=>{clicks++;if(id==='paperBtn'){$('paper').showModal();$('refTab').click();}};
      try{
        fromRibbon(app,cmd);assert(clicks===1,cmd);
        if(id==='paperBtn'){
          assert($('batchPane').hidden===(cmd==='reference'),cmd+' tab');$('paper').close();
        }
      }finally{button.onclick=original;}
    }
  }
  targets=savedTargets;manual=savedManual;$('target').value=savedApp;features.updateDoc();
  host.postMessage({action:'log',text:'PASS ribbon 8 routes x 2 hosts and modal protection'});
  if(typeof checkModels==='function')await checkModels(false);
  const templates=[];
  for(const name of Object.keys(palettes)){
    selectTab(name);
    for(const b of $('keys').children){
      replaceFormula('');b.click();
      templates.push(convert(tex.value.replace(/\\placeholder\{\}/g,'{x}')));
    }
  }
  selectTab('常用');
  const maths=[];
  for(const b of document.querySelectorAll('#samples button')){
    b.click();maths.push(convert(tex.value));
  }
  const image=await renderPNG(examples['均方根误差'],12);
  host.postMessage({action:'verify',templates,examples:maths,image});
 }catch(e){window.chrome.webview.postMessage({action:'verify',error:String(e.stack||e)})}
})();
