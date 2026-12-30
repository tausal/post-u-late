// node check.js <wasm> <trace.txt>: does WASM give exactly the native result? Trace format: see cli/src/bin/trace.rs.
const fs=require('fs');WebAssembly.instantiate(fs.readFileSync(process.argv[2]),{}).then(({instance:{exports:E}})=>{
 // Same fold over every piece's seen stretches as the trace prints.
 const seg=()=>{let h=0n;for(let k=0;k<32;k++)h^=BigInt(E.seen(0,k))<<BigInt(k%48);return h.toString()};
 let ok=0,bad=0,walkers=0;for(const l of fs.readFileSync(process.argv[3],'utf8').trim().split('\n')){const[a,b]=l.split('|'),v=a.split(',').map(Number);
 E.load(0,v[0],0xffffffff);let i=1,n=0;
 while(i<v.length){const[k,x,h,sp,t,rule,m]=v.slice(i,i+7);i+=7;n++;
  if(rule<0)E.add(0,k,x,h,sp,t);else{walkers++;E.add_walker(0,k,x,t,rule);for(let j=0;j<m;j++,i+=3)E.waypoint(0,v[i],v[i+1],v[i+2])}}
 while(!(E.step(0)&1));
 const o=new Int32Array(E.memory.buffer,E.objects(0),n*9),r=[E.tick(0),E.known(0)>>>0,seg(),E.event_count(0)];for(let j=0;j<n;j++)r.push(o[j*9],o[j*9+1],o[j*9+4]);r.join()===b?ok++:bad++}
 console.log('identical',ok,'different',bad,'(walkers in trace:',walkers+')')});
