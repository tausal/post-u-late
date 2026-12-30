// node check.js <wasm> <trace.txt>: does WASM give exactly the native result?
const fs=require('fs');WebAssembly.instantiate(fs.readFileSync(process.argv[2]),{}).then(({instance:{exports:E}})=>{
 let ok=0,bad=0;for(const l of fs.readFileSync(process.argv[3],'utf8').trim().split('\n')){const[a,b]=l.split('|'),v=a.split(',').map(Number);
 E.load(0,v[0],0xffffffff,0);for(let i=1;i<v.length;i+=5)E.add(0,...v.slice(i,i+5));while(!(E.step(0)&1));
 const o=new Int32Array(E.memory.buffer,E.objects(0),24),r=[E.tick(0),E.known(0)>>>0,E.event_count(0)];for(let i=0;i<4;i++)r.push(o[i*6],o[i*6+1],o[i*6+4]);r.join()===b?ok++:bad++}
 console.log('identical',ok,'different',bad)});
