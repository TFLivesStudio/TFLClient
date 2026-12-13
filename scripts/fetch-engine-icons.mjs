// Bundle original MCJars project icons. Source:
// https://github.com/mcjars/www/blob/main/backend/src/models/type.rs
import {mkdir,writeFile} from 'node:fs/promises';
const ids=['vanilla','paper','purpur','folia','divinemc','leaf','mohist','arclight','fabric','neoforge','forge','quilt'];
await mkdir('static/engine-icons',{recursive:true});
await Promise.all(ids.map(async id=>{
 try{
 const r=await fetch('https://s3.mcjars.app/icons/'+id+'.png',{signal:AbortSignal.timeout(15000)});
 if(!r.ok)throw new Error('HTTP '+r.status);
 const bytes=new Uint8Array(await r.arrayBuffer());
 if(bytes.length>2*1024*1024||bytes.length<24||![137,80,78,71,13,10,26,10].every((v,i)=>bytes[i]===v))throw new Error('Not a PNG');
 await writeFile('static/engine-icons/'+id+'.png',bytes);
 }catch(e){console.warn('Engine icon '+id+' unavailable; runtime HTTPS fallback: '+e.message);}
}));
