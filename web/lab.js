'use strict';
const $=id=>document.getElementById(id);
const renderer=new THREE.WebGLRenderer({antialias:false});
$('view').append(renderer.domElement);
const scene=new THREE.Scene(),camera=new THREE.PerspectiveCamera(55,16/9,1,850);
scene.background=new THREE.Color('#9aaab3');
scene.fog=new THREE.FogExp2('#9aaab3',.0036);
scene.add(new THREE.HemisphereLight(0xfff5ef,0x59637b,1.65));
const sun=new THREE.DirectionalLight(0xffd9ab,2.1);
sun.position.set(-5,4,2);scene.add(sun);
const box=new THREE.BoxGeometry();
const water=new THREE.Mesh(new THREE.PlaneGeometry(18000,18000),new THREE.MeshBasicMaterial({color:0x39677b}));
water.rotation.x=-Math.PI/2;scene.add(water);
const material=new THREE.MeshLambertMaterial();
material.onBeforeCompile=s=>{
  const facadeVaryings=`
    varying vec3 lotPosition;
    varying vec4 facade;
    varying vec2 facadeStyle;
  `;
  s.vertexShader=facadeVaryings+s.vertexShader.replace('#include <begin_vertex>',`
    #include <begin_vertex>
    vec3 size=vec3(instanceMatrix[0].x,instanceMatrix[1].y,instanceMatrix[2].z);
    vec3 center=instanceMatrix[3].xyz;
    lotPosition=(position+.5)*size;
    // The face axis comes from the box, so the roof mask stays fixed as the camera moves.
    bool alongZ=abs(normal.x)>.5;
    facade=vec4(alongZ?lotPosition.z:lotPosition.x,alongZ?size.z:size.x,size.y,abs(normal.y));
    float seed=fract(sin(dot(center.xz,vec2(.451,.839)))*1234.5);
    facadeStyle=vec2(seed,seed+dot(normal.xz,vec2(.318,.693)));
  `);
  s.fragmentShader=facadeVaryings+`
    float facadeHash(vec2 cell) {
      vec3 q=fract(vec3(cell.xyx)*.1031);
      q+=dot(q,q.yzx+33.33);
      return fract((q.x+q.y)*q.z);
    }
  `+s.fragmentShader.replace('#include <color_fragment>',`
    #include <color_fragment>
    vec3 wall=diffuseColor.rgb;
    if(facade.w>.5 && facade.z>.18 && facade.y<24.){
      vec2 roof=lotPosition.xz/vec2(2.9,1.25);
      vec2 roofWidth=fwidth(roof);
      float seam=1.-smoothstep(.018,.018+roofWidth.y,abs(fract(roof.y)-.5));
      float roofDetail=1.-smoothstep(.11,.44,max(roofWidth.x,roofWidth.y));
      diffuseColor.rgb=wall*(.89+roofDetail*(.11*facadeHash(floor(roof)+facadeStyle.x*19.)-.13*seam));
    }else if(facade.y>7. && facade.z>7.){
      float seed=facadeStyle.x;
      float base=mix(.85,1.75,seed);
      float crown=mix(.65,1.45,1.-seed);
      float usableHeight=facade.z-base-crown;
      float bays=max(2.,floor((facade.y-.65)/mix(1.62,2.55,seed)));
      float floors=max(1.,floor(usableHeight/mix(2.75,3.95,fract(seed*3.))));
      vec2 grid=vec2((facade.x-.3)/(facade.y-.6)*bays,(lotPosition.y-base)/usableHeight*floors);
      vec2 pixelWidth=max(fwidth(grid),vec2(.001));
      float detail=1.-smoothstep(.27,.64,max(pixelWidth.x,pixelWidth.y));
      float height=lotPosition.y/facade.z;
      wall*=mix(.73,1.06,smoothstep(0.,.64,height));
      if(detail>.001){
        vec2 cell=floor(grid);
        vec2 opening=fract(grid)-vec2(.5,.53);
        float variation=facadeHash(cell+facadeStyle.y*38.);
        vec2 halfSize=vec2(mix(.26,.365,seed),mix(.23,.345,fract(seed*5.)));
        vec2 edge=abs(opening)-halfSize;
        vec2 aa=pixelWidth*.65;
        vec2 jamb=1.-smoothstep(-aa,aa,edge);
        vec2 recess=1.-smoothstep(-aa,aa,edge+.029);
        float bounds=smoothstep(0.,aa.x,grid.x)*smoothstep(0.,aa.x,bays-grid.x)
          *smoothstep(0.,aa.y,grid.y)*smoothstep(0.,aa.y,floors-grid.y);
        float sill=(1.-smoothstep(.021,.021+aa.y,abs(opening.y+halfSize.y+.048)))
          *(1.-smoothstep(halfSize.x+.035,halfSize.x+.035+aa.x,abs(opening.x)));
        float course=1.-smoothstep(.018,.018+aa.y,abs(fract(grid.y+.17)-.5));
        float facadeShade=.95+(variation-.5)*.08-course*mix(.021,.10,seed);
        vec3 glass=mix(vec3(.032,.046,.052),vec3(.118,.152,.168),variation);
        float blind=step(.69,variation)*smoothstep(.045-aa.y,.045+aa.y,opening.y);
        glass=mix(glass,wall*.66,blind*.66);
        float mullion=(1.-smoothstep(.012,.012+aa.x,abs(opening.x)))*step(.52,seed);
        glass=mix(glass,wall*.39,mullion);
        vec3 surface=mix(wall*facadeShade,wall*.49,jamb.x*jamb.y);
        surface=mix(surface,glass,recess.x*recess.y);
        surface+=wall*(sill*.22);
        wall=mix(wall,surface,detail*bounds);
      }
      diffuseColor.rgb=wall;
    }
  `);
};
const mesh=new THREE.InstancedMesh(box,material,50000);
mesh.frustumCulled=false;scene.add(mesh);
const matrix=new THREE.Matrix4(),color=new THREE.Color();
const palette=[0x9a8a77,0x778387,0xaca89a,0x7b7974,0x846960,0xb4a283,0x63676a,0x727872];
function part(x,y,z,w,h,d,c){
 const i=mesh.count++;
 if(i>=50000)throw Error('Instance budget exceeded');
 mesh.setMatrixAt(i,matrix.makeScale(w,h,d).setPosition(x,y,z));
 mesh.setColorAt(i,color.setHex(c));
}
const frustum=new THREE.Frustum(),sphere=new THREE.Sphere(),vp=new THREE.Matrix4();
const gl=renderer.getContext(),pixel=new Uint8Array(4);
let city,report;
const coord=i=>(i-500)*14+Math.floor((i-500)/8)*14;
function frame(t,mode,sync=false){
 const start=performance.now();
 const cx=-13+Math.sin(t*6)*7,cz=360-t*1100;
 camera.position.set(cx,96-55*t,cz);
 camera.lookAt(cx+36,19,cz-152);camera.updateMatrixWorld();
 frustum.setFromProjectionMatrix(vp.multiplyMatrices(camera.projectionMatrix,camera.matrixWorldInverse));
 mesh.count=0;
 const ix=500+Math.floor(cx/15.75),iz=500+Math.floor(cz/15.75);
 // A full occupied tile may extend 14 m beyond its regular grid coordinate.
 const x0=mode?Math.max(0,ix-43):0,x1=mode?Math.min(1000,ix+44):1000;
 const z0=mode?Math.max(0,iz-43):0,z1=mode?Math.min(1000,iz+44):1000;
 let visible=0,hash=0;
 for(let j=z0;j<z1;j++){
  const z=coord(j),dz=z-cz;
  for(let i=x0;i<x1;i++){
   const x=coord(i),dx=x-cx,dist=dx*dx+dz*dz;
   if(dist>640*640)continue;
   const id=j*1000+i,h=city[id*2],style=city[id*2+1];
   sphere.center.set(x,h*.5+2,z);sphere.radius=Math.hypot(h*.5+3,9);
   if(!frustum.intersectsSphere(sphere))continue;
   visible++;hash=Math.imul(hash^id,16777619);
   const w=9+(style&3),d=9+((style>>2)&3);
   const wall=palette[style>>5];
   const pixels=mode===2?renderer.domElement.height/Math.sqrt(dist+1):Infinity;
   if(pixels<=1.6){
    part(x,h*.5,z,w,h,d,wall);
    continue;
   }
   const side=style&16?1:-1;
   if(h<=25){
    const front=z+d*.5;
    const cornice=h*.92;
    const trim=style&32?0xa89a83:0xbbb0a0;
    // Row houses and walk-ups share shallow bay windows and masonry cornices.
    part(x,cornice*.5,z,w,cornice,d,wall);
    part(x,cornice,z,w+.28,.26,d+.28,trim);
    part(x+side*w*.25,h*.96,z-d*.16,w*.40,h*.08,d*.49,wall);
    if(pixels>3.3){
     part(x-side*w*.26,h*.47,front-.06,w*.23,h*.65,.66,wall);
     part(x+side*w*.23,0.16,front+.21,w*.32,.32,1.04,trim);
     part(x+side*w*.23,0.41,front+.15,w*.27,.22,.79,0x888075);
    }
    continue;
   }
   const profile=((style>>4)^i^(j>>1))&3;
   switch(profile){
    case 0:{ // Stepped masonry tower
     part(x,h*.29,z,w,h*.58,d,wall);
     part(x,h*.72,z,w*.76,h*.28,d*.77,wall);
     part(x,h*.93,z,w*.49,h*.14,d*.52,0xa99880);
     if(pixels>3.3){
      part(x,h*.58,z,w+.3,.34,d+.3,0xc7b49a);
      part(x,h*.86,z,w*.78,.32,d*.79,0xb7a991);
      part(x,h+.32,z,w*.26,.64,d*.28,0x495760);
     }
     break;
    }
    case 1:{ // Split high-rise on a shared podium
     part(x,h*.13,z,w,h*.26,d,0x555f66);
     part(x+side*w*.24,h*.63,z,w*.51,h*.74,d*.82,wall);
     part(x-side*w*.29,h*.47,z-d*.11,w*.37,h*.42,d*.71,0x657b83);
     if(pixels>3.3){
      part(x+side*w*.24,h+.26,z,w*.52,.52,d*.84,0x354954);
      part(x-side*w*.29,h*.68,z-d*.11,w*.38,.32,d*.72,0x87999c);
      part(x,h*.26,z,w+.22,.34,d+.22,0x9d9689);
     }
     break;
    }
    case 2:{ // Slender glass slab with an offset crown
     part(x,h*.11,z,w,h*.22,d,wall);
     part(x-side*w*.12,h*.56,z-d*.08,w*.63,h*.68,d*.75,0x526b78);
     part(x-side*w*.21,h*.95,z-d*.15,w*.38,h*.10,d*.52,0x789199);
     if(pixels>3.3){
      part(x+side*w*.23,h*.42,z-d*.13,w*.13,h*.44,d*.52,0x3c505d);
      part(x-side*w*.38,h*.55,z+d*.31,.38,h*.66,.32,0xa1aeaa);
      part(x-side*w*.21,h+.48,z-d*.15,w*.24,.96,d*.34,0x515d62);
     }
     break;
    }
    default:{ // Canal-side loft with a raised service core
     part(x,h*.42,z,w,h*.84,d,wall);
     part(x+side*w*.27,h*.92,z-d*.17,w*.32,h*.16,d*.41,0x68746e);
     part(x,h*.84,z,w+.48,.38,d+.48,0x8b7768);
     if(pixels>3.3){
      part(x-side*w*.23,h*.87,z-d*.11,w*.28,.48,d*.35,0x9c9890);
      part(x,h*.25,z,w+.16,.24,d+.16,0x9f8775);
      part(x,h*.60,z,w+.16,.24,d+.16,0x9f8775);
     }
    }
   }
  }
 }
 waterfront(cx,cz,part);
 for(const attr of [mesh.instanceMatrix,mesh.instanceColor]){
  if(attr.clearUpdateRanges){attr.clearUpdateRanges();attr.addUpdateRange(0,mesh.count*attr.itemSize);}
  attr.needsUpdate=true;
 }
 const cpu=performance.now()-start;
 renderer.render(scene,camera);
 if(sync)gl.readPixels(0,0,1,1,gl.RGBA,gl.UNSIGNED_BYTE,pixel);
 if(gl.isContextLost()||gl.getError()!==gl.NO_ERROR)throw Error('GPU error');
 return {cpu,ms:performance.now()-start,visible,hash,tri:renderer.info.render.triangles,checked:(x1-x0)*(z1-z0)};
}
function preview(){
 const a=frame(+$('time').value/1000,$('mode').selectedIndex);
 $('status').textContent='1,000,000 buildings · 2 MB lot data · '+a.checked.toLocaleString()+' lots checked · '+a.visible+' visible · '+a.tri.toLocaleString()+' triangles';
}
function resize(){
 const w=+$('quality').value;
 renderer.setSize(w,w*9/16,false);$('results').replaceChildren();$('save').disabled=true;preview();
}
const tick=()=>new Promise(resolve=>requestAnimationFrame(resolve));
async function benchmark(){
 const controls=['run','quality','time','mode','save'];
 controls.forEach(k=>$(k).disabled=true);
 $('results').replaceChildren();
 const samples=[[],[],[]];
 try{
  for(let i=-4;i<32;i++){
   $('status').textContent=i<0?'Warming up…':'Comparing frame '+(i+1)+' / 32';
   await tick();
   let base;
   for(let j=0;j<3;j++){
    const mode=(i+j+6)%3;
    const a=frame(Math.max(0,i)/31,mode,true);
    base??=a;
    if(a.hash!==base.hash||a.visible!==base.visible||a.tri<12*a.visible)throw Error('Visibility mismatch');
    if(i>=0)samples[mode].push(a);
   }
  }
  const summary=samples.map((rows,i)=>{
   const q=(key,p)=>rows.map(v=>v[key]).sort((a,b)=>a-b)[Math.ceil(rows.length*p)-1];
   const row={strategy:$('mode').options[i].text,cpu:q('cpu',.5),median:q('ms',.5),p95:q('ms',.95),triangles:Math.round(rows.reduce((n,a)=>n+a.tri,0)/rows.length)};
   const tr=$('results').insertRow();
   for(const v of [row.strategy,...[row.cpu,row.median,row.p95].map(x=>x.toFixed(2)+' ms'),row.triangles.toLocaleString()])tr.insertCell().textContent=v;
   return row;
  });
  report={width:renderer.domElement.width,bytes:city.byteLength,summary,samples};
  $('save').disabled=false;preview();return report;
 }finally{controls.slice(0,4).forEach(k=>$(k).disabled=false);}
}
$('save').onclick=()=>{
 const a=document.createElement('a');
 a.href=URL.createObjectURL(new Blob([JSON.stringify(report)],{type:'application/json'}));
 a.download='speedrun-lab.json';a.click();setTimeout(()=>URL.revokeObjectURL(a.href),1000);
};
fetch('/api/lab/city').then(r=>r.arrayBuffer()).then(data=>{
 city=new Uint8Array(data);
 if(city.length!==2000000)throw Error('Incomplete city');
 resize();$('run').disabled=false;
 $('run').onclick=()=>benchmark().catch(e=>$('status').textContent=e.message);
 $('mode').onchange=$('time').oninput=preview;$('quality').onchange=resize;
}).catch(e=>$('status').textContent=e.message);
