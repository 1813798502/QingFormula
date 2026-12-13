(async()=>{
 try{
  for(let i=0;!window.initialized&&i<150;i++)await new Promise(resolve=>setTimeout(resolve,50));
  if(!window.initialized)throw Error('UI did not initialize');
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
