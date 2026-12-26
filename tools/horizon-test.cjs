'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs'),vm=require('node:vm');
const ctx={THREE:require('../web/vendor/three.min.js')};
const src=fs.readFileSync(require.resolve('../web/app.js'),'utf8');
vm.runInNewContext(src.slice(src.indexOf('function channelMesh('),src.indexOf('function buildMesh(')),ctx);
const source=process.argv[2]?JSON.parse(fs.readFileSync(process.argv[2])).objects:{};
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
