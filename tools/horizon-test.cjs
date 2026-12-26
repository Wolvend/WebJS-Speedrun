'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm');
const ctx={THREE:require('../web/vendor/three.min.js')};
const src=fs.readFileSync(require.resolve('../web/app.js'),'utf8');
vm.runInNewContext(src.slice(src.indexOf('function channelMesh('),src.indexOf('function buildMesh(')),ctx);
const fixture=process.argv.slice(2).find(arg=>arg!=='--bench');
const source=fixture?JSON.parse(fs.readFileSync(fixture)).objects:{};
function tile(id,x,z,scale){
  return source[id]??={position:[x,0,z],scale,mountain:true,heights:Array.from({length:1089},(_,i)=>Math.sin((x+20*(i%33)+z+20*Math.floor(i/33))/130)),
    streams:scale===32?[]:[[16,4,.8],[16*33,4,.8],[16*33+32,4,.8]]};
}
for(const side of [0,1,3]){
  const id='line-far'+side,top=side===3,edge=side===0?.5:-.5;
  const far=tile(id,top?0:edge*-6400,top?3840:640,32);
  const g=ctx.terrainGeometry(far.heights,far),expected=new Map();
  for(let n=0;n<(top?5:4);n++){
    const row=top?3:n,col=top?n-2:side===0?-2:2;
    const t=tile('line-range'+row+'-'+col,col*640,row*640,6.4);
    const a=ctx.terrainGeometry(t.heights,t).attributes;
    for(let i=0;i<a.position.count;i++){
      const p=a.position;
      if((top?p.getZ(i):p.getX(i))!==-edge||a.uv.getX(i)===-2)continue;
      expected.set(t.position[top?0:2]+640*(top?p.getX(i):p.getZ(i)),p.getY(i)*6.4);
    }
  }
  ctx.stitchHorizon(g,id,source);
  const p=g.attributes.position,tri=g.index.array,segments=[];
  for(let i=0;i<tri.length;i+=3){
    const [a,b,c]=tri.subarray(i,i+3);
    assert((p.getZ(b)-p.getZ(a))*(p.getX(c)-p.getX(a))>(p.getX(b)-p.getX(a))*(p.getZ(c)-p.getZ(a)));
    for(const [u,v] of [[a,b],[b,c],[c,a]]){
      if([u,v].some(k=>(top?p.getZ(k):p.getX(k))!==edge))continue;
      const ends=[u,v].map(k=>[far.position[top?0:2]+3200*(top?p.getX(k):p.getZ(k)),32*p.getY(k)]).sort((a,b)=>a[0]-b[0]);
      if(ends[0][0]>=Math.min(...expected.keys())-.001)segments.push(ends);
    }
  }
  const path=[...expected].sort((a,b)=>a[0]-b[0]);
  assert.equal(segments.length,path.length-1);
  segments.sort((a,b)=>a[0][0]-b[0][0]).forEach((pair,i)=>pair.forEach((pt,j)=>pt.forEach((value,d)=>assert(Math.abs(value-path[i+j][d])<.001))));
  console.log(id,segments.length,'matching edges',tri.length/3,'triangles');
}

// Compare both tile orders against the uncached path, including bank normals.
const tiles=Object.entries(source).filter(([,t])=>t.heights?.length);
function build(order,reuse){
  const cache=reuse?new Map():undefined,result=new Map();
  for(const [id,t] of order){
    const g=ctx.rangeGeometry(t.heights,t,cache);
    ctx.stitchHorizon(g,id,source,cache);
    result.set(id,g);
  }
  return result;
}
const baseline=build(tiles,false);
for(const order of [tiles,tiles.slice().reverse()]){
  for(const [id,g] of build(order,true)){
    const ref=baseline.get(id);
    assert.deepEqual(g.index.array,ref.index.array);
    for(const [name,a] of Object.entries(ref.attributes))assert.deepEqual(g.attributes[name].array,a.array);
  }
}
if(process.argv.includes('--bench')){
  const samples=[[],[]];
  for(let i=0;i<36;i++)for(const mode of [i%2,1-i%2]){
    const start=performance.now();
    build(tiles,mode);
    if(i>=5)samples[mode].push(performance.now()-start);
  }
  console.log('Median terrain build ms, uncached and cached',samples.map(s=>s.sort((a,b)=>a-b)[15].toFixed(2)));
}
