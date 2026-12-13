'use strict';
// Compare the ink, not the size of the screenshot or its surrounding margin.
const compareFormulas=(()=>{
 const N=48;
 function fingerprint(img){
  const c=document.createElement('canvas');c.width=c.height=N;
  const g=c.getContext('2d',{willReadFrequently:true});
  g.fillStyle='white';g.fillRect(0,0,N,N);
  g.imageSmoothingQuality='high';g.drawImage(img,0,0,N,N);
  const rgba=g.getImageData(0,0,N,N).data,vec=new Float32Array(N*N);
  let energy=0;
  for(let i=0;i<vec.length;i++){
   const v=255-rgba[i*4];vec[i]=v;energy+=v*v;
  }
  return {height:img.height,vec,energy,ratio:img.width/img.height};
 }
 function similarity(a,b){
  const delta=Math.abs(Math.log(a.ratio/b.ratio));
  if(delta>.38)return 0;
  let dot=0;
  for(let i=0;i<a.vec.length;i++)dot+=a.vec[i]*b.vec[i];
  return dot/Math.sqrt(a.energy*b.energy)-delta*.32;
 }
 // Render locally at the same approximate character height as the source.
 async function render(code,em){
  const image=new Image();
  image.src='data:image/png;base64,'+await renderPNG(code,em*72/384);
  await image.decode();
  const c=document.createElement('canvas');c.width=image.width;c.height=image.height;
  const g=c.getContext('2d',{willReadFrequently:true});g.drawImage(image,0,0);
  const p=g.getImageData(0,0,c.width,c.height).data;
  let l=c.width,t=c.height,r=-1,b=-1;
  for(let y=0,i=3;y<c.height;y++)for(let x=0;x<c.width;x++,i+=4){
   if(p[i]<84)continue;
   l=Math.min(l,x);r=Math.max(r,x);t=Math.min(t,y);b=Math.max(b,y);
  }
  if(r<=l||b<=t)return null;
  c.width=r-l+1;c.height=b-t+1;g.drawImage(image,-l,-t);
  return fingerprint(c);
 }
 function variants(code){
  const list=new Set([code]);
  const root=code.match(/^([0-9a-z]?)\\sqrt(?:\[([0-9a-z])\])?(\{[^{}]{1,18}\})$/i);
  if(root){
   const rad='\\sqrt',body=root[3];
   list.add(rad+body);
   for(const i of new Set([root[1],root[2],'n','3','4','2','m','5'])){
    if(i)list.add(rad+'['+i+']'+body);
   }
   if(!root[1]&&root[2])list.add(root[2]+rad+body);
  }
  const power=code.match(/^([a-zA-Z])[_^]\{?([a-z0-9])\}?$/i);
  if(power)for(const op of ['^','_'])list.add(power[1]+op+'{'+power[2]+'}');
  return [...list];
 }
 return async (img,raw)=>{
  const code=raw.replace(/\\root\{?([a-z0-9])\}?\\of\s*(?=\{)/gi,'\\sqrt[$1]');
  if(!img||img.height>135||img.width>650)return [code];
  const candidates=variants(code);
  if(candidates.length<2)return [code];
  const input=fingerprint(img),scores=[];
  for(const candidate of candidates){
   const sample=await render(candidate,64);
   if(!sample)continue;
   let score=similarity(input,sample);
   const em=64*img.height/sample.height;
   if(img.height<50){
    for(const size of [em*.96,em,em*1.04]){
     const ref=await render(candidate,size);
     if(ref)score=Math.max(score,similarity(input,ref));
    }
   }
   scores.push({code:candidate,score});
  }
  scores.sort((a,b)=>b.score-a.score);
  const model=scores.find(x=>x.code===code),best=scores[0];
  if(!model||!best)return [code];
  // Keep the network result when different fonts make comparison unreliable.
  const first=best.score>.79&&best.score>model.score+.009?best.code:code;
  if(best.score>.86&&best.score-(scores[1]?.score??0)>.15&&first===code)return [code];
  return [...new Set([first,code,...scores.map(x=>x.code)])].slice(0,6);
 };
})();
