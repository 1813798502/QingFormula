'use strict';
// Only use verified files from the local model directory.
const full=new URL(self.location.href).searchParams.get('model')==='full';
importScripts('./ort.wasm.min.js');
const local = file => new URL(file, self.location.href).href;
ort.env.wasm.numThreads=1;
ort.env.wasm.proxy=false;
ort.env.wasm.wasmPaths={mjs:local('ort-loader.js'),wasm:local('ort-wasm-simd-threaded.wasm')};
ort.env.logLevel='error';
let sessions;
async function read(file){
 const res=await fetch(local(file),{cache:'no-store'});
 if(!res.ok)throw Error(file+' 加载失败 ('+res.status+')');
 return res;
}
async function start(){
 const tokenizer=await (await read('tokenizer.json')).json();
 const vocab=[];
 for(const [t,i] of Object.entries(tokenizer.model.vocab))vocab[i]=t;
 async function model(name){
  const data=await (await read(full?'full/'+name+'.onnx':'lite/'+name+'_quantized.onnx')).arrayBuffer();
  return ort.InferenceSession.create(new Uint8Array(data),{executionProviders:['wasm'],graphOptimizationLevel:'all'});
 }
 const encoder=await model('encoder_model');
 const init=await model('decoder_model');
 const step=full?null:await model('decoder_with_past_model');
 return {vocab,encoder,init,step};
}
function decode(pieces){
 // Invert the byte-level BPE alphabet before decoding UTF-8.
 const codes=new Map();
 let extra=256;
 for(let i=0;i<256;i++){
  const printable=(i>=33&&i<=126)||(i>=161&&i<=172)||i>=174;
  codes.set(printable?i:extra++,i);
 }
 const bytes=Uint8Array.from([...pieces.join('')],c=>codes.get(c.codePointAt(0)));
 const raw=new TextDecoder().decode(bytes).trim();
 // MFR tokenizes individual digits/letters, including the bodies of \mathrm.
 // Preserve meaningful word breaks and control-word separators.
 if(/\\(?:text|mbox|operatorname|textrm|textsf|textbf|textit)\b/.test(raw))return raw;
 return raw.replace(/\\tt\b\s*/g,'')
  .replace(/(\\[A-Za-z]+|\\.|[^\s])(\s+)(?=\S)/g,(all,token,space,at,string)=>{
    if(/^\\[A-Za-z]+$/.test(token)&&/[A-Za-z]/.test(string[at+all.length]))return token+' ';
    return token;
  });
}
function release(map){for(const v of Object.values(map))v.dispose();}
async function recognize(gray){
 const {encoder,init,step,vocab}=await (sessions ||= start());
 const len=384*384;
 if(gray.length!==len)throw Error('图像尺寸不正确');
 const pixels=new Float32Array(len*3);
 for(let i=0;i<len;i++)pixels[i]=pixels[i+len]=pixels[i+2*len]=gray[i]/127.5-1;
 const input=new ort.Tensor('float32',pixels,[1,3,384,384]);
 postMessage({stage:'正在识别公式…'});
 const encoded=await encoder.run({pixel_values:input});input.dispose();
 const pieces=[],cache={},prefix=[];
 let id=2,finished=false,uncertain=false;
 try{
  for(let i=0;i<384;i++){
   prefix.push(BigInt(id));
   const token=new ort.Tensor('int64',full?BigInt64Array.from(prefix):BigInt64Array.of(BigInt(id)),[1,full?prefix.length:1]);
   const result=i===0||full?await init.run({input_ids:token,encoder_hidden_states:encoded.last_hidden_state}):await step.run({input_ids:token,...cache});
   token.dispose();
   const logits=result.logits.data.subarray(-result.logits.dims.at(-1));
   let max=-Infinity,second=-Infinity;
   for(let j=0;j<logits.length;j++){
    if(logits[j]>max){second=max;max=logits[j];id=j;}
    else if(logits[j]>second)second=logits[j];
   }
   result.logits.dispose();
   for(const [name,tensor] of Object.entries(result)){
    if(!name.startsWith('present.'))continue;
    const key=name.replace(/^present\./,'past_key_values.');
    cache[key]?.dispose();cache[key]=tensor;
   }
   if(!Number.isFinite(max))throw Error('识别失败，请缩小选区重试。');
   if(max-second<0.85)uncertain=true;
   if(id===2){finished=true;break;}
   if(id<5||!vocab[id])throw Error('有无法识别的符号，请重新截取清晰的单个公式。');
   pieces.push(vocab[id]);
   if(i%32===31)postMessage({stage:'正在识别公式… 已解码 '+(i+1)+' 个片段'});
  }
 }finally{release(cache);release(encoded);}
 if(!finished)throw Error('公式过长或识别未收敛，请只截取一行公式。');
 const latex=decode(pieces);
 if(!latex)throw Error('未识别出公式，请重新框选。');
 return {latex,uncertain};
}
self.onmessage=async e=>{
 try{
  if(e.data.init){await(sessions ||= start());postMessage({ready:true});return;}
  postMessage(await recognize(e.data.gray));
 }
 catch(err){postMessage({error:err.message||String(err)});}
};
