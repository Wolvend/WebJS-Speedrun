'use strict';
const $=id=>document.getElementById(id);
const stage=document.querySelector('.stage');
const view=$('view');
const scene=new THREE.Scene();
scene.background=new THREE.Color('#97b2c4');
scene.fog=new THREE.FogExp2('#97b2c4',0.016);
const camera=new THREE.PerspectiveCamera(49,1,.1,14500);
const target=new THREE.Vector3(0,3,12);
camera.position.set(-4.3,12.8,-19.5);
const renderer=new THREE.WebGLRenderer({antialias:true,preserveDrawingBuffer:true});
renderer.outputColorSpace=THREE.SRGBColorSpace;
renderer.toneMapping=THREE.ACESFilmicToneMapping;
renderer.toneMappingExposure=1.08;
let quality=localStorage.getItem('maker-quality')||'auto';
if(!['auto','high','eco'].includes(quality))quality='auto';
$('quality').value=quality;
let settleTimer,lastNavigation=0,slowMoves=0;
function resolution(moving=false){
  const cap=quality==='high'?2:quality==='eco'?(moving ? .48 : .8):moving ? .75 : 1.4;
  const ratio=Math.min(devicePixelRatio,cap);
  if(renderer.getPixelRatio()!==ratio){
    renderer.setPixelRatio(ratio);
    invalidate();
  }
}
function navigating(){
  const eco=quality==='eco'&&regionalView;
  if(!eco&&quality!=='auto')return;
  if(eco){
    // Count slow rendered frames, not bursts of pointer events within one frame.
    const frame=renderer.info.render.frame;
    if(frame===navigating.frame)return;
    navigating.frame=frame;
    const now=performance.now();
    if(lastNavigation&&slowMoves<3)slowMoves=now-lastNavigation>35?slowMoves+1:0;
    lastNavigation=now;
  }
  resolution(!eco||slowMoves>=3);
  clearTimeout(settleTimer);
  settleTimer=setTimeout(()=>{
    lastNavigation=slowMoves=0;
    resolution();
  },eco?500:180);
}
$('quality').onchange=()=>{
  quality=$('quality').value;
  localStorage.setItem('maker-quality',quality);
  lighting();resolution();invalidate();
};
view.addEventListener('pointermove',e=>{if(e.buttons)navigating();});
view.addEventListener('wheel',navigating,{passive:true});
view.append(renderer.domElement);
const cameraRay=new THREE.Raycaster();
const groundPlane=new THREE.Plane(new THREE.Vector3(0,1,0),0);
const pointer=new THREE.Vector2();
const root=new THREE.Group();
scene.add(root);
scene.add(new THREE.HemisphereLight('#c2dfff','#8d8090',1.38));
const key=new THREE.DirectionalLight('#ffdaa3',3.65);
key.target.position.set(0,2,13);
key.position.set(-28,32,-2);
scene.add(key,key.target);
Object.assign(key.shadow.camera,{left:-34,right:34,top:34,bottom:-34,near:.5,far:105});
key.shadow.camera.updateProjectionMatrix();
key.shadow.normalBias=.035;
key.shadow.bias=-.00018;
renderer.shadowMap.type=THREE.PCFShadowMap;
renderer.shadowMap.autoUpdate=false;
function lighting(){
  key.castShadow=renderer.shadowMap.enabled=quality!=='eco';
  const size=quality==='high'?2048:1024;
  if(key.shadow.map){key.shadow.map.dispose();key.shadow.map=null;}
  key.shadow.mapSize.set(size,size);
  renderer.shadowMap.needsUpdate=true;
}
lighting();
const grid=new THREE.GridHelper(600,600,'#52655b','#4d5750');
grid.position.y=-.09;grid.material.transparent=true;grid.material.opacity=.34;
scene.add(grid);
const ghost=new THREE.Mesh(new THREE.BoxGeometry(1,1,1),new THREE.MeshBasicMaterial({color:'#e5c282',transparent:true,opacity:.42,wireframe:true}));
ghost.visible=false;
scene.add(ghost);
const highlight=new THREE.Box3Helper(new THREE.Box3(),new THREE.Color('#f2d79c'));
highlight.visible=false;
scene.add(highlight);
const geometries={box:new THREE.BoxGeometry(1,1,1),cylinder:new THREE.CylinderGeometry(.5,.5,1,12),sphere:new THREE.SphereGeometry(.5,12,8),cone:new THREE.ConeGeometry(.5,1,12),torus:new THREE.TorusGeometry(.39,.11,8,18)};
// Shared upholstery mesh. Project each edge onto a rounded inner cube.
geometries.cushion=new THREE.BoxGeometry(1,1,1,5,5,5);
{
  const {position,normal}=geometries.cushion.attributes;
  const p=new THREE.Vector3(),inner=new THREE.Vector3();
  for(let i=0;i<position.count;i++){
    p.fromBufferAttribute(position,i);
    inner.copy(p).clampScalar(-.29,.29);
    p.sub(inner).normalize();
    normal.setXYZ(i,p.x,p.y,p.z);
    inner.addScaledVector(p,.21);
    position.setXYZ(i,inner.x,inner.y,inner.z);
  }
}
// Shared normalized surrounds. Both sides of the opening remain visible in 3D.
{
  const solid=shape=>new THREE.ExtrudeGeometry(shape,{depth:1,bevelEnabled:false,curveSegments:24}).translate(0,0,-.5);
  for(const x of [-1,1])for(const z of [-1,1]){
    const t=new THREE.Shape();
    t.moveTo(-x/2,z/2);t.lineTo(-x/2,-z/2);t.lineTo(x/2,-z/2);t.closePath();
    geometries['miter'+(x>0?'r':'l')+(z>0?'p':'n')]=solid(t).rotateX(-Math.PI/2);
  }
  const square=new THREE.Shape();
  square.moveTo(-.5,-.5);square.lineTo(.5,-.5);square.lineTo(.5,.5);square.lineTo(-.5,.5);square.closePath();
  const circle=new THREE.Path();circle.absarc(0,0,.44,0,Math.PI*2,true);square.holes.push(circle);
  geometries.oculus=solid(square);
  const rim=new THREE.Shape();rim.absarc(0,0,.5,0,Math.PI*2,false);rim.holes.push(circle);
  geometries.rim=solid(rim);
  const cap=new THREE.Shape();cap.moveTo(-.5,-.5);cap.lineTo(-.5,.5);cap.lineTo(.5,.5);cap.lineTo(.5,-.5);
  cap.absellipse(0,-.5,.5,1,0,Math.PI,false,0);
  geometries.archcap=solid(cap);
  const band=new THREE.Shape();band.absellipse(0,-.5,.5,1,0,Math.PI,false,0);
  band.lineTo(-.45,-.5);band.absellipse(0,-.5,.45,.9,Math.PI,0,true,0);band.closePath();
  geometries.archrim=solid(band);
}
geometries.tread=new THREE.BoxGeometry(1,1,1);
{
 const p=geometries.tread.attributes.position;
 for(let i=0;i<p.count;i++)p.setX(i,p.getX(i)*(.1+.9*(p.getZ(i)+.5)));
 geometries.tread.computeVertexNormals();
}
geometries.woven=geometries.pane=geometries.spines=geometries.box;
const loftGlass=new THREE.MeshBasicMaterial({transparent:true,opacity:.21,depthWrite:false});
{
  const points=[],indices=[];
  for(let j=0;j<15;j++){
    const a=j*2.4,c=Math.cos(a),s=Math.sin(a),r=.47-j*.024;
    for(let k=0;k<=6;k++){
      const t=k/6,d=r*t*t,w=.082*Math.sin(Math.PI*t),y=-.5+t*(1.29-r)-.36*t*t*t;
      for(const side of [-1,0,1])points.push(c*d-s*w*side,y+(side===0?w*.42:0),s*d+c*w*side);
      if(k)for(let q=0;q<2;q++){
        const v=points.length/3-6+q;
        indices.push(v,v+1,v+3,v+3,v+1,v+4);
      }
    }
  }
  const g=new THREE.BufferGeometry();
  g.setAttribute('position',new THREE.Float32BufferAttribute(points,3));
  g.setIndex(indices);g.computeVertexNormals();geometries.fronds=g;
}

const standard=new THREE.MeshStandardMaterial({color:0xffffff,roughness:.76,metalness:.12});
// Share the existing batches. Tag water and glazing once per instance.
const reflection=new THREE.WebGLRenderTarget(1,1);
const mirror=new THREE.PerspectiveCamera();
const optics={
  reflected:{value:reflection.texture},mirrorVP:{value:new THREE.Matrix4()},
  detail:{value:true},waterY:{value:0},mirrorPass:{value:false},useMirror:{value:false}
};
standard.onBeforeCompile=shader=>{
  Object.assign(shader.uniforms,optics);
  const vary='varying vec3 boxPos,boxSize; varying vec3 worldPoint; varying float surface; varying float steepness; varying float skylight;\n';
  shader.vertexShader=vary+'attribute float finish; attribute float bakedSky;\n'+shader.vertexShader.replace('#include <begin_vertex>',`
    #include <begin_vertex>
    worldPoint=(modelMatrix*instanceMatrix*vec4(position,1.)).xyz;
    surface=finish;skylight=1.;
    #ifdef USE_MAP
      skylight=bakedSky;
      if(finish==-312. && uv.x< -1.)surface=-9.;
      else if(finish==-312. && uv.y< -1.)surface=-311.6;
    #endif
    steepness=1.-abs(normalize(normal/vec3(100.,1.,100.)).y);
    boxPos=position;
    boxSize=vec3(length(instanceMatrix[0].xyz),length(instanceMatrix[1].xyz),length(instanceMatrix[2].xyz));
  `);
  shader.fragmentShader=vary+`
    uniform sampler2D reflected;
    uniform mat4 mirrorVP;
    float grain(vec2 cell){
      vec3 q=fract(vec3(cell.xyx)*vec3(.1031,.11369,.13787));
      q+=dot(q,q.yzx+19.19);
      return fract((q.x+q.y)*q.z);
    }
    float fieldNoise(vec2 point){
      vec2 c=floor(point),f=fract(point);
      f=f*f*(3.-2.*f);
      return mix(mix(grain(c),grain(c+vec2(1,0)),f.x),
                 mix(grain(c+vec2(0,1)),grain(c+1.),f.x),f.y)-.5;
    }
    float volumeNoise(vec3 v){
      vec3 q=vec3(dot(v,vec3(.36,.48,-.8)),dot(v,vec3(-.8,.6,0.)),dot(v,vec3(.48,.64,.6)));
      vec2 base=q.xy+floor(q.z)*vec2(37.,19.);
      return mix(fieldNoise(base),fieldNoise(base+vec2(37.,19.)),smoothstep(0.,1.,fract(q.z)));
    }
    uniform vec4 climate;
    uniform float seaside;
    uniform float waterY;
    uniform bool detail,mirrorPass,useMirror;
  `+shader.fragmentShader.replace('#include <map_fragment>','').replace('#include <color_fragment>',`
    #include <color_fragment>
    if(mirrorPass && (abs(surface+1.)<.25 || worldPoint.y<waterY)) discard;
    if(detail && abs(surface+2.)<.25){
      vec3 edge=(.5-abs(boxPos))*boxSize;
      float seam=max(min(edge.x,edge.y),min(max(edge.x,edge.y),edge.z));
      float u=dot(worldPoint.xz,vec2(.83,1.17));
      float streak=sin(u*9.+sin(u*4.3)+worldPoint.y*.22)*.5+.5;
      float stain=pow(streak,3.)*(.5+.5*sin(worldPoint.y*1.7+u));
      diffuseColor.rgb*=1.-.21*stain-.24*exp(-seam*10.);
    }
    if(surface< -299.){
      #ifdef USE_MAP
        vec3 cover=texture2D(map,vMapUv).rgb;
        vec2 p=worldPoint.xz;
        if(surface< -315.){
          float code=floor(-surface-319.5);
          float a=mod(code,3.),b=floor(code/3.);
          float dx=a==1.?vMapUv.x:a==2.?1.-vMapUv.x:0.;
          float dz=b==1.?1.-vMapUv.y:b==2.?vMapUv.y:0.;
          float fade=code>=10.?1.:smoothstep(0.,.36,max(dx,dz));
          cover=mix(cover,vec3(0.,0.,1.),fade);
        }
        float m=fieldNoise(p*.16)+.46*fieldNoise(p*.65+27.);
        if(detail)m+=.23*fieldNoise(p*3.7);
        vec3 meadow=mix(vec3(.074,.102,.034),vec3(.29,.31,.115),clamp(.48+m,0.,1.));
        vec3 soil=mix(meadow,vec3(.093,.072,.041),clamp(cover.b*(.56-.7*m),0.,1.));
        if(abs(surface+312.)<.5){
          float broad=volumeNoise(worldPoint*.062);
          vec3 stone=worldPoint+vec3(broad*3.,broad,-2.*broad);
          float seam=volumeNoise(stone*.24);
          float grit=detail?volumeNoise(stone*1.32):0.;
          float face=smoothstep(.04,.29,steepness+.10*seam+.08*broad);
          m=mix(m,seam+.4*grit,face);
          vec3 rock=mix(vec3(.065,.062,.055),vec3(.36,.32,.265),clamp(.44+.52*broad+.42*seam+.28*grit,0.,1.));
          if(detail){
            float fold=volumeNoise(worldPoint*vec3(.009,.004,.009));
            float bed=dot(worldPoint,vec3(.034,.136,-.025))+fold*4.+broad*.44;
            float band=volumeNoise(vec3(stone.xz*.021,bed));
            float fissure=volumeNoise(stone*vec3(.113,.018,.094)+fold);
            rock*=clamp(1.+.68*band+.36*fold-.54*smoothstep(.12,.48,fissure),.42,1.44);
          }
          float level=(worldPoint.y-climate.y)*climate.z;
          if(climate.x==2.){
            soil=mix(vec3(.31,.155,.065),vec3(.66,.43,.21),clamp(.55+.48*m,0.,1.));
            rock*=vec3(1.67,.77,.42);
          }else if(climate.x==5.){
            soil=vec3(.064,.054,.047)*(1.+.5*m);
            rock*=vec3(.42,.4,.39);
          }else if(climate.x==3.||climate.x==4.){
            soil*=vec3(.67,.83,.76);rock*=vec3(.76,.86,1.);
          }
          soil=mix(soil,rock,face);
          if(seaside>.5){
            float height=worldPoint.y+.36*broad+.12*seam;
            float sand=(1.-smoothstep(2.5,4.,height))*(1.-smoothstep(.035,.17,steepness));
            vec3 beach=mix(vec3(.185,.137,.086),vec3(.65,.51,.305),smoothstep(.08,1.45,height));
            soil=mix(soil,beach*(1.+.14*grit),sand);
            soil=mix(soil,vec3(.52,.67,.65),.5*(1.-smoothstep(.0,.29,abs(height))));
          }
          float bank=smoothstep(.26,.395,surface+312.+.05*seam);
          soil=mix(soil,mix(vec3(.14,.12,.09),vec3(.37,.32,.22),.5+broad),bank);
          if(climate.x==3.||climate.x==4.){
            float line=climate.w+(climate.x==3.?.12:0.);
            float snow=smoothstep(line-.09,line+.04,level+.14*broad+.065*seam-.32*steepness);
            soil=mix(soil,vec3(.74,.81,.89)*(1.+.11*grit),snow*(1.-smoothstep(.34,.76,steepness)));
          }
        }
        soil*=.42+.58*skylight;
        vec3 block=mix(vec3(.21,.197,.164),soil,cover.b);
        vec3 street=mix(vec3(.33,.314,.277),vec3(.075,.079,.077),smoothstep(.39,1.,cover.r));
        vec3 groundTone=mix(mix(block,street,smoothstep(.0,.36,cover.r)),vec3(.34,.244,.136),cover.g*(1.-cover.r));
        groundTone=mix(groundTone,vec3(.86,.80,.64),cover.r*cover.g);
        diffuseColor.rgb=mix(groundTone,vec3(.86,.53,.08),cover.r*cover.b)*(1.+.14*m);
      #endif
    }else if(surface< -199.){
      #ifdef USE_MAP
        vec3 roadMask=texture2D(map,vMapUv).rgb;
        float a=worldPoint.x,b=worldPoint.z;
        vec2 p=vec2(a,b);
        float variation=.39*fieldNoise(p*.13)+.22*fieldNoise(p*.51+14.);
        if(detail)variation+=.14*fieldNoise(p*2.3+21.);
        vec3 grass=mix(vec3(.116,.156,.063),vec3(.258,.265,.121),.5+variation*1.6);
        vec3 lane=mix(vec3(.38,.296,.195),vec3(.23,.178,.128),roadMask.g);
        diffuseColor.rgb=mix(grass,lane,roadMask.r)*(1.+variation*.25);
      #endif
    }else if(surface< -99.){
      vec2 site=(boxPos.xz+.5)*(-surface-100.);
      vec2 offset=site+vec2(.058*sin(site.y*1.72),.065*sin(site.x*1.32));
      vec2 lanes=abs(mod(offset-vec2(3.5,1.5)+vec2(3.,1.5),vec2(6.,3.))-vec2(3.,1.5));
      float edge=min(lanes.x*.78,lanes.y);
      float aa=max(fwidth(edge),.002);
      float fleck=fieldNoise(worldPoint.xz*1.67);
      float grassTone=sin(worldPoint.x*.39+sin(worldPoint.z*.21))*sin(worldPoint.z*.41);
      vec3 turf=diffuseColor.rgb*(1.+grassTone*.19+fleck*.046);
      vec3 road=mix(vec3(.135,.114,.092),vec3(.33,.28,.21),smoothstep(.116-aa,.12+aa,edge));
      #ifdef USE_MAP
        turf=mix(turf,vec3(.32,.276,.206),texture2D(map,vMapUv).r*.84);
      #endif
      diffuseColor.rgb=mix(road*(1.+fleck*.043),turf,smoothstep(.166-aa,.21+aa,edge));
    }else if(surface< -9.){
      vec2 site=(boxPos.xz+.5)*(-surface-10.);
      vec2 lane=abs(mod(site-vec2(3.5,2.5)+vec2(3.,2.5),vec2(6.,5.))-vec2(3.,2.5));
      float edge=min(lane.x,lane.y);
      float aa=max(fwidth(edge),.002);
      vec3 paving=vec3(.16,.166,.153);
      if(edge<.26) paving=vec3(.056,.064,.069);
      diffuseColor.rgb=mix(paving,diffuseColor.rgb,smoothstep(.35-aa,.35+aa,edge));
    }
    if(detail && abs(surface+8.)<.25){
      vec2 uv=boxPos.xy*boxSize.xy/vec2(.28,.09);
      uv.x+=mod(floor(uv.y),2.)*.5;
      vec2 edge=min(fract(uv),1.-fract(uv));
      vec2 aa=max(fwidth(uv),vec2(.001));
      vec2 joint=1.-smoothstep(vec2(.014,.043)-aa,vec2(.014,.043)+aa,edge);
      float fade=1.-smoothstep(.23,.85,max(aa.x,aa.y));
      float tone=fract(sin(dot(floor(uv),vec2(47.2,13.5)))*14347.3);
      diffuseColor.rgb=mix(diffuseColor.rgb*(1.+(tone-.5)*.26*fade),vec3(.49,.39,.29),max(joint.x,joint.y)*fade*.58);
    }
    if(abs(surface+7.)<.25){
      float ix=(boxPos.z+.5)*22.;
      float tint=fract(sin(floor(ix)*32.3)*875.91);
      diffuseColor.rgb=mix(vec3(.1,.21,.29),vec3(.91,.47,.18),tint);
      if(fract(ix)<.09)diffuseColor.rgb*=.14;
      if(abs(abs(boxPos.y)-.36)<.024)diffuseColor.rgb=vec3(.88,.65,.31);
    }
    if(abs(surface+4.)<.25){
      vec2 q=boxPos.xz;
      float edge=max(abs(q.x),abs(q.y));
      vec2 tile=abs(fract(q*vec2(6.,9.)+.5)-.5);
      float diamond=abs(tile.x+tile.y-.32);
      float line=1.-smoothstep(.028,.048,diamond);
      if(edge>.406)line=step(.44,edge)-step(.472,edge);
      diffuseColor.rgb=mix(vec3(.55,.32,.16),vec3(.085,.036,.02),line);
    }
    if(abs(surface+5.)<.25)diffuseColor.rgb*=.87+.22*fract(sin(dot(floor(boxPos*230.),vec3(17.,83.,31.)))*4153.);
    if(surface>0.) diffuseColor.rgb*=vec3(.35,.53,.72);
  `).replace('#include <normal_fragment_begin>',`
    #include <normal_fragment_begin>
    // Round the shading at panel edges without adding tessellation.
    if(detail && abs(surface+2.)<.25){
      vec3 d=(.5-abs(boxPos))*boxSize;
      float inset=max(min(d.x,d.y),min(max(d.x,d.y),d.z));
      vec3 dx=dFdx(vViewPosition),dy=dFdy(vViewPosition);
      float roll=clamp(1.-inset/.042,0.,1.);
      normal=normalize(normal-.38*roll*(normalize(dx)*dFdx(inset)/max(length(dx),.0001)+normalize(dy)*dFdy(inset)/max(length(dy),.0001)));
    }
  `).replace('#include <opaque_fragment>',`
    if(detail && abs(surface+3.)<.25){
      vec3 ray=reflect(-normalize(vViewPosition),normal);
      float sky=smoothstep(-.45,.4,(vec4(ray,0.)*viewMatrix).y);
      outgoingLight=mix(outgoingLight,vec3(.38,.59,.76),.12+.42*sky);
    }
    if(abs(surface+6.)<.25){
      vec2 uv=boxPos.zy+.5;
      vec3 dusk=mix(vec3(.96,.32,.09),vec3(.05,.12,.27),uv.y);
      float ridge=.38+.09*sin(uv.x*8.)+.055*sin(uv.x*22.);
      if(length((uv-vec2(.65,.62))*vec2(1.85,1.))<.13)dusk=vec3(1.,.8,.42);
      if(uv.y<ridge)dusk=vec3(.082,.073,.12);
      if(uv.y<.22+.096*sin(uv.x*6.))dusk=vec3(.018,.025,.046);
      outgoingLight=dusk;
    }
    if(surface>1.) outgoingLight+=vec3(1.55,.64,.19)*(surface-1.);
    if(abs(surface+9.)<.25){
      float foam=smoothstep(.03,.26,steepness);
      float ripples=fieldNoise(worldPoint.xz*.8);
      outgoingLight=mix(vec3(.014,.101,.136),vec3(.29,.48,.51),.13+foam*.68+ .12*ripples);
    }
    if(abs(surface+1.)<.25 && useMirror && abs(worldPoint.y-waterY)<.015){
      vec4 clip=mirrorVP*vec4(worldPoint,1.);
      vec2 uv=clip.xy/clip.w*.5+.5;
      vec2 p=worldPoint.xz;
      float footprint=fwidth(p.y);
      float wave=(1.-smoothstep(.06,.32,footprint))*sin(p.y*8.+sin(p.x*2.))
        +(1.-smoothstep(.025,.14,footprint))*sin(dot(p,vec2(3.,17.)));
      float swell=sin(dot(p,vec2(.24,.71))+1.9*sin(p.x*.21+p.y*.09)+sin(p.y*.35))+.54*sin(dot(p,vec2(-.54,1.43))+sin(p.x*.4));
      wave+=swell*(1.-smoothstep(1.,5.,footprint));
      uv+=vec2(.0015,.004)*wave;
      float grazing=1.-abs(normalize(cameraPosition-worldPoint).y);
      vec3 sky=texture2D(reflected,clamp(uv,.002,.998)).rgb;
      outgoingLight=mix(outgoingLight*.39+vec3(.004,.039,.047),sky*vec3(.64,.84,.96),.15+.62*grazing*grazing)+.006*wave;
    }
    #include <opaque_fragment>
  `);
};
function reflectCanal(){
  optics.detail.value=quality!=='eco';
  optics.useMirror.value=false;
  if(quality==='eco'){if(reflection.width>1)reflection.setSize(1,1);return;}
  let height;
  for(const mesh of meshes.values()){
    if(mesh.userData.waterY!==undefined){height=mesh.userData.waterY;break;}
  }
  if(height===undefined || camera.position.y<=height)return;
  const width=quality==='high'?768:384;
  reflection.setSize(width,Math.max(1,Math.round(width/Math.max(.5,camera.aspect))));
  mirror.copy(camera);
  mirror.position.y=2*height-camera.position.y;
  mirror.up.set(0,-1,0);
  mirror.lookAt(target.x,2*height-target.y,target.z);
  mirror.updateMatrixWorld();
  optics.mirrorVP.value.multiplyMatrices(mirror.projectionMatrix,mirror.matrixWorldInverse);
  optics.waterY.value=height;
  const hidden=scene.children.filter(o=>o.visible && o!==root && !o.isLight && o!==key.target);
  const previous=renderer.getRenderTarget();
  try{
    for(const o of hidden)o.visible=false;
    optics.mirrorPass.value=true;
    optics.reflected.value=null;
    renderer.setRenderTarget(reflection);
    renderer.render(scene,mirror);
    optics.useMirror.value=true;
  }finally{
    renderer.setRenderTarget(previous);
    optics.reflected.value=reflection.texture;
    optics.mirrorPass.value=false;
    for(const o of hidden)o.visible=true;
  }
}
const matrices=new THREE.Object3D();
const yawAxis=new THREE.Vector3(0,1,0);
const euler=new THREE.Euler();
const yawQ=new THREE.Quaternion();
const degrees=Math.PI/180;
let revision=0,objects={},stats={},catalog=[],pickedType='condenser',category='All',selected=null,placing=false,snap=true;
const meshes=new Map();
const selectedBounds=new Map();
const selection=new Set();
let additive=false,recipeId=null;
function groupBounds(){
  if(!selection.size)return null;
  const box=new THREE.Box3();
  for(const id of selection)box.union(boundsOf(id));
  return box;
}
function pivotPoint(){
  const point=new THREE.Vector3();
  for(const id of selection)point.add(new THREE.Vector3(...objects[id].position));
  return point.divideScalar(selection.size||1);
}
function transform(values){
  return {op:'transform',ids:[...selection],...values};
}
let queuedFrame=0, serial=Promise.resolve();
let cameraSlot='overlook';
let ready=false,pendingEdits=0,polling=false;

function msg(s){$('status').textContent=s;}
// Keep a single draw per batch. The prefix contains each object's largest
// primitive, followed by detail in decreasing size. Regional Eco can skip
// subpixel batches while leaving their selection and scene records intact.
function adaptDetail(){
  const unitsPerPixel=2*Math.tan(camera.fov*degrees*.5)/Math.max(1,renderer.domElement.height);
  for(const mesh of meshes.values()){
    const sizes=mesh.userData.sizes;
    const roomScale=mesh.userData.roomScale;
    if(roomScale&&quality!=='high'&&!drag&&!handleDrag&&!motion){
      const sphere=mesh.boundingSphere;
      const distance=camera.position.distanceTo(sphere.center)-sphere.radius;
      const threshold=(quality==='eco'?32:70)*roomScale;
      mesh.userData.distant=distance>threshold*(mesh.userData.distant ? .92 : 1.08);
      if(mesh.userData.distant){mesh.count=0;continue;}
    }
    let lo=0,hi=sizes.length;
    if(quality==='eco' && !drag && !handleDrag){
      const sphere=mesh.boundingSphere;
      const cutoff=Math.max(0,camera.position.distanceTo(sphere.center)-sphere.radius)*unitsPerPixel*2;
      if(regionalView && !motion && !mesh.userData.terrain &&
         mesh.userData.waterY===undefined && mesh.userData.span<cutoff*.45 &&
         !mesh.userData.ids.includes(selected)){
        mesh.count=0;
        continue;
      }
      while(lo<hi){
        const mid=(lo+hi)>>>1;
        if(sizes[mid]>=cutoff)lo=mid+1;else hi=mid;
      }
      mesh.count=lo;
    }else mesh.count=hi;
  }
}
// Pool only the visible prefixes. Keep the source meshes for hit tests,
// editing and full quality captures. Refill only when membership changes.
const farPacks=new Map(), farClip=new THREE.Frustum(), farMatrix=new THREE.Matrix4();
function clearFarPacks(){
  for(const {mesh} of farPacks.values()){
    mesh.geometry.dispose();mesh.dispose();
  }
  farPacks.clear();
}
function renderRegional(){
  camera.updateMatrixWorld();
  farClip.setFromProjectionMatrix(farMatrix.multiplyMatrices(camera.projectionMatrix,camera.matrixWorldInverse));
  const groups=new Map(),hidden=[],active=[];
  try{
    for(const m of meshes.values()){
      const d=m.userData;
      if(!m.visible||m.material!==standard||d.terrain||d.waterY!==undefined||
         !m.frustumCulled||!geometries[d.shape]||camera.position.distanceTo(m.boundingSphere.center)-m.boundingSphere.radius<800)continue;
      m.visible=false;hidden.push(m);
      if(!m.count||!farClip.intersectsSphere(m.boundingSphere))continue;
      let group=groups.get(d.shape);
      if(!group)groups.set(d.shape,group={parts:[],count:0});
      group.parts.push(m);group.count+=m.count;
    }
    for(const [shape,{parts,count}] of groups){
      let pack=farPacks.get(shape);
      if(!pack||pack.mesh.instanceMatrix.count<count){
        if(pack){pack.mesh.geometry.dispose();pack.mesh.dispose();}
        const capacity=2**Math.ceil(Math.log2(count));
        const geometry=geometries[shape].clone();
        geometry.setAttribute('finish',new THREE.InstancedBufferAttribute(new Float32Array(capacity),1));
        const mesh=new THREE.InstancedMesh(geometry,standard,capacity);
        mesh.instanceColor=new THREE.InstancedBufferAttribute(new Float32Array(capacity*3),3);
        mesh.frustumCulled=false;
        farPacks.set(shape,pack={mesh,parts:[],counts:[]});
      }
      const {mesh}=pack;
      if(parts.length!==pack.parts.length||parts.some((m,i)=>m!==pack.parts[i]||m.count!==pack.counts[i])){
        let offset=0;
        const finish=mesh.geometry.attributes.finish;
        for(const m of parts){
          mesh.instanceMatrix.array.set(m.instanceMatrix.array.subarray(0,m.count*16),offset*16);
          mesh.instanceColor.array.set(m.instanceColor.array.subarray(0,m.count*3),offset*3);
          finish.array.set(m.geometry.attributes.finish.array.subarray(0,m.count),offset);
          offset+=m.count;
        }
        mesh.instanceMatrix.needsUpdate=mesh.instanceColor.needsUpdate=finish.needsUpdate=true;
        mesh.count=count;pack.parts=parts;pack.counts=parts.map(m=>m.count);
      }
      scene.add(mesh);active.push(mesh);
    }
    renderer.render(scene,camera);
  }finally{
    for(const m of active)scene.remove(m);
    for(const m of hidden)m.visible=true;
  }
}
let regionalView=false;
function render(){
  scene.fog.density=Math.min(regionalView ? .00029 : .016,.43/Math.max(1,camera.position.distanceTo(target)));
  adaptDetail();
  camera.lookAt(target);
  if(!scene.overrideMaterial)reflectCanal();
  if(regionalView&&quality==='eco'&&!motion&&!drag&&!handleDrag&&!scene.overrideMaterial&&!sectionPose)renderRegional();
  else renderer.render(scene,camera);
  positionHandles();
}
function invalidate(){
  if(!queuedFrame) queuedFrame=requestAnimationFrame(()=>{queuedFrame=0;render();});
}
function resize(){
  resolution();
  const w=view.clientWidth,h=view.clientHeight;
  if(w&&h){renderer.setSize(w,h,false);camera.aspect=w/h;camera.updateProjectionMatrix();invalidate();}
}
function showCounts(){
  if(!$('ai-panel').hidden)refreshPreview();
  $('revision').textContent='Revision '+revision;
  $('project-name').textContent=stats.project??'Scene';
  $('counts').textContent=(stats.objects??0).toLocaleString()+' objects · '+(stats.instances??0).toLocaleString()+' instances · '+(stats.batches??0)+' draw batches';
}
function applyBatch(key,batch,terrain){
  if(meshes.get(key)?.userData.signature===batch.signature)return;
  dropBatch(key);
  const glass=batch.shape==='pane';
  const mesh=buildMesh(batch,glass?loftGlass:standard,objects,terrain);
  mesh.castShadow=mesh.receiveShadow=!glass;
  if(key.endsWith('/decor')){
    mesh.userData.roomScale=batch.instances.reduce((s,o)=>Math.max(s,objects[o.id]?.scale||1),0);
  }
  root.add(mesh);meshes.set(key,mesh);
}
// Split the same terrain triangles used by the drainage solver at their banks.
// Vertices on the water surface use a reserved UV range, keeping one terrain draw.
function channelMesh(g,land){
  const streams=land?.streams;
  if(!streams?.length)return;
  const pos=Array.from(g.attributes.position.array),uv=Array.from(g.attributes.uv.array);
  const indices=[],wet=new Map(),edges=new Map(),span=100*land.scale,links=new Map();
  function vertex(x,y,z,water){
    const id=pos.length/3;
    pos.push(x,y,z);uv.push(water?-2:x+.5,.5-z);return id;
  }
  for(const [i,width,height] of streams){
    const y=height===0?-.08/land.scale:height;
    wet.set(i,{width,y,id:vertex(pos[3*i],y,pos[3*i+2],true)});
  }
  function bank(a,b){
    const key=a*land.heights.length+b;
    if(edges.has(key))return edges.get(key);
    const {width,y}=wet.get(a);
    const dx=pos[3*b]-pos[3*a],dz=pos[3*b+2]-pos[3*a+2];
    const t=Math.min(.48,width/(2*span*Math.hypot(dx,dz)));
    const x=pos[3*a]+dx*t,z=pos[3*a+2]+dz*t;
    const edge=[vertex(x,y,z,false),vertex(x,y,z,true)];
    uv[2*edge[0]+1]=-2;
    edges.set(key,edge);return edge;
  }
  const original=g.index.array;
  for(let k=0;k<original.length;k+=3){
    const tri=[original[k],original[k+1],original[k+2]];
    if(!tri.some(i=>wet.has(i))){indices.push(...tri);continue;}
    const dry=[],bed=[],water=[],banks=[];
    for(let j=0;j<3;j++){
      let a=tri[j],b=tri[(j+1)%3];
      const w=wet.get(a);
      if(w){bed.push(a);water.push(w.id);}else dry.push(a);
      if(!!w===wet.has(b))continue;
      const [edge,surface]=w?bank(a,b):bank(b,a);
      dry.push(edge);bed.push(edge);water.push(surface);banks.push(edge);
    }
    if(banks.length===2){
      for(const a of banks){
        if(!links.has(a))links.set(a,[]);
        links.get(a).push(banks[0]===a?banks[1]:banks[0]);
      }
    }
    for(const poly of [dry,bed,water])for(let j=2;j<poly.length;j++)indices.push(poly[0],poly[j-1],poly[j]);
  }
  // Relax both copies of a bank together. Tile edge endpoints remain fixed.
  const initial=pos.slice();
  for(let pass=0;pass<7;pass++){
    const prev=pos.slice();
    for(const [a,adj] of links){
      if(adj.length!==2)continue;
      const [b,c]=adj;
      const i=3*a;
      if(Math.max(Math.abs(initial[i]),Math.abs(initial[i+2]))>.49999)continue;
      for(const d of [0,2]){
        const mean=(prev[3*b+d]+prev[3*c+d])*.5;
        pos[i+3+d]=pos[i+d]=.36*prev[i+d]+.61*mean+.03*initial[i+d];
      }
    }
  }
  g.setIndex(indices);
  g.setAttribute('position',new THREE.Float32BufferAttribute(pos,3));
  g.setAttribute('uv',new THREE.Float32BufferAttribute(uv,2));
  g.deleteAttribute('normal');
}
function terrainGeometry(heights,land){
    const side=Math.sqrt(heights.length);
    const geometry=new THREE.PlaneGeometry(1,1,side-1,side-1);
    geometry.rotateX(-Math.PI/2);
    const positions=geometry.attributes.position;
    heights.forEach((y,i)=>positions.setY(i,y));
    channelMesh(geometry,land);
    const bake=land?.daylight;
    const sky=new Uint8Array(geometry.attributes.position.count).fill(255);
    if(bake)sky.set(bake);
    geometry.setAttribute('bakedSky',new THREE.BufferAttribute(sky,1,true));
    geometry.computeVertexNormals();
    // Shared normal for the two reflected gradients on either side of a seam.
    const normals=geometry.attributes.normal;
    for(let k=0;k<positions.count;k++){
      if(k%side===0||k%side===side-1)normals.setX(k,0);
      if(k<side||k>=positions.count-side)normals.setZ(k,0);
    }
    geometry.normalizeNormals();
    return geometry;
}

// Split only the coarse triangle touching each shared edge. The lateral tiles
// start 640 m before the fine grid, partway through a 100 m cell.
function stitchHorizon(g,id,source,terrain){
  const match=/^(.*)-far([013])$/.exec(id);
  const land=source[id];
  if(!match||land?.scale!==32||land.yaw||!land.mountain)return;
  const top=match[2]==='3',right=match[2]==='0';
  const axis=top?0:2,cross=2-axis,edge=top||!right?-.5:.5;
  const attrs=g.attributes, data={},pins=new Map(),seen=new Set();
  for(const name of Object.keys(attrs))data[name]=Array.from(attrs[name].array);
  for(let n=0;n<(top?5:4);n++){
    const tile=source[match[1]+'-range'+(top?3:n)+'-'+(top?n-2:right?-2:2)];
    if(tile?.scale!==6.4||tile.yaw||tile.heights?.length!==1089||
       tile.position[cross]!==land.position[cross]+edge*3840||
       tile.position[axis]!==land.position[axis]+640*n-(top?1280:640))continue;
    // Use the same builder for bank subdivisions, normals and baked lighting.
    const fine=rangeGeometry(tile.heights,tile,terrain),a=fine.attributes;
    for(let i=0;i<a.position.count;i++){
      const v=a.position.array.subarray(i*3,i*3+3);
      if(v[cross]!==-edge||a.uv.getX(i)===-2)continue;
      const u=(tile.position[axis]-land.position[axis]+640*v[axis]+1600)/100;
      if(seen.has(u))continue;
      seen.add(u);
      const cell=Math.floor(u),start=top?cell:cell*33+(right?32:0);
      const vertex=u===cell?start:data.position.length/3;
      if(u!==cell){
        if(!pins.has(start))pins.set(start,[]);
        pins.get(start).push({u,vertex});
      }
      const x=top?u/32-.5:edge,z=top?edge:u/32-.5;
      const y=(tile.position[1]-land.position[1]+6.4*v[1])/32;
      data.position[3*vertex]=x;data.position[3*vertex+1]=y;data.position[3*vertex+2]=z;
      data.uv[2*vertex]=x+.5;data.uv[2*vertex+1]=.5-z;
      data.bakedSky[vertex]=a.bakedSky.array[i];
      for(let d=0;d<3;d++)data.normal[3*vertex+d]=a.normal.array[i*3+d];
    }
    if(!terrain)fine.dispose();
  }
  if(!pins.size)return;
  const original=g.index.array,out=[];
  for(let i=0;i<original.length;i+=3){
    let split=false;
    for(let j=0;j<3;j++){
      let a=original[i+j],b=original[i+(j+1)%3],c=original[i+(j+2)%3];
      if(Math.abs(a-b)!==(top?1:33))continue;
      const path=pins.get(Math.min(a,b));
      if(!path)continue;
      path.sort((l,r)=>(l.u-r.u)*(b-a));
      for(const {vertex} of path){out.push(a,vertex,c);a=vertex;}
      out.push(a,b,c);split=true;break;
    }
    if(!split)out.push(original[i],original[i+1],original[i+2]);
  }
  g.setIndex(out);
  for(const [name,attr] of Object.entries(attrs)){
    g.setAttribute(name,new THREE.BufferAttribute(new attr.array.constructor(data[name]),attr.itemSize,attr.normalized));
  }
}

// One cache per synchronous scene build. Never retain geometry across edits
// or share GPU buffers between the live viewport and a temporary preview.
function rangeGeometry(heights,land,terrain){
  if(!terrain||land?.scale!==6.4||!land.mountain)return terrainGeometry(heights,land);
  const cached=terrain.get(land);
  if(cached)return cached;
  const geometry=terrainGeometry(heights,land);
  terrain.set(land,geometry);
  return geometry;
}

function buildMesh(batch,material,source=objects,terrain){

  let geometry=geometries[batch.shape];
  if(batch.heights){
    const id=batch.instances[0].id;
    geometry=rangeGeometry(batch.heights,source[id],terrain);
    stitchHorizon(geometry,id,source,terrain);
  }
  const mesh=new THREE.InstancedMesh(geometry,material,batch.instances.length);
  const finish=material===standard?new Float32Array(mesh.count):null;
  let waterY;
  const ids=[];
  const color=new THREE.Color();
  const sizes=new Float32Array(mesh.count);
  let instances=batch.instances;
  if(finish){
    const largest=new Map();
    const order=instances.map(o=>{
      const size=Math.max(...o.s);
      const entry={o,size};
      if(!largest.has(o.id)||largest.get(o.id).size<size)largest.set(o.id,entry);
      return entry;
    });
    for(const entry of largest.values())entry.size=Infinity;
    instances=order.sort((a,b)=>b.size-a.size).map(({o,size},i)=>{sizes[i]=size;return o;});
  }
  instances.forEach((o,i)=>{
    matrices.position.fromArray(o.p);
    matrices.scale.fromArray(o.s);
    euler.set(o.r[0]*degrees,o.r[1]*degrees,o.r[2]*degrees,'XYZ');
    matrices.quaternion.setFromEuler(euler);
    yawQ.setFromAxisAngle(yawAxis,o.yaw*degrees);
    matrices.quaternion.premultiply(yawQ);
    matrices.updateMatrix();
    mesh.setMatrixAt(i,matrices.matrix);mesh.setColorAt(i,color.set(o.color));
    if(finish){
      const type=source[o.id]?.prefab;
      if(batch.heights && source[o.id]?.mountain)finish[i]=-312;
      else if(batch.heights && (source[o.id]?.roads||source[o.id]?.woodland))finish[i]=-310;
      else if(batch.heights && source[o.id]?.streets)finish[i]=source[o.id].routes?.length?-210:(source[o.id].village?-100:-10)-source[o.id].streets;
      else if((type==='water-plane'||type==='ocean-plane'||type==='offshore-plane') && !o.r[0] && !o.r[2]){
        finish[i]=-1;waterY=o.p[1]+o.s[1]/2;
      }else if((type==='apartment-stack'||type==='twin-tower') && o.color==='#5e8a9a'){
        const n=Math.sin(o.p[0]*12.99+o.p[1]*78.23+o.p[2]*41.7)*43758.54;
        finish[i]=.5+Math.max(0,n-Math.floor(n)-.7)*5;
      }else if(o.color==='#395867'&&batch.shape==='box'&&Math.abs(o.s[2]-.052)<.0001)finish[i]=-3;
      else if(batch.shape==='box'&&o.color==='#b86148')finish[i]=-8;
      else if(batch.shape==='spines')finish[i]=-7;
      else if(o.color==='#364e69'&&batch.shape==='box')finish[i]=-6;
      else if(batch.shape==='woven')finish[i]=-4;
      else if(batch.shape==='cushion')finish[i]=-5;
      else if(o.color==='#ffc478')finish[i]=1.6;
      else if(!batch.heights && batch.shape==='box' && Math.min(...o.s)>.09 && Math.max(...o.s)>1)finish[i]=-2;
    }
    ids.push(o.id);
  });
  if(finish){
    if(!batch.heights)mesh.geometry=mesh.geometry.clone();
    mesh.geometry.setAttribute('finish',new THREE.InstancedBufferAttribute(finish,1));
  }
  const span=instances.reduce((m,o)=>Math.max(m,...o.s),0);
  mesh.userData={span,shape:batch.shape,terrain:!!batch.heights,waterY,signature:batch.signature,ids,instances,sizes};
  mesh.computeBoundingSphere();
  return mesh;
}
// A small mask per village follows actual door positions, including deletions.
function refreshVillage(mesh,land,source=objects){
  if(mesh.material===standard){
    const surface=document.createElement('canvas');
    // A uniform woodland mask needs just one texel, even on a 3.2 km tile.
    const uniform=land.woodland===1&&!land.roads?.length&&!land.parking?.length&&!land.circle;
    surface.width=surface.height=uniform?1:land.roads?Math.min(1536,Math.max(512,Math.ceil(land.scale*1000))):Math.min(1024,Math.max(128,(land.streets||8)*80));
    mesh.material=standard.clone();
    const lo=Math.min(...land.heights),hi=Math.max(...land.heights);
    const climate=new THREE.Vector4(['auto','temperate','desert','alpine','snow','volcanic'].indexOf(land.biome||'auto'),
      land.position[1]+lo*land.scale,1/Math.max(.01,(hi-lo)*land.scale),land.snow_line??.54);
    mesh.material.onBeforeCompile=shader=>{standard.onBeforeCompile(shader);shader.uniforms.climate={value:climate};shader.uniforms.seaside={value:land.seaside?1:0};};
    mesh.material.map=new THREE.CanvasTexture(surface);
  }
  const map=mesh.material.map,ctx=map.image.getContext('2d',{willReadFrequently:true});
  const n=map.image.width,size=100*land.scale,cell=n/land.streets;
  ctx.fillStyle='black';ctx.fillRect(0,0,n,n);
  ctx.strokeStyle='white';ctx.lineWidth=Math.max(1,n*1.24/size);ctx.lineCap='round';
  if(land.roads||land.woodland){
    // Blue stores woodland cover. Red and green encode paved and dirt surfaces.
    const edge=(land.woodland||0)*n;
    const wash=ctx.createLinearGradient(edge-0.12*n,0,edge+0.02*n,0);
    wash.addColorStop(0,'#0000ff');wash.addColorStop(1,'#000000');
    ctx.fillStyle=land.woodland===1?'#0000ff':land.woodland?wash:'black';
    ctx.fillRect(0,0,n,n);
    if(land.streets&&land.roads?.length){
      const prefix=land.id.slice(0,-6);
      for(let row=0;row<land.streets;row++)for(let col=0;col<land.streets;col++){
        if(row%3===1||col/land.streets<(land.woodland||0))continue;
        const lot=source[prefix+col+'-'+row];
        const open=!lot||lot.prefab==='small-tree';
        const green=land.greenery??.35;
        ctx.fillStyle=open?'#0000dc':'rgb(0,0,'+Math.round(20+140*green)+')';
        ctx.fillRect((col+.015)*cell,(row+.06)*cell,.97*cell,.88*cell);
      }
    }
    ctx.lineJoin='round';
    ctx.lineCap='butt';
    // Draw the access apron beneath all sidewalks and asphalt.
    for(const {kind,points,width} of land.roads||[]){
      if(kind!=='trail')continue;
      ctx.save();ctx.lineCap='round';ctx.strokeStyle='#00ff00';
      for(let i=1;i<points.length;i++){
        ctx.beginPath();ctx.moveTo(points[i-1][0]*n,points[i-1][1]*n);
        ctx.lineTo(points[i][0]*n,points[i][1]*n);
        ctx.lineWidth=width*n/size*(1+.64*Math.exp(1-i));ctx.stroke();
      }
      ctx.restore();
    }
    const mouths=(land.roads||[]).filter(r=>r.kind==='trail').map(r=>r.points[0]);
    const paved=(land.roads||[]).filter(r=>r.kind!=='trail').sort((a,b)=>a.width-b.width);
    for(const shoulder of [true,false]){
      for(const {kind,points,width} of paved){
        const border=kind==='alley'?.18:kind==='highway'?1.1:Math.min(2.1,cell*size/n*.15);
        ctx.beginPath();for(const [x,z] of points)ctx.lineTo(x*n,z*n);
        ctx.lineWidth=Math.max(1,(width+(shoulder?border*2:0))*n/size);
        ctx.strokeStyle=shoulder?'#630000':kind==='alley'?'#b40000':'#ff0000';
        ctx.stroke();
        const [x,z]=points[0];
        if(mouths.some(([u,v])=>u===x&&v===z)){
          ctx.beginPath();ctx.arc(x*n,z*n,ctx.lineWidth/2,0,2*Math.PI);
          ctx.fillStyle=ctx.strokeStyle;ctx.fill();
        }
      }
    }
    for(const lot of land.parking||[]){
      const u=n/size,b=lot.bay*n,w=b*lot.bays;
      ctx.save();ctx.translate(lot.x*n,lot.z*n);ctx.scale(1,lot.dir);
      ctx.fillStyle='#dc0000';ctx.fillRect(-w/2-.32*u,-5.45*u,w+.64*u,10.9*u);
      ctx.fillRect(-2.35*u,5*u,4.7*u,Math.abs(lot.front-lot.z)*n-5*u);
      ctx.fillStyle='#ffff00';
      for(let k=0;k<=lot.bays;k++)ctx.fillRect(-w/2+k*b-.06*u,-5.14*u,.12*u,5*u);
      ctx.fillRect(-w/2,-5.14*u,w,.12*u);ctx.restore();
    }
    if(land.circle){
      const [x,z,r]=land.circle;
      for(const [factor,color] of [[1,'#ff0000'],[.52,'#ffff00'],[.49,'#660000'],[.39,'#0000ff']]){
        ctx.fillStyle=color;ctx.beginPath();ctx.arc(x*n,z*n,r*n*factor,0,Math.PI*2);ctx.fill();
      }
    }
    for(const road of land.roads||[])paintStreet(ctx,road,n,size);
    map.needsUpdate=true;
    return;
  }
  const routes=land.routes;
  if(routes){
    ctx.lineJoin='round';
    ctx.lineWidth=n*1.18/size;ctx.strokeStyle='#e94200';
  }
  const prefix=land.id.slice(0,-6);
  const a=land.yaw*degrees;
  for(const id of Object.keys(source).filter(id=>id.startsWith(prefix)).sort()){
    const o=source[id];
    const match=/^(\d+)-(\d+)$/.exec(o.id.slice(prefix.length));
    if(!match)continue;
    const entrance={'village-cottage':[-1.66,-4.22],'corner-shop':[3,-2.5],'courtyard-house':[0,-4.4],'row-house':[-1.3,-4]}[o.prefab];
    if(!entrance)continue;
    if(o.variant>=12)entrance[0]*=-1;
    const angle=o.yaw*degrees;
    const x=o.position[0]-land.position[0]+o.scale*(Math.cos(angle)*entrance[0]+Math.sin(angle)*entrance[1]);
    const z=o.position[2]-land.position[2]+o.scale*(Math.cos(angle)*entrance[1]-Math.sin(angle)*entrance[0]);
    const u=(.5+(x*Math.cos(a)-z*Math.sin(a))/size)*n;
    const v=(.5+(x*Math.sin(a)+z*Math.cos(a))/size)*n;
    if(routes){
      const line=routes[+match[2]];
      if(!line)continue;
      let best=Infinity,end;
      for(let k=1;k<line.length;k++){
        const [px,py]=line[k-1],dx=line[k][0]-px,dy=line[k][1]-py;
        const t=THREE.MathUtils.clamp(((u/n-px)*dx+(v/n-py)*dy)/Math.max(.000001,dx*dx+dy*dy),0,1);
        const x=n*(px+t*dx),y=n*(py+t*dy),d=Math.hypot(x-u,y-v);
        if(d<best){best=d;end=[x,y];}
      }
      if(end&&best>0&&best<20*n/size){
        const stop=Math.max(0,1-(+match[2]===0?1.65:1.1)*n/(size*best));
        ctx.beginPath();ctx.moveTo(u,v);ctx.lineTo(u+(end[0]-u)*stop,v+(end[1]-v)*stop);ctx.stroke();
      }
      continue;
    }
    const road=(3*Math.floor(+match[2]/3)+1.5)*cell;
    if(road>n||Math.abs(v-road)>1.5*cell)continue;
    ctx.beginPath();ctx.moveTo(u,v);
    ctx.quadraticCurveTo(u,(v+road)/2,(+match[1]+.5)*cell,road);ctx.stroke();
  }
  // Paths go under shoulders, and every road surface goes over every shoulder.
  // This keeps branch ends and footpath caps out of the carriageway.
  if(routes){
    for(const [grow,color] of [[.56,'#b96800'],[0,'#ffdf00']]){
      for(const [i,line] of routes.entries()){
        ctx.beginPath();
        for(const [x,z] of line)ctx.lineTo(x*n,z*n);
        ctx.strokeStyle=color;
        ctx.lineWidth=n*((i===0?3.65:2.55)+grow)/size;
        ctx.stroke();
      }
    }
  }
  map.needsUpdate=true;
}
function dropBatch(key){
  const m=meshes.get(key);
  if(!m)return;
  if(m.material!==loftGlass){
    if(m.material!==standard){m.material.map?.dispose();m.material.dispose();}
    m.geometry.dispose();
  }
  m.removeFromParent();m.dispose();meshes.delete(key);
}
function rebuild(w){
  stopMotion();
  revision=w.revision;objects=w.objects;stats=w.stats;
  for(const key of meshes.keys()) if(!(key in w.batches))dropBatch(key);
  const terrain=new Map();
  for(const [key,b] of Object.entries(w.batches))applyBatch(key,b,terrain);
  refresh(w);
}
function diff(w){
  if(w.revision<=revision)return;
  if(w.revision!==revision+1){run(reload);return}
  stopMotion();
  revision=w.revision;stats=w.stats;
  for(const id of w.diff.removed)delete objects[id];
  Object.assign(objects,w.diff.objects);
  for(const key of w.diff.removed_batches)dropBatch(key);
  const terrain=new Map();
  for(const [key,b] of Object.entries(w.diff.batches))applyBatch(key,b,terrain);
  refresh(w);
}
// Reflected height fields join at exactly the same edge samples. Background
// instances are render-only, never part of selection, persistence or MCP edits.
const surroundings=new THREE.Group();
scene.add(surroundings);
function clearContext(group){
  if(group.userData.surface){group.userData.surface.map.dispose();group.userData.surface.dispose();delete group.userData.surface;}
  for(const m of group.children){if(m.userData.ownGeometry)m.geometry.dispose();m.dispose();}
  group.clear();
}
function extendWorld(group,items,source){
  clearContext(group);
  const all=Array.from(items),grounds=all.filter(m=>m.userData.terrain);
  if(group.parent===scene)regionalView=grounds.some(m=>source[m.userData.ids[0]]?.scale>=32);
  if(grounds.length!==1)return;
  const ground=grounds[0],land=source[ground.userData.ids[0]];
  if(!land||!(land.roads||land.woodland||land.village)||land.yaw||!land.id.endsWith('-ground'))return;
  const prefix=land.id.slice(0,-6),span=100*land.scale,[x,,z]=land.position;
  const matrix=new THREE.Matrix4(),offset=new THREE.Matrix4(),color=new THREE.Color();
  let outer=ground.material;
  if(land.circle){
    const temp={material:standard};
    refreshVillage(temp,{...land,circle:null},source);
    outer=group.userData.surface=temp.material;
  }
  // One terrain draw per reflection parity, sharing the live map and geometry.
  for(const sx of [-1,1])for(const sz of [-1,1]){
    const tiles=[];
    for(let i=-3;i<=3;i++)for(let j=-3;j<=3;j++){
      if(!(i||j)||(i%2?-1:1)!==sx||(j%2?-1:1)!==sz)continue;
      tiles.push([i,j]);
    }
    const terrain=new THREE.InstancedMesh(ground.geometry.clone(),outer,tiles.length);
    const values=new Float32Array(tiles.length).fill(ground.geometry.attributes.finish.getX(0));
    if(!land.mountain&&(land.roads||land.woodland))tiles.forEach(([i,j],k)=>{
      const ring=Math.max(Math.abs(i),Math.abs(j));
      if(ring===2)values[k]=-320-(i===2?1:i===-2?2:0)-(j===2?3:j===-2?6:0);
      if(ring>2)values[k]=-330;
    });
    terrain.geometry.setAttribute('finish',new THREE.InstancedBufferAttribute(values,1));
    terrain.scale.set(sx,1,sz);
    ground.getColorAt(0,color);
    tiles.forEach(([i,j],k)=>{
      ground.getMatrixAt(0,matrix);
      matrix.premultiply(offset.makeTranslation(sx*(x+i*span)-x,0,sz*(z+j*span)-z));
      terrain.setMatrixAt(k,matrix);terrain.setColorAt(k,color);
    });
    terrain.userData.ownGeometry=true;terrain.receiveShadow=true;
    group.add(terrain);
  }
  for(const m of all){
    const k=m.userData.ids.indexOf(prefix+'water');
    if(k<0)continue;
    const geom=m.geometry.clone();
    geom.setAttribute('finish',new THREE.InstancedBufferAttribute(new Float32Array(8).fill(-1),1));
    const water=new THREE.InstancedMesh(geom,m.material,8);
    water.userData.ownGeometry=true;
    let index=0;
    for(let i=-1;i<=1;i++)for(let j=-1;j<=1;j++){
      if(!i&&!j)continue;
      m.getMatrixAt(k,matrix);m.getColorAt(k,color);
      matrix.scale(new THREE.Vector3(i?3:1,1,j?3:1));
      matrix.premultiply(offset.makeTranslation(i*span*2,0,j*span*2));
      water.setMatrixAt(index,matrix);water.setColorAt(index++,color);
    }
    group.add(water);
  }
  // Keep whole silhouettes near the seam. Discard tiny fittings at distance.
  const totals=new Map();
  for(const m of all)if(m!==ground)m.userData.instances.forEach(({id,s})=>{
    if(!['water-plane','quay-apron','quay-crane','cargo-container','harbor-tug','finger-dock'].includes(source[id]?.prefab)&&id.startsWith(prefix)&&Math.max(...s)>.55)totals.set(id,(totals.get(id)||0)+1);
  });
  for(let i=-1;i<=1;i++)for(let j=-1;j<=1;j++){
    if(!i&&!j)continue;
    const sx=i?-1:1,sz=j?-1:1;
    const distance=id=>{
      const [px,,pz]=source[id].position;
      return Math.hypot(i*span+sx*(px-x),j*span+sz*(pz-z));
    };
    const keep=new Set();
    let budget=2200;
    for(const id of [...totals.keys()].sort((a,b)=>distance(a)-distance(b))){
      if(distance(id)>span*1.38||totals.get(id)>budget)continue;
      budget-=totals.get(id);keep.add(id);
    }
    for(const m of all){
      if(m===ground)continue;
      const chosen=[];
      m.userData.instances.forEach(({id,s},k)=>{if(keep.has(id)&&Math.max(...s)>.55)chosen.push(k);});
      if(!chosen.length)continue;
      const g=m.geometry.clone();
      g.setAttribute('finish',new THREE.InstancedBufferAttribute(Float32Array.from(chosen,k=>m.geometry.attributes.finish.getX(k)),1));
      const far=new THREE.InstancedMesh(g,m.material,chosen.length);
      far.userData.ownGeometry=true;
      far.scale.set(sx,1,sz);far.position.set(x*(1-sx)+i*span,0,z*(1-sz)+j*span);
      chosen.forEach((index,k)=>{
        m.getMatrixAt(index,matrix);m.getColorAt(index,color);
        far.setMatrixAt(k,matrix);far.setColorAt(k,color.multiplyScalar(.88+.06*(i-j)));
      });
      group.add(far);
    }
  }
}

function refresh(w){
  clearFarPacks();
  if(sectionPose)refreshSectionCaps();
  const region=new THREE.Box3();
  for(const mesh of meshes.values()){
    if(!mesh.userData.terrain)continue;
    const land=objects[mesh.userData.ids[0]];
    if(land.village||land.roads||land.woodland)refreshVillage(mesh,land);
    const r=50*land.scale;
    region.expandByPoint(new THREE.Vector3(land.position[0]-r,land.position[1],land.position[2]-r));
    region.expandByPoint(new THREE.Vector3(land.position[0]+r,land.position[1],land.position[2]+r));
  }
  extendWorld(surroundings,meshes.values(),objects);
  const extent=region.isEmpty()?34:Math.min(240,Math.max(34,region.getSize(new THREE.Vector3()).length()*.57));
  if(region.isEmpty())key.target.position.set(0,2,13);else region.getCenter(key.target.position);
  key.position.set(-28,32,-15).multiplyScalar(extent/34).add(key.target.position);
  Object.assign(key.shadow.camera,{left:-extent,right:extent,top:extent,bottom:-extent,far:extent*3.2});
  key.shadow.camera.updateProjectionMatrix();
  renderer.shadowMap.needsUpdate=true;
  for(const id of selection)if(!Object.hasOwn(objects,id))selection.delete(id);
  selected=[...selection].at(-1)??null;
  renderRecipes(w.recipes??[]);
  const keepMoving=tool==='move'&&selection.size>0;
  resetTools();
  if(keepMoving)setTool('move');
  $('undo').disabled=!w.undo;$('redo').disabled=!w.redo;
  selectedBounds.clear();
  if(!objects[selected])selected=null;
  showCounts();renderObjectList();properties();highlightSelection();invalidate();
}
async function api(url,body){
  const response=await fetch(url,body===undefined?undefined:{
    method:'POST',headers:{'Content-Type':'application/json','X-Speedrun-Maker':'1'},body:JSON.stringify(body)
  });
  const data=await response.json();
  if(!response.ok)throw Object.assign(new Error(data.error??'Request failed'),{status:response.status});
  return data;
}
async function reload(){rebuild(await api('/api/scene'));}
function perform(kind,ops,expected){
  pendingEdits++;
  const operation=serial.then(async()=>{
    if(expected!==undefined&&expected!==revision)throw Error("Scene changed. Preview again.");
    const payload=kind==='edit'?{base_revision:revision,ops}:{base_revision:revision};
    try{
      const w=await api('/api/'+kind,payload);
      diff(w);
      msg('Saved revision '+revision+' · '+Math.round(w.commit_ms)+' ms engine commit');
      return w;
    }catch(err){
      if(err.status===409)await reload();
      msg(err.message);throw err;
    }
  });
  serial=operation.catch(()=>{});
  return operation.finally(()=>{pendingEdits--;});
}
const change=ops=>perform('edit',ops);
function run(fn){Promise.resolve().then(fn).catch(e=>msg(e.message));}
function select(id,toggle=false){
  cancelHandle();
  if(tool==='snap' && selected && id && id!==selected){
    $('destination').value=id;
    previewDraft();
    return;
  }
  if(['array','snap','stamp','blocks'].includes(tool))resetTools();
  if(!toggle)selection.clear();
  if(id&&Object.hasOwn(objects,id)){
    if(toggle&&selection.has(id))selection.delete(id);
    else selection.add(id);
  }
  selected=[...selection].at(-1)??null;
  if(!panel.hidden){$('scope').value=selected?'object':'scene';refreshPreview();}
  renderObjectList();properties();highlightSelection();invalidate();
  const row=[...$('object-list').children].find(item=>item.textContent===selected);
  if(row)row.scrollIntoView({block:'nearest'});
}
function boundsOf(id){
  if(selectedBounds.has(id))return selectedBounds.get(id);
  const o=objects[id],model=catalog.find(p=>p.id===o?.prefab);
  if(!o)return null;
  if(!model){
    const box=new THREE.Box3(),m=new THREE.Matrix4();
    for(const mesh of meshes.values()){
      mesh.userData.ids.forEach((key,i)=>{
        if(key!==id)return;
        mesh.getMatrixAt(i,m);
        box.union(new THREE.Box3(new THREE.Vector3(-.5,-.5,-.5),new THREE.Vector3(.5,.5,.5)).applyMatrix4(m));
      });
    }
    if(box.isEmpty())return null;
    selectedBounds.set(id,box);return box;
  }
  const box=new THREE.Box3();
  const a=o.yaw*degrees,c=Math.cos(a),s=Math.sin(a);
  for(let i=0;i<8;i++){
    const [x,y,z]=[0,1,2].map(k=>(i&(1<<k)?model.bounds.max[k]:model.bounds.min[k])*o.scale);
    box.expandByPoint(new THREE.Vector3(c*x+s*z+o.position[0],y+o.position[1],c*z-s*x+o.position[2]));
  }
  if(o.heights?.length){
    box.min.y=o.position[1]+Math.min(...o.heights)*o.scale;
    box.max.y=o.position[1]+Math.max(...o.heights)*o.scale;
  }
  selectedBounds.set(id,box);return box;
}
function highlightSelection(){
  const box=groupBounds();
  highlight.visible=Boolean(box);
  if(box)highlight.box.copy(box);
}
function button(text,name,fn){
  const b=document.createElement('button');b.type='button';b.className=name;b.textContent=text;
  b.addEventListener('click',fn);return b;
}
let searchVersion=0;
const thumbnails=new Map();
async function renderLibrary(){
  const version=++searchVersion;
  const q=$('library-search').value.trim().toLowerCase();
  const available=catalog.filter(m=>category==='All'||m.category===category);
  let rows=available.filter(m=>!q||(m.name+' '+m.id+' '+m.category).toLowerCase().includes(q));
  if(q && (!rows.length || q.length<=2)){
    const results=await api('/api/search?limit=24&q='+encodeURIComponent(q));
    if(version!==searchVersion)return;
    const ranked=results.matches.filter(m=>m.kind==='prefab').map(m=>available.find(x=>x.id===m.id)).filter(Boolean);
    if(ranked.length)rows=ranked;
  }
  const frag=document.createDocumentFragment();
  for(const m of rows){
    const b=button('','asset',()=>choose(m.id));
    b.setAttribute('aria-pressed',String(pickedType===m.id));
    let mark=thumbnails.get(m.id);
    if(!mark){
      mark=new Image(52,52);
      mark.alt='';
      mark.loading='lazy';
      mark.src='/api/thumbnail?id='+encodeURIComponent(m.id);
      thumbnails.set(m.id,mark);
    }
    const detail=document.createElement('span'),name=document.createElement('b'),count=document.createElement('small');
    name.textContent=m.name;count.textContent=m.parts+' primitives';
    detail.append(name,count);b.append(mark,detail);frag.append(b);
  }
  if(!rows.length){
    const empty=document.createElement('p');
    empty.textContent='No matches. Try another term or category.';
    frag.append(empty);
  }
  $('asset-list').replaceChildren(frag);
  $('catalog-count').textContent=rows.length;
}
function renderCategories(){
  const list=['All',...new Set(catalog.map(x=>x.category))];
  $('categories').replaceChildren(...list.map(c=>{
    const count=c==='All'?catalog.length:catalog.filter(m=>m.category===c).length;
    return new Option((c==='All'?'All models':c)+' ('+count+')',c);
  }));
  $('categories').onchange=e=>{
    category=e.target.value;
    $('asset-list').scrollTop=0;
    run(renderLibrary);
  };
}
function renderObjectList(){
  const q=$('object-search').value.trim().toLowerCase();
  const rows=Object.values(objects).filter(o=>(o.id+' '+o.prefab).toLowerCase().includes(q));
  const first=rows.slice(0,100);
  if(objects[selected]&&!first.some(x=>x.id===selected)&&!q)first.unshift(objects[selected]);
  const bs=first.map(o=>{
    const b=button(o.id,'object-row',e=>select(o.id,additive||e.shiftKey||e.ctrlKey||e.metaKey));
    b.title=o.prefab;
    b.setAttribute('aria-pressed',String(selection.has(o.id)));return b;
  });
  if(rows.length>100){const hint=document.createElement('p');hint.className='pane-foot';hint.textContent='Search '+rows.length.toLocaleString()+' objects';bs.push(hint);}
  $('object-list').replaceChildren(...bs);
}
function properties(){
  const o=objects[selected];
  $('chosen').textContent=selection.size+' selected';
  $('group-controls').hidden=selection.size<2;
  $('properties').hidden=!o||selection.size>1;$('empty-selection').hidden=Boolean(o);
  if(!o)return;
  $('room-view').hidden=!/^bay-(entry|window|balcony|store|glass|louver)$/.test(o.prefab)||o.variant==null;
  $('room-view').textContent='View inside';
  $('mb-edit').hidden=catalog.some(x=>x.id===o.prefab);
  $('object-id').textContent=o.id;
  $('object-type').textContent=catalog.find(x=>x.id===o.prefab)?.name??o.prefab;
  for(const [i,k] of ['px','py','pz'].entries()) $(k).value=Number(o.position[i].toFixed(3));
  $('yaw').value=Number(o.yaw.toFixed(2));$('scale').value=Number(o.scale.toFixed(3));
  $('paint').value=o.color??'#718084';
}
let sectionPose=null,sectionCaps=null;
function refreshSectionCaps(){
  if(sectionCaps){scene.remove(sectionCaps);sectionCaps.material.dispose();sectionCaps.dispose();sectionCaps=null;}
  if(!sectionPose)return;
  const slices=[],matrix=new THREE.Matrix4(),pos=new THREE.Vector3(),rot=new THREE.Quaternion(),size=new THREE.Vector3();
  const {prefix,cut}=sectionPose;
  for(const mesh of meshes.values()){
    if(mesh.material!==standard)continue;
    mesh.userData.ids.forEach((id,i)=>{
      if(!id.startsWith(prefix))return;
      mesh.getMatrixAt(i,matrix);matrix.decompose(pos,rot,size);
      if(size.y<1.8||Math.abs(pos.y-cut)>=size.y/2||Math.abs(rot.x)+Math.abs(rot.z)>.001)return;
      pos.y=cut-.009;size.y=.014;
      slices.push(matrix.compose(pos,rot,size).clone());
    });
  }
  if(!slices.length)return;
  sectionCaps=new THREE.InstancedMesh(geometries.box,new THREE.MeshBasicMaterial({color:'#433932'}),slices.length);
  slices.forEach((m,i)=>sectionCaps.setMatrixAt(i,m));
  scene.add(sectionCaps);
}
function section(id,floor=1,column=0){
  if(id==='off'){
    renderer.clippingPlanes=[];
    if(sectionPose){camera.position.copy(sectionPose.eye);target.copy(sectionPose.aim)}
    sectionPose=null;refreshSectionCaps();renderer.shadowMap.enabled=quality!=='eco';invalidate();return;
  }
  const a=objects[id+'-'+floor+'-'+column], b=objects[id+'-'+floor+'-'+(column+1)];
  if(!Number.isInteger(floor)||!Number.isInteger(column)||!a||!b||!objects[id+'-hall-'+floor+'-'+column])throw Error('Use section wing 1 0 for a floor and its first two bays.');
  sectionPose??={eye:camera.position.clone(),aim:target.clone()};
  const y=a.position[1];
  sectionPose.prefix=id+'-';sectionPose.cut=y+2.28;
  renderer.clippingPlanes=[new THREE.Plane(new THREE.Vector3(0,-1,0),sectionPose.cut)];
  renderer.shadowMap.enabled=false;
  refreshSectionCaps();
  target.fromArray(a.position).lerp(new THREE.Vector3(...b.position),.5);
  target.y+=.55;
  const yaw=a.yaw*degrees;
  camera.position.copy(target).add(new THREE.Vector3(-Math.sin(yaw)*4.2,Math.max(10,14/camera.aspect),-Math.cos(yaw)*4.2));
  invalidate();msg('Level '+floor+' · Section through bays '+column+' and '+(column+1)+' · section off to restore');
}
function preset(name){
  if(sectionPose)section('off');
  cameraSlot=name;
  if(name==='street'){camera.position.set(-5.2,3.3,-10);target.set(0,2.9,12);}
  else if(name==='top'){camera.position.set(0,56,3.5);target.set(0,0,6);}
  else{camera.position.set(-4.3,12.8,-19.5);target.set(0,3,12);}
  for(const b of document.querySelectorAll('[data-view]'))b.setAttribute('aria-pressed',String(b.dataset.view===name));
  invalidate();
}
function frame(){
  const box=groupBounds();
  if(!box){preset(cameraSlot);return;}
  const next=box.getCenter(new THREE.Vector3());
  const span=Math.max(...box.getSize(new THREE.Vector3()).toArray(),1);
  const dir=camera.position.clone().sub(target).normalize();
  target.copy(next);camera.position.copy(next).addScaledVector(dir,span*1.55);
  invalidate();
}
function choose(id){
  resetTools();
  if(!catalog.some(m=>m.id===id))throw Error('Unknown model: '+id);
  pickedType=id;placing=true;stage.classList.add('placing');
  const t=$('placement');t.hidden=false;t.textContent='Place '+catalog.find(m=>m.id===id).name+' · click the ground · Esc to cancel';
  renderLibrary();
}
function cancelPlacement(){placing=false;ghost.visible=false;stage.classList.remove('placing');$('placement').hidden=true;invalidate();}
function unique(name){
  const base=name.slice(0,40);
  let i=1;
  while(objects[base+'-'+i]||Object.keys(objects).some(k=>k.startsWith(base+'-'+i+'-')))i++;
  return base+'-'+i;
}
function ground(e){
  const box=renderer.domElement.getBoundingClientRect();
  pointer.set(2*(e.clientX-box.left)/box.width-1,1-2*(e.clientY-box.top)/box.height);
  cameraRay.setFromCamera(pointer,camera);
  const at=cameraRay.ray.intersectPlane(groundPlane,new THREE.Vector3());
  if(!at||at.length()>500)return null;
  for(const axis of ['x','z'])at[axis]=snap?Math.round(at[axis]*4)/4:Number(at[axis].toFixed(3));
  return at;
}
function addObject(type,position,id=unique(type)){return {op:'add',object:{id,prefab:type,position}};}
async function placeHere(position){
  const op=addObject(pickedType,position);
  await change([op]);select(op.object.id);
}
function duplicate(){
  if(!selected)throw Error('Select an object first.');
  if(selection.size>256)throw Error('Duplicate up to 256 objects at once.');
  const prefix=unique(objects[selected].prefab);
  const ops=[...selection].map((id,i)=>({op:'duplicate',id,new_id:selection.size===1?prefix:prefix+'-'+i,offset:[1.3,0,.5]}));
  return change(ops).then(()=>{
    selection.clear();
    for(const op of ops.slice(0,-1))selection.add(op.new_id);
    select(ops.at(-1).new_id,true);
  });
}
function remove(){
  if(!selected)throw Error('Select an object first.');
  return change([...selection].map(id=>({op:'remove',id})));
}
function nudge(x,y,z){
  return change([transform({offset:[x,y,z]})]);
}
const aliases={ac:'condenser','air conditioner':'condenser',steps:'stair-flight',stairs:'stair-flight',lamp:'street-lamp'};
function modelId(value){
  if(catalog.some(m=>m.id===value))return value;
  const hit=aliases[value]??catalog.find(m=>m.name.toLowerCase()===value)?.id;
  if(!hit)throw Error('Unknown model: '+value);
  return hit;
}
function vector(args,count){
  if(args.length!==count||args.some(s=>!Number.isFinite(Number(s))))throw Error('Expected '+count+' numeric values.');
  return args.map(Number);
}
async function command(text){
  const raw=text.trim().toLowerCase();
  if(!raw)return;
  if(raw.startsWith('[{')){
    const ops=JSON.parse(text);return change(ops);
  }
  const [verb,...args]=raw.split(/\s+/);
  if(verb==='undo'||verb==='redo')return perform(verb);
  if(verb==='frame')return frame();
  if(verb==='models'||verb==='architecture')return openBook();
  if(verb==='basin'||verb==='coast'){
    const [id='lake',seed='42',density='0.8',rays='6',far='far']=args;
    await change([{op:'basin',id,ocean:verb==='coast',seed:Number(seed),density:Number(density),rays:Number(rays),far:far!=='near'}]);
    select(id+'-tram');await openMotion();return;
  }
  if(verb==='transit'){
    const [terrain,id='line',density='0.5']=args;
    await change([{op:'transit',terrain,id,density:Number(density)}]);
    select(id+'-tram');await openMotion();return;
  }
  if(verb==='kit'){
    const [id,...pieces]=args;
    await change([{op:'kit',id,text:pieces.join(' '),position:[target.x,0,target.z]}]);
    select(id+'-0-0');return;
  }
  if(verb==='forge'||verb==='reforge'){
    const [id,...recipe]=args;
    if(!id||!recipe.length)throw Error('forge tower ring 8 posts at 0 1 0 size .1 2 .1 radius 2 wood');
    await change([{op:'forge',id,text:recipe.join(' '),replace:verb==='reforge',position:[target.x,0,target.z]}]);
    select(id);return;
  }
  if(verb==='preferprops'){
    if(args.length!==3)throw Error('preferprops winner loser area_m2');
    const [winner,loser,area]=args.map(Number);return change([{op:'prefer_props',winner,loser,area}]);
  }
  if(verb==='resetprops')return change([{op:'reset_prop_taste'}]);
  if(verb==='roundcorner'){
    const [type='glass',r='3',s='90',angle='0']=args,id=unique('round');
    if(![r,s,angle].map(Number).every(Number.isFinite))throw Error('roundcorner glass 3 90 0');
    await change([{op:'facade_kit',id,piece:'round_'+type,radius:+r,sweep:+s,yaw:+angle,position:[target.x,0,target.z]}]);
    select(id);return;
  }
  if(verb==='corner'){
    const [type='glass',w='4.8',d='3',tip='0.5',angle='0']=args,id=unique('corner');
    const numbers=[w,d,tip,angle].map(Number);
    if(!numbers.every(Number.isFinite))throw Error('corner glass 5 3 0.5 0');
    await change([{op:'facade_kit',id,piece:type==='triangle'?type:'corner_'+type,width:+w,depth:+d,tip:+tip,yaw:+angle,position:[target.x,0,target.z]}]);
    select(id);return;
  }
  if(verb==='facades'||verb==='windows'){ $('elev-page').value=verb==='windows'?'1':'0';return openElevations();}
  if(verb==='section')return section(args[0],Number(args[1]??1),Number(args[2]??0));
  if(verb==='scheme'){
    const [kind='mixed',id=unique('wing'),floors='4',bays='5',...options]=args;
    const num=k=>{const t=options.find(v=>v.startsWith(k+'='));if(!t)return;const n=t.slice(k.length+1);if(!n||!Number.isFinite(+n))throw Error('Expected a number for '+k);return +n};
    const rate=options.find(v=>v.startsWith('balconies='));
    if(rate&&(!rate.slice(10)||!Number.isFinite(Number(rate.slice(10)))))throw Error('Use balconies=0 through balconies=1');
    await change([{op:'scheme',kind,id,bend:num('bend'),corner:num('corner'),sides:num('sides'),prop_density:num('props'),hall_density:num('hall'),window:options.find(v=>v.startsWith('window='))?.slice(7),spiral:options.includes('spiral'),finish:options.find(v=>['brick','graphite','limestone'].includes(v)),balconies:rate?Number(rate.slice(10)):undefined,floors:Number(floors),bays:Number(bays),seed:42,position:[target.x,0,target.z]}]);
    select(id+'-car');return;
  }
  if(verb==='lift')return change([{op:'lift',id:args[0],floor:Number(args[1])}]);
  if(verb==='walk')return openWalk(text.trim().split(/\s+/)[1]);
  if(verb==='explore')return args[0]==='towers'?openStudies('',true):openStudies(args.join(' '),false);
  if(verb==='map'||raw.includes(' between ')||raw.includes(' separated by ')){
    const id=unique('region');
    await change([{op:'compose',id,text:verb==='map'?args.join(' '):raw,seed:42,origin:[target.x,0,target.z]}]);
    select(id+'-11-ground');
    for(const key of Object.keys(objects))if(key.startsWith(id+'-')&&key.endsWith('-ground'))selection.add(key);
    frame();select(null);return;
  }
  if(verb==='generate'){
    const [layout='village',seed='42',cells='8',relief='5']=args;
    const id=unique(layout);
    await change([{op:'generate',id,layout,origin:[target.x,0,target.z],seed:Number(seed),cells:Number(cells),relief:Number(relief)}]);
    select(id+'-ground');frame();return;
  }
  if(verb==='place'){
    choose(modelId(args.join(' ').replace(/^(a|an|the) /,'')));return;
  }
  if(verb==='add'){
    const id=modelId(args.shift());return change([addObject(id,args.length?vector(args,3):[0,0,0])]);
  }
  if(verb==='grid'){
    const prefab=modelId(args.shift()), [nx,nz,dx,dz]=vector(args,4);
    const id=unique(prefab);
    return change([{op:'pattern',object:{id,prefab,position:[2,0,1]},count:[nx,nz],spacing:[dx,dz]}]);
  }
  if(verb==='move'){const id=args.shift();return change([{op:'set',id,position:vector(args,3)}]);}
  if(verb==='snap'&&args.length===3)return change([{op:'snap',id:args[0],target:args[1],face:args[2]}]);
  if(verb==='paint'&&args.length===2)return change([{op:'set',id:args[0],color:args[1]}]);
  if(verb==='remove'&&args.length===1)return change([{op:'remove',id:args[0]}]);
  if(verb==='duplicate'){
    if(args.length)select(args[0]);
    return duplicate();
  }
  if(verb==='remember'&&args.length>=2){
    const [id,...ids]=args;
    return change([{op:'remember',id,name:id.replaceAll('-',' '),ids}]);
  }
  if(verb==='stamp'){
    const assembly=args.shift();
    if(!assembly)throw Error('Use stamp ASSEMBLY X Y Z.');
    const position=args.length?vector(args,3):[0,0,0];
    return change([{op:'stamp',id:unique(assembly),assembly,position}]);
  }
  if(verb==='district'&&args.length===0){
    const id=unique('apartment-stack');
    return change([{op:'pattern',object:{id,prefab:'apartment-stack',position:[15,1.4,18]},count:[4,4],spacing:[10,8]}]);
  }
  throw Error('Use place, add, grid, district, move, snap, paint, duplicate, remove, remember, stamp, undo, or redo.');
}
let drag=null;
const canvas=renderer.domElement;
canvas.setAttribute('aria-label','Interactive model viewport');
canvas.addEventListener('pointerdown',e=>{
  if(e.button!==0||drag)return;
  if(motion && (tool==='move'||placing))stopMotion();
  drag={x:e.clientX,y:e.clientY,count:0};
  canvas.setPointerCapture(e.pointerId);
  if(tool==='move'&&!e.shiftKey&&!e.ctrlKey&&!e.metaKey&&!additive){
    const start=ground(e);
    const hit=cameraRay.intersectObjects(root.children,false).find(h=>h.instanceId!==undefined);
    if(start&&hit){
      const id=hit.object.userData.ids[hit.instanceId];
      if(!selection.has(id))select(id);
      drag.parts=selectedParts();
      drag.start=start;
      drag.id=selected;
      drag.base=revision;
      drag.box=groupBounds();
    }
  }
});
canvas.addEventListener('pointermove',e=>{
  if(placing&&!drag){
    const at=ground(e),p=catalog.find(m=>m.id===pickedType);
    ghost.visible=!!at;
    if(at&&p){
      ghost.scale.set(...p.bounds.min.map((v,i)=>Math.max(.08,p.bounds.max[i]-v)));
      ghost.position.copy(at).add(new THREE.Vector3(...p.bounds.min.map((v,i)=>(v+p.bounds.max[i])*.5)));
    }
    invalidate();
  }
  if(!drag)return;
  const dx=e.clientX-drag.x,dy=e.clientY-drag.y;
  drag.count+=Math.hypot(dx,dy);
  drag.x=e.clientX;drag.y=e.clientY;
  if(drag.count<4)return;
  if(drag.start){
    const at=ground(e);
    if(!at)return;
    const offset=at.sub(drag.start);
    const translation=new THREE.Matrix4().makeTranslation(offset.x,offset.y,offset.z);
    const moved=new THREE.Matrix4();
    for(const {mesh,index,original} of drag.parts){
      mesh.setMatrixAt(index,moved.multiplyMatrices(translation,original));
      mesh.instanceMatrix.needsUpdate=true;
      mesh.frustumCulled=false;
    }
    highlight.box.copy(drag.box).translate(offset);
    drag.position=offset.toArray();
    msg('Move · '+drag.position.map(v=>v.toFixed(2)).join(' / ')+' m');
    invalidate();
    return;
  }
  const v=camera.position.clone().sub(target);
  if(e.shiftKey){
    const right=new THREE.Vector3().crossVectors(camera.up,v).normalize().multiplyScalar(-dx*v.length()*.0018);
    const up=new THREE.Vector3().crossVectors(v,right.lengthSq()?right:new THREE.Vector3(-1,0,0)).normalize();
    if(dx>0)up.negate();
    right.addScaledVector(up,-dy*v.length()*.0018);
    camera.position.add(right);target.add(right);
  }else{
    const s=new THREE.Spherical().setFromVector3(v);
    s.theta-=dx*.005;s.phi=THREE.MathUtils.clamp(s.phi-dy*.005,.045,1.58);
    camera.position.setFromSpherical(s).add(target);
  }
  invalidate();
});
canvas.addEventListener('pointerup',e=>{
  if(e.button!==0)return;
  const finished=drag;
  restoreDrag();
  const click=drag&&drag.count<4;drag=null;
  if(finished?.position){
    const {id,position,base}=finished;
    run(()=>perform('edit',[transform({offset:position})],base).finally(()=>{highlightSelection();invalidate();}));
    return;
  }
  if(!click)return;
  const at=ground(e);
  if(tool==='blocks'&&['row','plan','wildcard'].includes($('block-mode').value)&&at){
    blockOrigin=at.toArray();previewDraft();return;
  }
  if(tool==='stamp'&&at){
    $('sx').value=at.x;
    $('sy').value=at.y;
    $('sz').value=at.z;
    previewDraft();
    return;
  }
  if(placing){
    if(at){const coordinates=at.toArray();cancelPlacement();run(()=>placeHere(coordinates));}
    return;
  }
  const hits=cameraRay.intersectObjects(root.children,false);
  const hit=hits.find(h=>h.instanceId!==undefined);
  const id=hit?hit.object.userData.ids[hit.instanceId]:null;
  const toggle=additive||e.shiftKey||e.ctrlKey||e.metaKey;
  if(tool==='move'&&!toggle&&selection.has(id))return;
  select(id,toggle);
});
function restoreDrag(state=drag){
  for(const {mesh,index,original} of state?.parts??[]){
    mesh.setMatrixAt(index,original);
    mesh.instanceMatrix.needsUpdate=true;
    mesh.frustumCulled=true;
  }
}
canvas.addEventListener('lostpointercapture',()=>{if(drag){restoreDrag();drag=null;highlightSelection();invalidate();}});
canvas.addEventListener('wheel',e=>{
  e.preventDefault();
  const v=camera.position.clone().sub(target);
  const L=v.length(), next=THREE.MathUtils.clamp(L*Math.exp(e.deltaY*.0008),1.6,620);
  camera.position.copy(target).addScaledVector(v,next/L);invalidate();
},{passive:false});
const depth=new THREE.ShaderMaterial({
  uniforms:{limit:{value:120}},toneMapped:false,
  vertexShader:'varying float zView; void main(){vec4 p=vec4(position,1.0); \n#ifdef USE_INSTANCING\n p=instanceMatrix*p;\n#endif\np=modelViewMatrix*p;zView=-p.z;gl_Position=projectionMatrix*p;}',
  fragmentShader:'uniform float limit;varying float zView;void main(){float g=1.0-clamp(zView/limit,0.0,1.0);gl_FragColor=vec4(vec3(g),1.0);}'
});
function capturePair(width=1920,height=1080,pose=null){
  const eye=camera.position.clone(),aim=target.clone();
  if(pose){
    for(const v of [pose.eye,pose.target]){
      if(!Array.isArray(v)||v.length!==3||!v.every(n=>Number.isFinite(n)&&Math.abs(n)<=10000))throw Error('Invalid camera pose');
    }
    if(!Number.isFinite(pose.far)||pose.far<1||pose.far>camera.far)throw Error('Invalid depth range');
  }
  if(!Number.isInteger(width)||!Number.isInteger(height)||width<64||height<64||width>3840||height>2160)throw Error('Invalid guide dimensions.');
  const shell={background:scene.background,ratio:renderer.getPixelRatio(),grid:grid.visible,highlight:highlight.visible,ghost:ghost.visible};
  const distance=camera.position.distanceTo(target);
  if(pose){camera.position.fromArray(pose.eye);target.fromArray(pose.target);}
  const limit=pose?.far??Math.min(camera.far,Math.max(32,distance*3.6));
  const manifest={position:camera.position.toArray(),target:target.toArray(),fov:camera.fov,aspect:width/height};
  try{
    grid.visible=highlight.visible=ghost.visible=false;
    renderer.setPixelRatio(1);renderer.setSize(width,height,false);
    camera.aspect=width/height;camera.updateProjectionMatrix();render();
    const color=canvas.toDataURL('image/png').split(',')[1];
    depth.uniforms.limit.value=limit;scene.overrideMaterial=depth;scene.background=new THREE.Color(0);
    render();
    return {color,depth:canvas.toDataURL('image/png').split(',')[1],camera:manifest,revision,width,height,
      encoding:'Linear inverse view-space depth; near white, far black',nearMeters:0,farMeters:limit};
  }finally{
    camera.position.copy(eye);target.copy(aim);
    scene.overrideMaterial=null;scene.background=shell.background;grid.visible=shell.grid;highlight.visible=shell.highlight;ghost.visible=shell.ghost;
    renderer.setPixelRatio(shell.ratio);resize();render();
  }
}
function download(href,name){const a=document.createElement('a');a.href=href;a.download=name;a.click();}
function downloadJson(data,name){
  const href=URL.createObjectURL(new Blob([JSON.stringify(data,null,2)],{type:'application/json'}));
  download(href,name);setTimeout(()=>URL.revokeObjectURL(href),3000);
}
function guideDownload(){
  const {color,depth,...manifest}=capturePair();
  download('data:image/png;base64,'+color,'speedrun-color.png');
  download('data:image/png;base64,'+depth,'speedrun-depth.png');
  downloadJson(manifest,'speedrun-camera.json');
  msg('Exported color, depth and camera JSON at 1920 × 1080.');
}
$('library-search').addEventListener('input',renderLibrary);
$('object-search').addEventListener('input',renderObjectList);
$('undo').onclick=()=>run(()=>perform('undo'));
$('redo').onclick=()=>run(()=>perform('redo'));
$('frame').onclick=frame;
$('room-view').onclick=()=>{
  const o=objects[selected];if(!o)return;
  stopMotion();resetTools();
  if($('room-view').textContent==='View outside'){preset('overlook');frame();$('room-view').textContent='View inside';return}
  const local=(x,y,z)=>new THREE.Vector3(x,y,z).multiplyScalar(o.scale).applyAxisAngle(yawAxis,o.yaw*degrees).add(new THREE.Vector3(...o.position));
  camera.position.copy(local(-0.38,1.61,o.prefab==='bay-balcony'?0.86:1.63));
  target.copy(local(0,1.29,-1.42));
  $('room-view').textContent='View outside';invalidate();
};
$('grid').onclick=()=>{snap=!snap;grid.visible=snap;$('grid').setAttribute('aria-pressed',String(snap));invalidate();};
$('add-origin').onclick=()=>run(()=>placeHere([0,0,0]));
$('export-project').onclick=()=>run(async()=>downloadJson(await api('/api/project'),'speedrun-project.json'));
$('export-guides').onclick=()=>run(guideDownload);
$('paint').onchange=()=>run(()=>change([{op:'set',id:selected,color:$('paint').value}]));
$('reset-paint').onclick=()=>run(()=>change([{op:'set',id:selected,color:'prefab'}]));
$('duplicate').onclick=()=>run(duplicate);
$('remove').onclick=()=>run(remove);
$('properties').onsubmit=e=>{
  e.preventDefault();
  run(()=>change([{op:'set',id:selected,position:['px','py','pz'].map(k=>$(k).valueAsNumber),yaw:$('yaw').valueAsNumber,scale:$('scale').valueAsNumber}]));
};
$('command-form').onsubmit=e=>{e.preventDefault();run(()=>command($('command').value));};
for(const b of document.querySelectorAll('[data-view]'))b.onclick=()=>preset(b.dataset.view);
window.addEventListener('keydown',e=>{
  if($('walk').open||$('explore').open||$('builder').open||$('generator').open||$('palette').open||$('selection-menu').matches(':popover-open'))return;
  if(e.key==='Escape'&&document.querySelector('#menus details[open]')){closeMenus();return;}
  if(e.key==='Escape'&&document.body.classList.contains('focused')){document.body.classList.remove('focused');return;}
  if(e.key==='Escape'){resetTools();cancelPlacement();closePanel();return;}
  const k=e.key.toLowerCase(),ctrl=e.ctrlKey||e.metaKey;
  if(ctrl&&k==='k'){e.preventDefault();openSearch();return;}
  if(['INPUT','TEXTAREA','SELECT'].includes(document.activeElement?.tagName))return;
  if(ctrl&&['z','y','d'].includes(k)){
    e.preventDefault();
    run(()=>k==='d'?duplicate():perform(k==='y'||e.shiftKey?'redo':'undo'));return;
  }
  if(['1','2','3','4','5'].includes(k)&&!ctrl)setTool(['orbit','move','array','snap','blocks'][Number(k)-1]);
  if(k==='f'){frame();return;}
  if(k==='delete'&&selected){e.preventDefault();run(remove);return;}
  if(!selected||e.repeat)return;
  const d=e.shiftKey?1:.25;
  const movements={arrowleft:[-d,0,0],arrowright:[d,0,0],arrowup:[0,0,d],arrowdown:[0,0,-d]};
  if(movements[k]){e.preventDefault();run(()=>nudge(...movements[k]));}
  if(k==='['||k===']')run(()=>change([transform({yaw:k===']'?15:-15})]));
});
function lookPacket(id,expected){
  if(expected!==undefined&&expected!==revision)throw Error('The model observation revision is stale.');
  const box=boundsOf(id), object=objects[id];
  if(!box||!object)throw Error('Unknown scene object '+id);
  const shot=new THREE.Scene();
  shot.background=new THREE.Color('#242d29');
  shot.add(new THREE.HemisphereLight('#e0eceb','#716047',2.25));
  const lamp=new THREE.DirectionalLight('#ffe9c3',2.35);lamp.position.set(-4,7,3);shot.add(lamp);
  const copies=[];
  for(const src of meshes.values()){
    for(let j=0;j<src.userData.ids.length;j++){
      if(src.userData.ids[j]!==id)continue;
      const color=new THREE.Color();src.getColorAt(j,color);
      const material=standard.clone();material.color.copy(color);
      const m=new THREE.Mesh(src.geometry,material);
      src.getMatrixAt(j,m.matrix);m.matrixAutoUpdate=false;shot.add(m);copies.push(m);
    }
  }
  const w=304,h=208,strip=document.createElement('canvas');
  strip.width=3*w;strip.height=h+24;
  const ctx=strip.getContext('2d'),priorRatio=renderer.getPixelRatio();
  const center=box.getCenter(new THREE.Vector3()),extent=box.getSize(new THREE.Vector3());
  const radius=Math.max(0.1,extent.length()*0.5),distance=radius*3.55;
  const eye=new THREE.PerspectiveCamera(36,w/h,Math.max(.015,distance/250),distance*8);
  const views=[['Three-quarter',[1,.70,1.35]],['Front',[0,.10,1]],['Top',[0,1,.055]]];
  try{
    renderer.setPixelRatio(1);renderer.setSize(w,h,false);
    for(const [i,[name,dir]] of views.entries()){
      eye.position.copy(center).addScaledVector(new THREE.Vector3(...dir).normalize(),distance);
      eye.lookAt(center);renderer.render(shot,eye);
      ctx.drawImage(renderer.domElement,i*w,0);
      ctx.fillStyle='#15201b';ctx.fillRect(i*w,h,w,24);
      ctx.fillStyle='#ebd3ab';ctx.font='12px system-ui';ctx.fillText(name,i*w+10,h+16);
    }
    return {revision,id,prefab:object.prefab,transform:object,bounds:{min:box.min.toArray(),max:box.max.toArray()},
      sizeMeters:extent.toArray(),primitives:copies.length,views:views.map(v=>v[0]),width:strip.width,height:strip.height,
      jpeg:strip.toDataURL('image/jpeg',.78).split(',')[1]};
  }finally{
    for(const m of copies)m.material.dispose();
    renderer.setPixelRatio(priorRatio);resize();render();
  }
}
function readState(){
  return {ready,revision,camera:cameraSlot,selected,selection:[...selection],stats,render:{drawCalls:renderer.info.render.calls,triangles:renderer.info.render.triangles}};
}
window.speedrunMaker=Object.freeze({readState,capturePair,lookPacket,apply:change,undo:()=>perform('undo'),redo:()=>perform('redo'),command,select,frame,reload});
window.phanesSpeedrun=window.speedrunMaker;
window.webjsGame=window.speedrunMaker;
new ResizeObserver(resize).observe(view);
setInterval(async()=>{
  if(!ready||polling||pendingEdits||document.hidden)return;
  polling=true;
  const base=revision;
  try{
    const w=await api('/api/changes?since='+base);
    if(base!==revision||pendingEdits)return;
    if(w.diff){diff(w);msg('Agent edit received · revision '+revision);}
    else if(w.reload){
      const latest=await api('/api/scene');
      if(base===revision&&!pendingEdits)rebuild(latest);
    }
  }catch(e){if(!pendingEdits)msg('Scene sync · '+e.message);}
  finally{polling=false;}
},620);
(async()=>{
  try{
    const [c,kits]=await Promise.all([api('/api/catalog'),api('/api/kits')]);
    catalog=c.catalog;
    // Rust supplies the perimeter shared by slabs, railings and glazing.
    c.profiles.forEach((points,k)=>{
      for(const kind of ['r','s']){
        const shape=new THREE.Shape(points.map(([x,z])=>new THREE.Vector2(x/2,-z/2)));
        if(kind==='r'){
          const hole=new THREE.Path();
          hole.absellipse(0,0,1.45/16,1.45/11,0,Math.PI*2,true);
          shape.holes.push(hole);
        }
        geometries['deck'+kind+k]=new THREE.ExtrudeGeometry(shape,{depth:1,bevelEnabled:false,curveSegments:12}).translate(0,0,-.5).rotateX(-Math.PI/2);
      }
    });
    $('kit-list').replaceChildren(...kits.matches.map(kit=>button(kit.name+' · '+kit.count,'action',()=>{
      recipeId=kit.id;
      setTool('stamp');
      $('dx').value=Math.ceil(kit.size_m[0]+1);
      $('dz').value=Math.ceil(kit.size_m[2]+1);
      previewDraft();
    })));
    renderCategories();renderLibrary();await reload();preset('overlook');resize();ready=true;
    msg('Ready · changes save automatically.');
  }catch(e){msg(e.message);}
})();

const panel=$('ai-panel');
let previewVersion=0;
let packet;
async function refreshPreview(){
  const version=++previewVersion;
  $('scope').options[1].disabled=!objects[selected];
  if(!objects[selected])$('scope').value='scene';
  const args={revision,view:$('angle').value,lighting:$('lighting').checked};
  if($('scope').value==='object'){
    if(selection.size>1)args.ids=[...selection];
    else args.id=selected;
  }
  $('ai-copy').disabled=true;
  $('ai-info').textContent='Rendering…';
  $('ai-targets').replaceChildren();
  $('ai-image').hidden=true;
  try{
    const result=args.ids?await api('/api/selection',args):await api('/api/preview?'+new URLSearchParams(args));
    if(previewVersion!==version)return;
    $('ai-image').src='data:image/jpeg;base64,'+result._jpeg;
    $('ai-image').hidden=false;
    $('ai-info').textContent='Rev '+revision+' · Construction view · '+(result.jpeg_bytes/1024).toFixed(1)+' KB';
    const ids=result.visible_ids;
    if(!args.id&&!args.ids){
      for(const id of ids){
        $('ai-targets').append(button(id,'',()=>{
          select(id);
          $('scope').value='object';
          refreshPreview();
        }));
      }
    }
    packet={tool:'maker_preview',arguments:args,visible_ids:ids};
    if(args.id)packet.object=objects[args.id];

    $('ai-copy').disabled=false;
  }catch(error){
    if(previewVersion===version)$('ai-info').textContent=error.message;
  }
}
$('ai-open').onclick=()=>{
  $('scope').value=objects[selected]?'object':'scene';
  resetTools();
  document.body.classList.remove('focused','hide-right');
  panel.hidden=false;
  panel.parentElement.classList.add('ai-active');
  refreshPreview();
};
function closePanel(){
  panel.hidden=true;
  panel.parentElement.classList.remove('ai-active');
}
$('ai-close').onclick=closePanel;
$('ai-refresh').onclick=refreshPreview;
for(const id of ['scope','angle','lighting'])$(id).onchange=refreshPreview;
$('ai-copy').onclick=async()=>{
  const text=JSON.stringify({...packet,request:$('brief').value.trim()});
  try{
    await navigator.clipboard.writeText(text);
    $('ai-info').textContent='Copied request and preview settings · '+text.length+' characters';
  }catch{
    $('ai-info').textContent='Select and copy the brief below.';
    const fallback=document.createElement('textarea');
    fallback.readOnly=true;
    fallback.value=text;
    $('ai-targets').replaceChildren(fallback);
    fallback.select();
  }
};

const previewGroup=new THREE.Group();
scene.add(previewGroup);
const previewMaterial=new THREE.MeshBasicMaterial({color:0xaaffff,transparent:true,opacity:0.68,depthWrite:false});
let tool='orbit',draftVersion=0,draftTimer,draftEdit;
function clearDraft(){
  draftVersion++;
  clearTimeout(draftTimer);
  draftEdit=null;
  $('commit-draft').disabled=true;
  for(const mesh of [...previewGroup.children]){
    mesh.removeFromParent();
    if(mesh.userData.terrain||mesh.material===standard)mesh.geometry.dispose();
    mesh.dispose();
  }
  invalidate();
}
function resetTools(){
  cancelHandle();
  $('selection-menu').hidePopover();
  restoreDrag();
  drag=null;
  highlightSelection();
  clearDraft();
  tool='orbit';
  $('draft').hidden=true;
  for(const button of document.querySelectorAll('[data-tool]'))button.setAttribute('aria-pressed',String(button.dataset.tool===tool));
}
let blockOrigin=[0,0,0], blockFace='right';
const blockPlans=['SES/WBW/BWB/RTR','GEG/GGG/GLG/GGG/GGG/RRR','SSESS/WBWBW/TRRRT'];
for(const face of ['left','top','right','front','bottom','back']){
  const b=document.createElement('button');b.type='button';b.textContent=face;
  b.onclick=()=>{blockFace=face;previewDraft()};
  $('block-faces').append(b);
}
$('block-preset').addEventListener('input',()=>{$('block-plan').value=blockPlans[$('block-preset').selectedIndex]});
$('roll-mass').onclick=()=>{
  $('block-seed').value=crypto.getRandomValues(new Uint32Array(1))[0];
  previewDraft();
};
function blockOp(){
  const mode=$('block-mode').value,plan=mode==='plan',join=mode==='join';
  const refit=mode==='refit',wild=mode==='wildcard';
  $('architecture').hidden=!wild;
  $('density-label').textContent=$('mass-density').value+'%';
  $('block-rotation').hidden=refit;
  $('block-plan-fields').hidden=!plan;$('block-parts').hidden=plan||refit||wild;
  $('block-origin').hidden=join||refit;
  $('source').textContent=join||refit?'From '+selected:'Start at '+blockOrigin.map(n=>+n.toFixed(2)).join(', ');
  for(const b of $('block-faces').children)b.setAttribute('aria-pressed',String(b.textContent===blockFace));
  const piece=$('block-piece');
  piece.options[0].disabled=!join;
  if(!join&&!piece.value)piece.value='bay-entry';
  for(const input of $('block-fields').querySelectorAll('input,select'))input.disabled=!!input.closest('[hidden]');
  const room=$('block-room').value,seed=$('block-seed').valueAsNumber;
  if(refit)return {op:'furnish',id:selected,room,seed};
  const op={op:'build',id:unique('block'),room,seed},turn=+$('block-turn').value;

  if(wild&&$('mass').value==='loft')return {...op,op:'loft',density:+$('mass-density').value/100,position:blockOrigin,yaw:turn*90};
  if(wild)return {...op,op:'skyline',style:$('mass').value,density:+$('mass-density').value/100,position:blockOrigin,yaw:turn*90};
  if(join){op.target=selected;op.turn=turn}
  else{op.position=blockOrigin;op.yaw=turn*90}
  if(plan){
    op.plan=$('block-plan').value.trim().toUpperCase();
    const floors=op.plan.split('/').filter(row=>row&&!/[RT]$/.test(row));
    $('block-stairs').disabled=room==='exterior'||floors.length<2;
    op.stairs=!$('block-stairs').disabled&&$('block-stairs').checked;
  }
  else{
    if(piece.value)op.piece=piece.value;
    op.face=blockFace;op.count=$('block-count').valueAsNumber;op.gap=$('block-gap').valueAsNumber;
  }
  return op;
}
function setTool(next){
  cancelPlacement();
  resetTools();
  if(next==='snap'&&selection.size>1){msg('Snap requires one source. Use Move for the full selection.');return;}
  if(['array','snap'].includes(next)&&!selected){
    msg('Select an object in the viewport or Scene first.');
    return;
  }
  tool=next;
  for(const button of document.querySelectorAll('[data-tool]'))button.setAttribute('aria-pressed',String(button.dataset.tool===tool));
  if(tool==='move'){
    additive=false;
    $('multi').setAttribute('aria-pressed','false');
    msg('Drag axes · Shift for precision · Esc to exit');
    return;
  }
  if(tool==='orbit')return;
  closePanel();
  $('draft').hidden=false;
  $('source').textContent=tool==='stamp'?recipeId:selection.size>1?selection.size+' objects':selected;
  $('stamp-fields').hidden=tool!=='stamp';
  $('block-fields').hidden=tool!=='blocks';
  $('array-fields').hidden=!['stamp','array'].includes(tool);
  if(tool==='blocks'){
    const single=selection.size===1;
    $('block-mode').options[0].disabled=!single;
    $('block-mode').options[3].disabled=!single||!/^bay-(entry|window|balcony|store|glass|louver)$/.test(objects[selected]?.prefab);
    $('block-mode').value=single?'join':'plan';
    blockOrigin=[Math.round(target.x),0,Math.round(target.z)];
    const bays=catalog.filter(m=>m.category==='Modular');
    options($('block-piece'),[['','Copy selected'],...bays.map(m=>[m.id,m.name]),...catalog.filter(m=>m.category!=='Modular'&&m.id!=='terrain-patch').map(m=>[m.id,m.name])]);
    $('block-piece').value=single?'':'bay-entry';
    $('block-count').value=1;$('block-gap').value=0;$('block-turn').value=single?0:2;
  }
  $('snap-fields').hidden=tool!=='snap';
  for(const input of $('draft').querySelectorAll('input,select'))input.disabled=!!input.closest('[hidden]');
  const size=groupBounds()?.getSize(new THREE.Vector3())??new THREE.Vector3(3,1,3);
  if(tool==='stamp'){
    $('cols').value=1;
    $('rows').value=1;
    ['sx','sy','sz'].forEach((key,i)=>$(key).value=i===1?0:Number(target.getComponent(i).toFixed(2)));
    msg('Click the ground to position the assembly · Esc to discard');
  }else if(+$('cols').value*+$('rows').value===1)$('cols').value=4;
  $('dx').value=Math.ceil((size.x+.25)*10)/10;
  $('dz').value=Math.ceil((size.z+.25)*10)/10;
  $('destination').value='';
  $('targets').replaceChildren(...Object.keys(objects).filter(id=>id!==selected).slice(0,150).map(id=>new Option(id,id)));
  previewDraft();
}
function previewDraft(){
  clearDraft();
  const version=draftVersion;
  const status=$('draft-status');
  const source=objects[selected];
  if(!source&&!['stamp','blocks'].includes(tool))return;
  const ops=[];
  if(tool==='blocks'){
    ops.push(blockOp());
    if(!$('draft').checkValidity()){status.textContent='Check count and gap.';return;}
  }else if(tool==='stamp'){
    if(!$('draft').checkValidity()){status.textContent='Check the placement settings.';return;}
    const numbers=keys=>keys.map(key=>$(key).valueAsNumber);
    ops.push({op:'stamp',assembly:recipeId,id:unique(recipeId.replace(/^kit:/,'')),position:numbers(['sx','sy','sz']),
      count:numbers(['cols','rows']),spacing:numbers(['dx','dz']),yaw:$('syaw').valueAsNumber,scale:$('sscale').valueAsNumber});
  }else if(tool==='array'){
    const [cols,rows,dx,dz]=['cols','rows','dx','dz'].map(id=>$(id).valueAsNumber);
    if(![cols,rows,dx,dz].every(Number.isFinite)||!$('draft').checkValidity()||cols*rows<2||cols*rows>256){
      status.textContent='Use 2–256 cells with valid spacing.';
      return;
    }
    if((cols*rows-1)*selection.size>256){status.textContent='Use a saved assembly for over 256 copies.';return;}
    const prefix=unique(source.prefab);
    for(let z=0;z<rows;z++)for(let x=0;x<cols;x++){
      if(!x&&!z)continue;
      let i=0;
      for(const id of selection)ops.push({op:'duplicate',id,new_id:[prefix,x,z,i++].join('-'),offset:[dx*x,0,dz*z]});
    }
  }else if(tool==='snap'){
    const target=$('destination').value;
    if(!Object.hasOwn(objects,target)||target===selected){status.textContent='Pick a target in the scene.';return;}
    ops.push({op:'snap',id:selected,target,face:$('face').value,gap:$('gap').valueAsNumber});
  }else return;
  status.textContent='Checking layout…';
  const edit={base_revision:revision,ops};
  draftTimer=setTimeout(async()=>{
    try{
      const result=await api('/api/draft',edit);
      if(version!==draftVersion)return;
      const wild=['skyline','loft'].includes(ops[0].op);
      const terrain=new Map();
      for(const batch of Object.values(result.batches))previewGroup.add(buildMesh(batch,wild?standard:previewMaterial,result.sources,terrain));
      if(wild){
        const box=new THREE.Box3().setFromObject(previewGroup);
        box.getCenter(target);
        const dir=new THREE.Vector3(.45,.48,1).normalize().applyAxisAngle(new THREE.Vector3(0,1,0),ops[0].yaw*Math.PI/180);
        const span=Math.max(...box.getSize(new THREE.Vector3()).toArray());
        const panel=Math.min(.38,$('draft').getBoundingClientRect().right/innerWidth);
        const distance=span*Math.max(1.6,1.28/(camera.aspect*(1-panel)*2*Math.tan(camera.fov*Math.PI/360)));
        target.addScaledVector(new THREE.Vector3().crossVectors(dir,camera.up).normalize(),distance*camera.aspect*Math.tan(camera.fov*Math.PI/360)*panel);
        camera.position.copy(target).addScaledVector(dir,distance);
      }
      draftEdit=edit;
      $('commit-draft').disabled=false;
      status.textContent=result.objects+' changed · '+result.parts+' parts';
      invalidate();
    }catch(error){if(version===draftVersion)status.textContent=error.message;}
  },65);
}
for(const b of document.querySelectorAll('[data-tool]'))b.onclick=()=>setTool(b.dataset.tool);
$('discard').onclick=resetTools;
$('draft').oninput=previewDraft;
$('draft').onsubmit=e=>{
  e.preventDefault();
  if(!draftEdit)return;
  const edit=draftEdit;
  clearDraft();
  run(async()=>{
    await perform('edit',edit.ops,edit.base_revision);
    const op=edit.ops[0];
    if(op.op==='build'){
      const rows=op.plan?.split('/');
      const last=rows?op.id+'-'+(rows.length-1)+'-'+(rows.at(-1).length-1):op.count>1?op.id+'-'+(op.count-1):op.id;
      select(last);
      if(rows){for(const id of Object.keys(objects))if(id.startsWith(op.id+'-'))selection.add(id);frame();select(last)}
      msg('Built '+last+' · 5 to extend this piece');
    }
  });
};

function closeMenus(){
  for(const menu of $('menus').querySelectorAll('details'))menu.open=false;
}
function focusObject(id){
  resetTools();
  cancelPlacement();
  select(id);
  frame();
}
function togglePane(name){
  document.body.classList.remove('focused');
  document.body.classList.toggle(name);
}
const actions={
  File:[
    ['Export project JSON',()=>$('export-project').click()],
    ['Export camera guides',()=>$('export-guides').click()]
  ],
  Edit:[
    ['Undo',()=>$('undo').click(),()=>$('undo').disabled],
    ['Redo',()=>$('redo').click(),()=>$('redo').disabled],
    ['Duplicate selection',duplicate,()=>!selected],
    ['Remove selection',remove,()=>!selected]
  ],
  Build:[
    ['Model builder',()=>openBuilder()],
    ['Modular blocks',()=>setTool('blocks')],
    ['World generator',openGenerator],
    ['Architecture',()=>run(openBook)],
    ['Façade pieces',()=>run(openElevations)],
    ['Walk routes',()=>run(()=>openWalk())],
    ['Tower studies',()=>openStudies('',true)],
    ['Lake studies',()=>openStudies('',false)],
    ['Place model',()=>openSearch('Models')],
    ['Save selection as assembly',()=>$('group-save').click(),()=>!selected],
    ['Select all matching objects',selectFiltered],
    ['Move object',()=>setTool('move')],
    ['Array selection',()=>setTool('array'),()=>!selected],
    ['Snap to object',()=>setTool('snap'),()=>!selected],
    ['Run typed command',()=>$('command').focus()]
  ],
  View:[
    ['Search workspace',()=>openSearch()],
    ['Find scene object',()=>openSearch('Objects')],
    ['Frame selection',frame,()=>!selected],
    ['Model library',()=>togglePane('hide-left')],
    ['Inspector',()=>togglePane('hide-right')],
    ['Benchmark Lab',()=>window.open('/lab','_blank','noopener')],
    ['Focus mode',()=>document.body.classList.toggle('focused')],
    ['AI view',()=>$('ai-open').click()]
  ]
};
function actionButton([label,execute,disabled]){
  const item=button(label,'action',()=>{
    closeMenus();
    $('palette').close();
    run(execute);
  });
  item.disabled=Boolean(disabled?.());
  return item;
}
for(const [title,items] of Object.entries(actions)){
  const menu=document.createElement('details');
  const summary=document.createElement('summary');
  summary.textContent=title;
  const list=document.createElement('div');
  menu.name='workspace-menu';
  menu.ontoggle=()=>{
    if(menu.open)list.replaceChildren(...items.map(actionButton));
  };
  menu.append(summary,list);
  $('menus').append(menu);
}
document.addEventListener('pointerdown',event=>{
  if(!event.target.closest('#menus'))closeMenus();
});
function openSearch(domain='Commands'){
  closeMenus();
  $('domain').value=domain;
  $('lookup').value='';
  $('palette').showModal();
  searchResults();
  $('lookup').focus();
}
let cursor=0;
function highlightResult(){
  const items=$('matches').querySelectorAll('button:enabled');
  items.forEach((item,index)=>item.classList.toggle('current',index===cursor));
  items[cursor]?.scrollIntoView({block:'nearest'});
}
function searchResults(){
  const domain=$('domain').value;
  const query=$('lookup').value.trim().toLowerCase();
  const choices=[];
  if(domain==='Commands'){
    for(const [group,items] of Object.entries(actions)){
      for(const [label,execute,disabled] of items)choices.push([group+' · '+label,execute,disabled]);
    }
  }else if(domain==='Objects'){
    for(const object of Object.values(objects)){
      if((object.id+' '+object.prefab).toLowerCase().includes(query))choices.push([object.id+' · '+object.prefab,()=>focusObject(object.id)]);
      if(choices.length===40)break;
    }
  }else{
    for(const model of catalog)choices.push([model.name+' · '+model.id,()=>choose(model.id)]);
  }
  $('lookup').placeholder='Find '+domain.toLowerCase();
  const matches=choices.filter(([label])=>label.toLowerCase().includes(query)).slice(0,40);
  $('matches').replaceChildren(...matches.map(actionButton));
  if(!matches.length)$('matches').textContent='No matches';
  cursor=0;
  highlightResult();
}
$('lookup').oninput=searchResults;
$('domain').onchange=()=>openSearch($('domain').value);
$('lookup').onkeydown=e=>{
  const items=$('matches').querySelectorAll('button:enabled');
  if(!items.length)return;
  if(e.key==='Enter'){e.preventDefault();items[cursor].click();return;}
  if(!['ArrowUp','ArrowDown'].includes(e.key))return;
  e.preventDefault();
  cursor=(cursor+(e.key==='ArrowUp'?-1:1)+items.length)%items.length;
  highlightResult();
};
$('find').onclick=()=>openSearch();
$('dismiss').onclick=()=>$('palette').close();

function objectActions(id,x,y){
  if(!objects[id])return;
  resetTools();
  cancelPlacement();
  if(!selection.has(id))select(id);
  const menu=$('selection-menu');
  const heading=document.createElement('strong');
  heading.textContent=selection.size>1?selection.size+' selected':id;
  const items=[
    ['Frame selection',frame],
    ['Move',()=>setTool('move')],
    ['Rotate 90°',()=>change([transform({yaw:90})])],
    ['Duplicate',duplicate],
    ['Array…',()=>setTool('array')],
    ['Snap to…',()=>setTool('snap')],
    ['Inspect in AI view',()=>$('ai-open').click()],
    ['Remove',remove]
  ];
  menu.replaceChildren(heading,...items.map(([label,execute])=>button(label,'action',()=>{
    menu.hidePopover();
    if(selection.has(id)&&objects[id])run(execute);
  })));
  menu.showPopover();
  menu.style.left=Math.max(6,Math.min(x,innerWidth-menu.offsetWidth-6))+'px';
  menu.style.top=Math.max(6,Math.min(y,innerHeight-menu.offsetHeight-6))+'px';
  menu.querySelector('button').focus({preventScroll:true});
}
canvas.addEventListener('contextmenu',e=>{
  e.preventDefault();
  ground(e);
  const hit=cameraRay.intersectObjects(root.children,false).find(h=>h.instanceId!==undefined);
  if(hit)objectActions(hit.object.userData.ids[hit.instanceId],e.clientX,e.clientY);
});
$('object-list').addEventListener('contextmenu',e=>{
  const row=e.target.closest('.object-row');
  if(!row)return;
  e.preventDefault();
  objectActions(row.textContent,e.clientX,e.clientY);
});
$('selection-menu').onkeydown=e=>{
  const items=Array.from(e.currentTarget.querySelectorAll('button'));
  if(!['ArrowDown','ArrowUp'].includes(e.key))return;
  e.preventDefault();
  const next=items.indexOf(document.activeElement)+(e.key==='ArrowDown'?1:-1);
  items[(next+items.length)%items.length].focus();
};

$('multi').onclick=()=>{
  additive=!additive;
  $('multi').setAttribute('aria-pressed',String(additive));
};
$('clear-selection').onclick=()=>{resetTools();select(null);};
$('group-move').onclick=()=>setTool('move');
$('group-copy').onclick=()=>run(duplicate);
$('group-save').onclick=()=>{
  document.body.classList.remove('focused','hide-left');
  $('assemblies').open=true;
  $('kit-name').focus();
};
$('save-kit').onsubmit=e=>{
  e.preventDefault();
  const id=$('kit-name').value;
  if(!selection.size||selection.size>64){msg('Choose 1–64 objects to save.');return;}
  const op={op:'remember',id,name:id.replaceAll('-',' '),ids:[...selection]};
  run(async()=>{
    await perform('edit',[op],revision);
    $('kit-name').value='';
    msg('Saved '+id+' · anchor '+op.ids[0]);
  });
};
function renderRecipes(recipes){
  $('recipe-count').textContent=recipes.length;
  $('recipe-list').replaceChildren(...recipes.map(recipe=>
    button(recipe.id+' · '+recipe.count+' parts','action',()=>{
      recipeId=recipe.id;
      setTool('stamp');
    })
  ));
}
function selectedParts(){
  const parts=[];
  for(const mesh of meshes.values()){
    mesh.userData.ids.forEach((id,index)=>{
      if(!selection.has(id))return;
      const original=new THREE.Matrix4();
      mesh.getMatrixAt(index,original);
      parts.push({mesh,index,original});
    });
  }
  return parts;
}
const gizmo=$('gizmo');
let handleDrag=null;
function toScreen(point){
  const projected=point.clone().project(camera);
  return new THREE.Vector3((projected.x+1)*view.clientWidth/2,(1-projected.y)*view.clientHeight/2,projected.z);
}
function axisVector(axis,origin){
  const step=new THREE.Vector3();
  step[axis]=1;
  const vector=toScreen(origin.clone().add(step)).sub(toScreen(origin));
  vector.z=0;
  if(vector.length()<0.5)vector.set(0,-10,0);
  return vector;
}
function positionHandles(){
  gizmo.hidden=tool!=='move'||!selection.size||placing;
  if(gizmo.hidden||handleDrag)return;
  const origin=pivotPoint();
  const screen=toScreen(origin);
  if(Math.abs(screen.z)>1){gizmo.hidden=true;return;}
  gizmo.style.left=THREE.MathUtils.clamp(screen.x,90,view.clientWidth-90)+'px';
  gizmo.style.top=THREE.MathUtils.clamp(screen.y,145,view.clientHeight-190)+'px';
  const placed=[];
  for(const axis of ['x','y','z']){
    const vector=axisVector(axis,origin).normalize();
    const length=placed.some(v=>v.distanceTo(vector)<0.55)?112:68;
    placed.push(vector);
    const control=gizmo.querySelector('[data-axis='+axis+']');
    control.style.left=vector.x*length+'px';
    control.style.top=vector.y*length+'px';
    control.style.setProperty('--length',length+'px');
    control.style.setProperty('--angle',Math.atan2(vector.y,vector.x)+'rad');
  }
}
function cancelHandle(){
  if(!handleDrag)return;
  restoreDrag(handleDrag);
  handleDrag=null;
  highlightSelection();
  invalidate();
}
gizmo.onpointerdown=e=>{
  const axis=e.target.dataset.axis;
  if(!axis||handleDrag||drag||e.button!==0)return;
  e.preventDefault();
  const pivot=pivotPoint();
  handleDrag={axis,pivot,base:revision,startX:e.clientX,startY:e.clientY,parts:selectedParts(),
    box:groupBounds(),pointer:e.pointerId,vector:axis.length===1?axisVector(axis,pivot):null};
  gizmo.setPointerCapture(e.pointerId);
};
gizmo.onpointermove=e=>{
  const state=handleDrag;
  if(!state||e.pointerId!==state.pointer)return;
  const dx=e.clientX-state.startX,dy=e.clientY-state.startY;
  const {axis,pivot,vector}=state;
  const offset=new THREE.Vector3();
  let yaw=0,scale=1;
  if(axis==='yaw')yaw=Math.round(dx/(e.shiftKey?1:5))*(e.shiftKey?1:5);
  else if(axis==='scale')scale=Math.max(.05,Math.round(100*Math.pow(2,dx/100))/100);
  else{
    const delta=(dx*vector.x+dy*vector.y)/vector.lengthSq();
    const step=snap&&!e.shiftKey ? 0.25 : 0.01;
    offset[axis]=Math.round(delta/step)*step;
  }
  const matrix=new THREE.Matrix4().makeTranslation(...pivot.clone().add(offset).toArray())
    .multiply(new THREE.Matrix4().makeRotationY(yaw*degrees))
    .multiply(new THREE.Matrix4().makeScale(scale,scale,scale))
    .multiply(new THREE.Matrix4().makeTranslation(-pivot.x,-pivot.y,-pivot.z));
  const moved=new THREE.Matrix4();
  for(const {mesh,index,original} of state.parts){
    mesh.setMatrixAt(index,moved.multiplyMatrices(matrix,original));
    mesh.instanceMatrix.needsUpdate=true;
    mesh.frustumCulled=false;
  }
  highlight.box.copy(state.box).applyMatrix4(matrix);
  state.op=offset.lengthSq()||yaw||scale!==1?transform({offset:offset.toArray(),yaw,scale,pivot:pivot.toArray()}):null;
  msg(axis==='yaw'?yaw+'°':axis==='scale'?scale+'×':axis.toUpperCase()+' '+offset[axis].toFixed(2)+' m');
  invalidate();
};
gizmo.onpointerup=e=>{
  if(!handleDrag||e.pointerId!==handleDrag.pointer)return;
  const {base,op}=handleDrag;
  cancelHandle();
  if(op)run(()=>perform('edit',[op],base));
};
gizmo.onlostpointercapture=cancelHandle;
gizmo.onpointercancel=cancelHandle;

function selectFiltered(){
  const query=$('object-search').value.trim().toLowerCase();
  const matches=Object.values(objects).filter(o=>(o.id+' '+o.prefab).toLowerCase().includes(query));
  if(!matches.length){msg('No matching objects.');return;}
  resetTools();
  selection.clear();
  for(const o of matches.slice(0,-1))selection.add(o.id);
  select(matches.at(-1).id,true);
}
$('select-matches').onclick=selectFiltered;

// Render an isolated draft with the editor's renderer. Never mutate the project on browse.
let worldTicket=0,worldDraft,worldTimer;
function openGenerator(){
  $('generator').showModal();queueWorld();
}
function drawWorld(data,op){
  const out=$('gen-view'),ctx=out.getContext('2d');
  const shot=new THREE.Scene(),eye=new THREE.PerspectiveCamera(44,out.width/out.height,.1,2000);
  const origin=new THREE.Vector3(...op.origin);
  const span=data.sources[op.id+'-ground'].scale*100;
  if(op.layout==='mountain')origin.y+=op.relief*.44;
  eye.position.set(-.46,.74,-.95).multiplyScalar(span).add(origin);
  eye.lookAt(origin);
  shot.background=new THREE.Color('#b5c8cf');
  shot.fog=new THREE.FogExp2('#b5c8cf',.43/span);
  const sun=new THREE.DirectionalLight('#ffdaa3',3.65);
  sun.position.set(-28,32,-15);
  shot.add(sun,new THREE.HemisphereLight('#c2dfff','#8d8090',1.38));
  const oldRatio=renderer.getPixelRatio(),previous=renderer.getSize(new THREE.Vector2());
  const copies=[],context=new THREE.Group();shot.add(context);
  try{
    const terrain=new Map();
    for(const batch of Object.values(data.batches)){
      const m=buildMesh(batch,standard,data.sources,terrain);
      copies.push(m);shot.add(m);
      if(batch.heights)refreshVillage(m,data.sources[m.userData.ids[0]],data.sources);
    }
    extendWorld(context,copies,data.sources);
    renderer.setPixelRatio(1);renderer.setSize(out.width,out.height,false);
    renderer.render(shot,eye);
    ctx.drawImage(renderer.domElement,0,0);
  }finally{
    clearContext(context);
    for(const m of copies){
      if(m.material!==standard){m.material.map.dispose();m.material.dispose();}
      m.geometry.dispose();m.dispose();
    }
    renderer.setPixelRatio(oldRatio);renderer.setSize(previous.x,previous.y,false);
    renderer.shadowMap.needsUpdate=true;invalidate();
  }
}
function queueWorld(){
  $('gen-frequency').textContent=$('gen-circle').value+'%';
  const ticket=++worldTicket;
  clearTimeout(worldTimer);worldDraft=null;
  $('gen-apply').disabled=true;
  const summary=$('gen-summary');
  summary.textContent='Growing preview…';
  worldTimer=setTimeout(async()=>{
    try{
      const seed=$('gen-seed').valueAsNumber,relief=$('gen-relief').valueAsNumber;
      if(!Number.isInteger(seed)||seed<0||seed>4294967295||!Number.isFinite(relief)||relief<0||relief>250)throw Error('Check the seed and relief.');
      const layout=$('gen-layout').value;
      const type=layout==='wildcard'?['forest','fringe','village','city','megacity'][seed%5]:layout;
      const id=unique('region'),cells=+$('gen-cells').value;
      const urban=['city','fringe','megacity'].includes(type);
      const mountains=type==='mountain';
      const climate=mountains||['river','coast','port'].includes(type);
      $('bio-settings').hidden=!climate;
      $('snow-settings').hidden=!climate||!['alpine','snow'].includes($('gen-bio').value);
      $('green-settings').hidden=!urban&&type!=='village';
      $('river-settings').hidden=type!=='river';
      for(const el of document.querySelectorAll('[data-rock]'))el.hidden=!mountains;
      const road_style=$('gen-style').value;
      const spacing=+$('gen-spacing').value;
      const span=cells*spacing;
      for(const el of document.querySelectorAll('[data-streets]'))el.disabled=!urban;
      if(urban&&road_style==='highway'&&(spacing<15||type==='fringe'&&cells<7))throw Error('For a highway choose at least 15 m spacing and 7 cells on a woodland edge.');
      let left=-span/2;
      for(const obj of Object.values(objects)){
        const b=boundsOf(obj.id);if(b)left=Math.max(left,b.max.x+4);
      }
      const op={op:'generate',layout,id,seed,color_seed:$('gen-paint').value===''?undefined:+$('gen-paint').value,cells,spacing,relief,detailed:$('gen-detail').checked,
        ...(climate?{biome:$('gen-bio').value,snow_line:+$('gen-snow').value/100}:{}),
        ...(urban||type==='village'?{greenery:+$('gen-green').value/100}:{}),
        ...(type==='river'?{river_width:+$('gen-river').value||undefined}:{}),
        ...(mountains?{profile:$('gen-profile').value,steepness:+$('gen-steep').value/100,roughness:+$('gen-rough').value/100,rockiness:+$('gen-rock').value/100,azimuth:$('gen-angle').valueAsNumber}:{}),
        ...(urban?{road_style,parking:$('gen-parking').value,roundabout_chance:+$('gen-circle').value/100,curvature:+$('gen-bend').value/100,main_width:+$('gen-width').value||undefined}:{}),density:+$('gen-density').value/100,origin:[left+span/2,0,0]};
      const edit={base_revision:revision,ops:[op]};
      const data=await api('/api/draft',edit);
      if(ticket!==worldTicket)return;
      drawWorld(data,op);
      worldDraft=edit;$('gen-apply').disabled=false;
      const main=data.sources[id+'-ground'].roads?.find(l=>l.kind==='highway')||data.sources[id+'-ground'].roads?.find(l=>l.points[0][1]===0);
      const roadInfo=main?main.kind.replace('_',' ')+' · '+main.width.toFixed(1)+' m · '+main.lanes+' lanes':null;
      summary.textContent=[type==='fringe'?'Woodland edge':type[0].toUpperCase()+type.slice(1),span+' m across',roadInfo,data.objects+' objects',Object.keys(objects).length?'Adds east of the scene':'New region'].filter(Boolean).join(' · ');
    }catch(e){if(ticket===worldTicket)summary.textContent=e.message;}
  },100);
}
for(const field of document.querySelectorAll('.gen-controls input,.gen-controls select'))field.oninput=queueWorld;
$('gen-layout').addEventListener('change',()=>{
  const relief=$('gen-relief');
  if($('gen-layout').value==='mountain'){
    relief.dataset.previous=relief.value;relief.value=55;
  }else if(relief.dataset.previous){
    relief.value=relief.dataset.previous;delete relief.dataset.previous;
  }
  queueWorld();
});
for(const [key,delta] of [['prev',-1],['next',1]]){
  $('gen-'+key).onclick=()=>{
    $('gen-seed').value=($('gen-seed').valueAsNumber+delta)>>>0;queueWorld();
  };
}
$('gen-close').onclick=()=>$('generator').close();
$('generator').onclose=()=>{worldTicket++;clearTimeout(worldTimer);worldDraft=null;};
$('gen-apply').onclick=async()=>{
  if(!worldDraft)return;
  const edit=worldDraft;worldDraft=null;
  $('gen-apply').disabled=true;
  try{
    await perform('edit',edit.ops,edit.base_revision);
    $('generator').close();select(edit.ops[0].id+'-ground');frame();
  }catch(e){$('gen-summary').textContent=e.message+' Change a setting to preview again.';}
};

// Rust supplies lane count, clear runs and crossing stations in region space.
// Rasterize once into the ground mask, never as per-frame decal meshes.
function paintStreet(ctx,road,n,meters){
  const {points,kind,lanes,width,crossings,runs}=road;
  if(!lanes||kind==='alley')return;
  const vertical=points[0][1]===0 && points.at(-1)[1]===1;
  const unit=n/meters;
  function center(t){
    if(!vertical)return [n*t,n*points[0][1]];
    const v=t*(points.length-1),i=Math.min(points.length-2,Math.floor(v));
    return [(points[i][0]+(points[i+1][0]-points[i][0])*(v-i))*n,n*t];
  }
  const white='#ffff00',amber='#ff00ff';
  ctx.save();ctx.lineCap='butt';
  for(const [a,b] of runs){
    function stripe(offset,thickness,color,dashed){
      const steps=vertical?Math.max(1,Math.ceil((b-a)*48)):1;
      ctx.beginPath();
      for(let k=0;k<=steps;k++){
        const [x,y]=center(a+(b-a)*k/steps);
        ctx.lineTo(x+(vertical?offset*unit:0),y+(vertical?0:offset*unit));
      }
      ctx.lineWidth=Math.max(1.25,thickness*unit);
      ctx.strokeStyle=color;ctx.setLineDash(dashed?[2.6*unit,3.4*unit]:[]);ctx.stroke();
    }
    if(lanes===4){
      for(const sign of [-1,1]){
        stripe(sign*.19,.14,amber,false);
        stripe(sign*width*.25,.15,white,true);
        stripe(sign*(width*.5-.23),.14,white,false);
      }
    }else if(lanes===2&&kind!=='residential')stripe(0,.15,amber,true);
  }
  for(const [t,sign] of crossings){
    const [x,y]=center(t);
    const [dx,dy]=center(Math.min(1,t+.001));
    ctx.save();ctx.translate(x,y);ctx.rotate(Math.atan2(dy-y,dx-x));ctx.scale(unit,unit);
    ctx.fillStyle=white;
    const bars=Math.max(3,Math.floor(width/.82)),step=width/bars;
    for(let i=0;i<bars;i++)ctx.fillRect(-.96,-width/2+(i+.25)*step,1.92,step*.5);
    if(!vertical&&lanes>1)ctx.fillRect(sign*1.85-.16,sign>0?-width/2+.14:.1,.32,width*.5-.24);
    ctx.restore();
  }
  ctx.restore();
}
// Project models use the same Rust solver for standalone previews and committed geometry.
const mb=k=>$('mb-'+k);
const vectors={size:'Size · m',offset:'Offset · m',rotation:'Rotate · °',socket:'Socket ±1',pivot:'Pivot ±1',end:'End ±1'};
let studio;
function starter(){
 const root={id:'base',shape:'box',size:[3,.55,1.8],offset:[0,.7,0],color:'#475866'};
 const nodes=[root];
 for(const x of [-1,1])for(const z of [-1,1]){
   const id='wheel'+nodes.length;
   nodes.push({id,parent:'base',shape:'cylinder',size:[.84,.29,.84],rotation:[90,0,0],offset:[x,-.28,z*.92],color:'#282b30'});
   nodes.push({id:id+'-hub',parent:id,shape:'cylinder',size:[.42,.34,.42],detail:2,color:'#adb5bc'});
 }
 nodes.push(
 {id:'cab',parent:'base',shape:'box',size:[1.07,1.38,1.47],offset:[-.82,.97,0],color:'#d69839'},
 {id:'glass',parent:'cab',shape:'box',size:[1.1,.79,1.5],offset:[0,.12,0],color:'#3b5b70',detail:1},
 {id:'mast',parent:'base',shape:'box',size:[.57,.98,.66],offset:[.34,.73,0],color:'#e0a349'},
 {id:'boom',parent:'mast',socket:[0,1,0],pivot:[-1,0,0],shape:'box',size:[3.4,.36,.49],rotation:[0,0,32],limits:[[0,0,-10],[0,0,80]],color:'#e4aa4c'},
 {id:'tip',parent:'boom',socket:[1,0,0],shape:'cylinder',rotation:[90,0,0],size:[.47,.69,.47],color:'#475562'},
 {id:'fork',parent:'boom',socket:[1,0,0],pivot:[0,1,0],shape:'box',size:[.18,1.3,1.02],keep_level:true,color:'#536275'});
 for(const z of [-.38,.38])nodes.push({id:z<0?'fork-left':'fork-right',parent:'fork',shape:'box',size:[1.06,.09,.15],offset:[.46,-.6,z],color:'#303a42'});
 const box=(id,parent,size,offset,color,detail=2)=>nodes.push({id,parent,shape:'box',size,offset,color,detail});
 const dark='#343e47',yellow='#e6a135',silver='#afbdc4';
 box('roof','cab',[1.24,.12,1.61],[0,.74,0],dark,1);
 box('counterweight','base',[.32,.65,1.65],[-1.55,.1,0],yellow,1);
 box('bumper','base',[.2,.22,1.9],[1.54,-.14,0],dark,1);
 for(const side of [-1,1]){
  const k=side===1?'R':'L';
  for(const x of [-.53,.53])box(k+(x<0?'rear':'front'),'cab',[.09,.88,.09],[x,.12,.74*side],dark,1);
  box(k+'door','cab',[.062,.85,.055],[.02,.12,.755*side],dark);
  box(k+'step','base',[.91,.09,.28],[-.2,-.12,side*.99],silver);
  box(k+'lamp','base',[.14,.16,.31],[1.54,.14,side*.64],'#ffc478');
  box(k+'rail','boom',[2.88,.055,.045],[0,.085,side*.257],dark,3);
  nodes.push({id:k+'ram',parent:'base',offset:[1.24,.24,.34*side],to:'boom',end:[.21,-1,.96*side],shape:'cylinder',size:[.113,1,.113],color:silver,detail:1});
  for(let n=0;n<5;n++)box(k+'vent'+n,'base',[.06,.2,.035],[.32+n*.088,0,side*.912],dark,4);
 }
 nodes.push({id:'beacon',parent:'cab',shape:'cylinder',offset:[-.32,.92,0],size:[.15,.23,.15],color:'#ef772a',detail:2});
 return {version:1,nodes};
}
function options(el,pairs){el.replaceChildren(...pairs.map(([v,text])=>new Option(text,v)))}
function setFamily(key){
 const s=studio;
 s.new=!Object.hasOwn(s.models,key);s.key=key;
 s.def=structuredClone(!s.new?s.models[key]:(key===':blank'?{version:1,nodes:starter().nodes.slice(0,1)}:starter()));
 s.local=Boolean(s.object&&key===s.object.prefab);
 mb('scope').value=s.local?'one':'family';mb('scope').disabled=!s.local;
 mb('name').disabled=!s.new;
 let i=1;while(s.models['design-'+i])i++;
 mb('name').value=s.new?'design-'+i:key;
 mb('detail').value=s.local?s.object.level??4:4;
 s.patches=s.local?structuredClone(s.object.overrides??{}):{};
 s.idx=key===':handler'?s.def.nodes.findIndex(n=>n.id==='boom'):0;
 showPart();
}
async function openBuilder(id){
 const data=await api('/api/models');
 if($('builder').open)return;
 studio={...data,object:objects[id],angle:.64,pitch:.38,library:{search:0,load:0,matches:[],offset:0}};
 options(mb('family'),[[':handler','New · cargo handler'],[':blank','New · blank'],...Object.keys(data.models).map(k=>[k,k])]);
 mb('family').value=studio.object?.prefab??':handler';
 mb('library').open=false;mb('source').value='0';mb('prev').hidden=mb('next').hidden=true;
 mb('library-search').value=mb('library-tags').value='';
 options(mb('library-results'),[['','Search the library']]);
 mb('library-status').textContent='';
 $('builder').showModal();setFamily(mb('family').value);
 updateLibraryControls();
}
const isLocal=()=>mb('scope').value==='one';
const isBuilderActive=s=>s===studio&&$('builder').open;
function updateLibraryControls(){
 const library=studio.library;
 const ready=library.enabled===true&&!library.searching;
 mb('library-results').disabled=!ready||!library.matches.length;
 mb('library-load').disabled=!ready||!mb('library-results').value||library.loading||library.committing;
 mb('library-save').disabled=!library.enabled||isLocal()||mb('save').disabled||library.saving;
 mb('library-tags').disabled=library.enabled===false||isLocal();
}
async function searchLibrary(delay=0,message=''){
 const s=studio,library=s.library,ticket=++library.search;
 ++library.load;
 library.loading=false;
 clearTimeout(library.timer);
 const q=mb('library-search').value.trim(),stock=mb('source').value,offset=library.offset;
 library.searching=true;
 updateLibraryControls();
 mb('library-status').textContent=message||'Searching…';
 library.timer=setTimeout(async()=>{
   try{
     const result=await api('/api/assets?'+new URLSearchParams({q,stock,offset}));
     if(!isBuilderActive(s)||library.search!==ticket)return;
     library.enabled=result.enabled===true;
     library.matches=result.matches??[];
     mb('prev').hidden=stock!=='1'||!offset;
     mb('next').hidden=stock!=='1'||!result.more;
     const matches=library.matches.map(({key,name,tags,count,size_m})=>[
       key,stock==='1'?name+' · '+count+' parts':[name+' · '+key.slice(0,6),tags,`${count} parts`,Array.isArray(size_m)?size_m.join(' × ')+' m':''].filter(Boolean).join(' · ')
     ]);
     options(mb('library-results'),[['',matches.length?'Select a saved model':'No saved models found'],...matches]);
     mb('library-status').textContent=library.enabled?(message||(matches.length?'':'No matching models.')):'The local library is unavailable.';
   }catch(e){
     if(!isBuilderActive(s)||library.search!==ticket)return;
     library.matches=[];
     options(mb('library-results'),[['','Library search failed']]);
     mb('library-status').textContent=e.message;
   }finally{
     if(isBuilderActive(s)&&library.search===ticket){
       library.searching=false;
       updateLibraryControls();
     }
   }
 },delay);
}
async function saveLibraryModel(){
 const s=studio,library=s.library,name=mb('name').value.trim();
 if(!/^[A-Za-z0-9_-]{1,64}$/.test(name)){
   mb('library-status').textContent='Use 1–64 letters, numbers, underscores or hyphens for the family ID.';
   mb('name').focus();
   return;
 }
 library.saving=true;
 updateLibraryControls();
 mb('library-status').textContent='Saving family…';
 try{
   const {created}=await api('/api/assets',{name,tags:mb('library-tags').value.trim(),definition:s.def});
   if(isBuilderActive(s)){mb('source').value='0';library.offset=0;mb('library-search').value='';searchLibrary(0,created?'Saved '+name+' to the library.':'Reused existing model. Name and tags saved.');}
 }catch(e){
   if(isBuilderActive(s))mb('library-status').textContent=e.message;
 }finally{
   library.saving=false;
   if(isBuilderActive(s))updateLibraryControls();
 }
}
async function loadLibraryModel(){
 const s=studio,library=s.library,ticket=++library.load,preview=s.ticket;
 const selected=library.matches[mb('library-results').selectedIndex-1];
 if(!selected)return;
 library.loading=true;
 updateLibraryControls();
 mb('library-status').textContent='Loading family…';
 try{
   const {definition}=await api('/api/asset?'+new URLSearchParams({key:selected.key}));
   if(!isBuilderActive(s)||library.load!==ticket)return;
   if(s.ticket!==preview){
     mb('library-status').textContent='The draft changed. Select Load as new draft to try again.';
     return;
   }
   s.new=true;s.local=false;s.idx=0;s.patches={};s.def=definition;
   mb('family').querySelector('option[value=":library"]')?.remove();
   mb('family').add(new Option('Library draft · '+selected.name,':library'),0);
   mb('family').value=':library';
   mb('scope').value='family';mb('scope').disabled=true;
   let name=selected.name,i=2;
   while(Object.hasOwn(s.models,name)){
     const suffix='-'+i++;
     name=selected.name.slice(0,64-suffix.length)+suffix;
   }
   mb('name').value=name;mb('name').disabled=false;
   mb('detail').value=4;
   mb('library-tags').value=selected.tags??'';
   showPart();
   mb('library-status').textContent='Loaded '+selected.name+' as a new draft.';
 }catch(e){
   if(isBuilderActive(s)&&library.load===ticket)mb('library-status').textContent=e.message;
 }finally{
   if(isBuilderActive(s)&&library.load===ticket){
     library.loading=false;
     updateLibraryControls();
   }
 }
}
function currentNode(){
 const n=studio.def.nodes[studio.idx];
 return isLocal()?{...n,...studio.patches[n.id]}:n;
}
function showPart(){
 const s=studio,ns=s.def.nodes,n=currentNode(),local=isLocal();
 options(mb('part'),ns.map((p,i)=>[i,p.id]));mb('part').value=s.idx;
 options(mb('parent'),[['','Root'],...ns.slice(0,s.idx).map(p=>[p.id,p.id])]);
 mb('parent').value=n.parent||'';
 options(mb('to'),[['','None'],...ns.slice(0,s.idx).map(p=>[p.id,p.id])]);
 mb('to').value=n.to||'';mb('level').checked=!!n.keep_level;
 mb('to').disabled=local;mb('level').disabled=local||!!n.to;

 mb('shape').value=n.shape;mb('color').value=n.color;mb('min').value=n.detail??0;
 for(const key of ['parent','shape','min','add','remove'])mb(key).disabled=local;
 mb('reset').hidden=!local;mb('place').hidden=s.new||local;
 mb('save').textContent=local?'Apply to instance':s.new?'Create and place':'Update family';
 mb('vectors').replaceChildren();
 for(const [k,label] of Object.entries(vectors)){
   if(k==='end'&&!n.to)continue;
   const row=document.createElement('div');row.append(label);
   for(let i=0;i<3;i++){
     const f=document.createElement('input');f.type='number';f.step=k==='rotation'?'1':'.05';
     f.setAttribute('aria-label',k+' '+'XYZ'[i]);f.value=n[k]?.[i]??0;
     f.disabled=(local&&['pivot','socket','end'].includes(k))||(!!n.to&&(['pivot','rotation'].includes(k)||k==='size'&&i===1));
     f.oninput=()=>{const v=[...(currentNode()[k]??[0,0,0])];v[i]=f.valueAsNumber;patchNode(k,v)};
     row.append(f);
   }
   mb('vectors').append(row);
 }
 previewModel();
}
function patchNode(k,value){
 const n=studio.def.nodes[studio.idx];
 const dst=isLocal()?(studio.patches[n.id]??={}):n;
 dst[k]=value;previewModel();
}
function renderModel(){
 const s=studio;if(!s.scene)return;
 const node=mb('view'),eye=new THREE.PerspectiveCamera(38,node.width/node.height,.01,100000);
 const v=new THREE.Vector3().setFromSphericalCoords(s.radius*3.35,Math.PI/2-s.pitch,s.angle);
 eye.position.copy(s.target).add(v);eye.lookAt(s.target);
 const ratio=renderer.getPixelRatio(),size=renderer.getSize(new THREE.Vector2());
 try{
   renderer.setPixelRatio(1);renderer.setSize(node.width,node.height,false);renderer.render(s.scene,eye);
   node.getContext('2d').drawImage(renderer.domElement,0,0);
 }finally{renderer.setPixelRatio(ratio);renderer.setSize(size.x,size.y,false);invalidate()}
}
function releaseStudio(s){if(s?.scene)s.scene.traverse(m=>m.material?.dispose())}
function previewModel(){
 const s=studio;clearTimeout(s.timer);
 const ticket=s.ticket=(s.ticket||0)+1;
 mb('save').disabled=mb('place').disabled=true;
 updateLibraryControls();
 s.timer=setTimeout(async()=>{
 try{
   const data=await api('/api/model-preview',{definition:s.def,level:+mb('detail').value,overrides:isLocal()?s.patches:{}});
   if(!isBuilderActive(s)||s.ticket!==ticket)return;
   releaseStudio(s);
   const scene=s.scene=new THREE.Scene();scene.background=new THREE.Color('#212832');
   const sun=new THREE.DirectionalLight('#ffe4c2',3.1);sun.position.set(4,8,5);
   scene.add(sun,new THREE.HemisphereLight('#e4efff','#a9a5a2',1.7));
   for(const [i,p] of data.parts.entries()){
     const m=new THREE.Mesh(geometries[p.shape],new THREE.MeshStandardMaterial({color:p.color,roughness:.73,emissive:data.ids[i]===currentNode().id?'#402311':'#000000'}));
     m.position.fromArray(p.p);m.scale.fromArray(p.s);m.rotation.set(...p.r.map(x=>x*degrees));scene.add(m);
   }
   const box=new THREE.Box3().setFromObject(scene),size=box.getSize(new THREE.Vector3());
   s.target=box.getCenter(new THREE.Vector3());s.radius=Math.max(.01,size.length()/2);
   renderModel();
   mb('count').textContent=data.parts.length+' / '+s.def.nodes.length+' parts · L'+mb('detail').value;
   mb('note').textContent=size.toArray().map(x=>x.toFixed(2)).join(' × ')+' m · '+(isLocal()?'Local overrides':s.new?'New definition':'All linked instances');
   mb('save').disabled=mb('place').disabled=false;
   updateLibraryControls();
 }catch(e){if(isBuilderActive(s)&&s.ticket===ticket)mb('note').textContent=e.message}
 },65);
}
async function commitModel(place){
 const s=studio,id=mb('name').value.trim(),ops=[];
 if(s.new&&Object.hasOwn(s.models,id)){mb('note').textContent='Choose a new family ID.';return}
 let selectedId=s.object?.id;
 if(isLocal()){
   for(const part of new Set([...Object.keys(s.object.overrides??{}),...Object.keys(s.patches)])){
     const patch=s.patches[part];
     if(JSON.stringify(patch)!==JSON.stringify(s.object.overrides?.[part]))ops.push({op:'edit_part',model:id,part,instance:selectedId,reset:!patch,patch:patch||{}});
   }
   if(+mb('detail').value!==(s.object.level??4))ops.push({op:'model_level',id:selectedId,level:+mb('detail').value});
 }else{
   ops.push({op:'define_model',id,definition:s.def});
   if(place||s.new){
     selectedId=unique(id);
     let x=0;
     for(const key of Object.keys(objects)){const b=boundsOf(key);if(b)x=Math.max(x,b.max.x+1)}
     const min=new THREE.Box3().setFromObject(s.scene).min;
     ops.push({op:'add',object:{id:selectedId,prefab:id,position:[x-min.x,-min.y,0],level:+mb('detail').value}});
   }
 }
 if(!ops.length){$('builder').close();return}
 s.library.committing=true;
 ++s.library.load;
 s.library.loading=false;
 mb('save').disabled=mb('place').disabled=true;
 updateLibraryControls();
 try{
   await perform('edit',ops,s.revision);
   if(isBuilderActive(s))$('builder').close();
   if(selectedId){select(selectedId);frame()}
 }catch(e){
   if(!isBuilderActive(s))return;
   s.library.committing=false;
   mb('note').textContent=e.message;
   mb('save').disabled=mb('place').disabled=false;
   updateLibraryControls();
 }
}
mb('family').onchange=e=>{
 mb('family').querySelector('option[value=":library"]')?.remove();
 setFamily(e.target.value);
};
mb('library').ontoggle=()=>{
 if(!studio||!isBuilderActive(studio)||!mb('library').open)return;
 searchLibrary();
};
mb('source').onchange=()=>{studio.library.offset=0;searchLibrary()};
mb('prev').onclick=()=>{studio.library.offset=Math.max(0,studio.library.offset-12);searchLibrary()};
mb('next').onclick=()=>{studio.library.offset+=12;searchLibrary()};
mb('library-search').oninput=()=>{studio.library.offset=0;searchLibrary(160)};
mb('library-results').onchange=()=>{
 ++studio.library.load;
 studio.library.loading=false;
 mb('library-status').textContent='';
 updateLibraryControls();
};
mb('library-save').onclick=saveLibraryModel;
mb('library-load').onclick=loadLibraryModel;
mb('name').oninput=()=>{
 if(!studio.library.loading)return;
 ++studio.library.load;
 studio.library.loading=false;
 mb('library-status').textContent='The family ID changed. Select Load as new draft to try again.';
 updateLibraryControls();
};
mb('part').onchange=e=>{studio.idx=+e.target.value;showPart()};
mb('scope').onchange=showPart;
mb('shape').onchange=e=>patchNode('shape',e.target.value);
mb('color').oninput=e=>patchNode('color',e.target.value);
mb('min').oninput=e=>patchNode('detail',e.target.valueAsNumber);
mb('detail').oninput=previewModel;
mb('to').onchange=e=>{
 const n=studio.def.nodes[studio.idx];
 n.to=e.target.value||null;
 if(n.to){n.rotation=[0,0,0];n.pivot=[0,0,0];n.keep_level=false;delete n.limits}
 showPart();
};
mb('level').onchange=e=>patchNode('keep_level',e.target.checked);
mb('parent').onchange=e=>patchNode('parent',e.target.value||null);
mb('add').onclick=()=>{
 const ns=studio.def.nodes;let i=1;while(ns.some(n=>n.id==='part-'+i))i++;
 ns.push({id:'part-'+i,parent:currentNode().id,shape:'box',color:'#b99d75',size:[.5,.5,.5],socket:[0,1,0],pivot:[0,-1,0]});
 studio.idx=ns.length-1;showPart();
};
mb('remove').onclick=()=>{
 const ns=studio.def.nodes;
 if(ns.length===1||ns.some(n=>n.parent===currentNode().id||n.to===currentNode().id)){mb('note').textContent='Keep one part and move children first.';return}
 ns.splice(studio.idx,1);studio.idx=0;showPart();
};
mb('reset').onclick=()=>{delete studio.patches[currentNode().id];showPart()};
mb('view').onpointerdown=e=>{e.target.setPointerCapture(e.pointerId)};
mb('view').onpointermove=e=>{if(e.target.hasPointerCapture(e.pointerId)){studio.angle-=e.movementX*.012;studio.pitch=THREE.MathUtils.clamp(studio.pitch+e.movementY*.01,-1.5,1.5);renderModel()}};
mb('turn').onclick=()=>{studio.angle+=Math.PI/2;renderModel()};
mb('iso').onclick=()=>{studio.angle=.64;studio.pitch=.38;renderModel()};
mb('save').onclick=()=>commitModel(false);
mb('place').onclick=()=>commitModel(true);
mb('close').onclick=()=>$('builder').close();
mb('edit').onclick=()=>run(()=>openBuilder(selected));
$('builder').onclose=()=>{
 if(!studio||$('builder').open)return;
 clearTimeout(studio.timer);
 clearTimeout(studio.library.timer);
 releaseStudio(studio);
 studio=null;
};

// Timeline uses bounded Rust-evaluated pages. Keep the editable matrices intact.
let motion=null;
const clockUI=$('motion'), scrub=$('motion-frame');
function pauseMotion(){
  if(!motion)return;
  motion.seq++;
  cancelAnimationFrame(motion.raf);
  motion.playing=false;
  $('motion-play').textContent='Play';
}
function stopMotion(){
  if(!motion)return;
  pauseMotion();
  for(const {mesh,index,original,culled} of motion.parts){
    mesh.setMatrixAt(index,original);mesh.instanceMatrix.needsUpdate=true;mesh.frustumCulled=culled;
  }
  camera.position.copy(motion.eye);target.copy(motion.aim);
  motion=null;clockUI.close();invalidate();
}
async function seekMotion(frame){
  const m=motion;
  if(!m)return;
  const request=++m.seq;
  if(!m.page || frame<m.page.start || frame>=m.page.start+m.page.rows.length){
    const page=await api('/api/timeline?start='+Math.floor(frame/48)*48);
    if(m!==motion||request!==m.seq)return;
    if(page.revision!==revision){stopMotion();throw Error('Scene changed. Reopen timeline.');}
    m.page=page;
  }
  const {fps,frames,start,rows}=m.page;
  const row=rows[frame-start];
  if(!row){stopMotion();throw Error('Outside timeline');}
  if(!m.ready){
    m.ready=true;
    for(const mesh of meshes.values())mesh.userData.ids.forEach((id,index)=>{
      if(!Object.hasOwn(row,id))return;
      const original=new THREE.Matrix4();mesh.getMatrixAt(index,original);
      m.parts.push({mesh,index,original,id,culled:mesh.frustumCulled});
    });
  }
  const mat=new THREE.Matrix4();
  for(const {mesh,index,original,id} of m.parts){
    mat.makeTranslation(...row[id]);
    if(id.endsWith('-tram')&&objects[id]?.prefab===id){
      const i=frame-start,a=rows[Math.max(0,i-1)][id],b=rows[Math.min(rows.length-1,i+1)][id];
      const dx=b[0]-a[0],dz=b[2]-a[2];
      if(Math.hypot(dx,dz)>1e-5){
        const yaw=Math.atan2(dx,dz)-objects[id].yaw*Math.PI/180;
        const [x,y,z]=objects[id].position;
        mat.multiply(new THREE.Matrix4().makeTranslation(x,y,z))
          .multiply(new THREE.Matrix4().makeRotationY(yaw-Math.round(yaw/Math.PI)*Math.PI))
          .multiply(new THREE.Matrix4().makeTranslation(-x,-y,-z));
      }
    }
    mat.multiply(original);
    mesh.setMatrixAt(index,mat);mesh.instanceMatrix.needsUpdate=true;mesh.frustumCulled=false;
  }
  if(row['@eye'])camera.position.fromArray(row['@eye']);
  if(row['@aim'])target.fromArray(row['@aim']);
  scrub.max=frames-1;scrub.value=frame;
  $('motion-info').textContent=frame+' / '+(frames-1)+' · '+fps+' fps';
  invalidate();
}
async function openMotion(frame=0){
  stopMotion();
  motion={parts:[],seq:0,eye:camera.position.clone(),aim:target.clone()};
  clockUI.show();
  try{await seekMotion(frame)}catch(e){stopMotion();throw e}
}
$('motion-open').onclick=()=>run(()=>openMotion());
$('motion-close').onclick=stopMotion;
clockUI.oncancel=stopMotion;
scrub.oninput=()=>{pauseMotion();run(()=>seekMotion(+scrub.value))};
$('motion-play').onclick=()=>{
  const m=motion;
  if(!m?.page)return;
  if(m.playing)return pauseMotion();
  const {fps,frames}=m.page;
  const start=performance.now()-(+scrub.value===frames-1?0:+scrub.value)*1000/fps;
  m.playing=true;$('motion-play').textContent='Pause';
  const tick=async()=>{
    if(m!==motion||!m.playing)return;
    const frame=Math.min(frames-1,Math.floor((performance.now()-start)*fps/1000));
    if(frame!==+scrub.value)await seekMotion(frame);
    if(m!==motion||!m.playing)return;
    if(frame===frames-1)return pauseMotion();
    m.raf=requestAnimationFrame(()=>run(tick));
  };
  run(tick);
};
$('motion-key').onclick=()=>run(async()=>{
  if(!motion?.page)return;
  const frame=+scrub.value;
  const ops=[['@eye',camera.position],['@aim',target]].map(([id,v])=>({op:'key',id,frame,value:v.toArray()}));
  stopMotion();await perform('edit',ops,revision);await openMotion(frame);
});

let studySeed=42,studyTicket=0,towers=false;
function floorCard(canvas,plan){
  const ctx=canvas.getContext('2d');
  canvas.width=canvas.height=560;
  ctx.fillStyle='#efe6d4';ctx.fillRect(0,0,560,560);
  ctx.translate(280,280);ctx.scale(34,34);
  for(const [x,z,w,d,angle,color] of plan.boxes){
    ctx.save();ctx.translate(x,z);ctx.rotate(-angle*Math.PI/180);
    ctx.fillStyle=color;ctx.fillRect(-w/2,-d/2,w,d);ctx.restore();
  }
  ctx.fillStyle='#233449';ctx.beginPath();ctx.arc(0,0,1.45,0,Math.PI*2);ctx.fill();
  ctx.fillStyle='white';ctx.textAlign='center';ctx.font='bold .54px system-ui';ctx.fillText('Stairs',0,.16);
  if(plan.exit_path){
    ctx.beginPath();ctx.strokeStyle='#be601a';ctx.lineWidth=.15;
    for(const [x,z] of plan.exit_path)ctx.lineTo(x,z);
    ctx.stroke();
  }
  for(const room of plan.rooms){
    ctx.lineWidth=.145;ctx.strokeStyle='#00855c';ctx.beginPath();
    for(const [x,z] of room.path)ctx.lineTo(x,z);
    ctx.stroke();
    ctx.fillStyle=room.reachable?'#17312d':'#a32323';ctx.font='bold .64px system-ui';
    ctx.fillText(room.use+' · '+(room.reachable?room.meters.toFixed(1)+' m':'blocked'),room.side==='west'?-4:4,6.7);
  }
}
function towerCard(c,data){
  const shot=new THREE.Scene(),eye=new THREE.PerspectiveCamera(36,1,.1,500);
  const sun=new THREE.DirectionalLight('#ffebc9',3.2);
  sun.position.set(-12,22,10);
  shot.background=new THREE.Color('#a5bdcc');
  shot.add(sun,new THREE.HemisphereLight('#eef6ff','#937666',1.8));
  const old=renderer.getSize(new THREE.Vector2()),ratio=renderer.getPixelRatio();
  const meshes=[],box=new THREE.Box3();
  try{
    const terrain=new Map();
    for(const batch of Object.values(data.batches)){
      const mesh=buildMesh(batch,standard,data.sources,terrain);
      meshes.push(mesh);shot.add(mesh);box.expandByObject(mesh);
    }
    const center=box.getCenter(new THREE.Vector3());
    eye.position.set(.49,.43,1).normalize().multiplyScalar(box.getSize(new THREE.Vector3()).length()*1.51).add(center);
    eye.lookAt(center);
    c.width=c.height=560;
    renderer.setPixelRatio(1);renderer.setSize(c.width,c.height,false);renderer.render(shot,eye);
    c.getContext('2d').drawImage(renderer.domElement,0,0);
  }finally{
    for(const mesh of meshes){mesh.geometry.dispose();mesh.dispose()}
    renderer.setPixelRatio(ratio);renderer.setSize(old.x,old.y,false);invalidate();
  }
}
$('exit-study').onclick=()=>$('explore').close();
$('study-roll').onclick=()=>{studySeed=(studySeed+1)>>>0;openStudies()};
$('study-text').onkeydown=e=>{if(e.key==='Enter')openStudies()};
$('reset-rooms').onclick=()=>run(async()=>{await change([{op:'reset_room_taste'}]);await openStudies()});
$('study-reset').onclick=()=>run(async()=>{await change([{op:towers?'reset_tower_taste':'reset_taste'}]);await openStudies()});
async function openStudies(text,architecture=towers){
  towers=architecture;
  $('study-title').textContent=towers?'Tower studies':'Lake studies';
  $('explore').setAttribute('aria-label',$('study-title').textContent);
  $('study-text').hidden=towers;
  $('reset-rooms').hidden=!towers;
  $('study-help').textContent=towers?'Green paths lead to stairs. Orange leads outside. Reroll to compare furnishings.':'Plan view · blue water, pale buildings, dark vegetation. Preferences stay in this project.';
  if(text)$('study-text').value=text;
  if(!$('explore').open)$('explore').showModal();
  const ticket=++studyTicket, box=$('studies'),status=$('study-status');
  box.replaceChildren();status.textContent='Preparing alternatives…';
  try{
    const batch=await api('/api/choices',{architecture,text:architecture?undefined:$('study-text').value,seed:studySeed,id:unique(architecture?'spire':'valley'),origin:target.toArray().map((v,i)=>i===1?0:v)});
    if(ticket!==studyTicket)return;
    status.textContent='Seed '+batch.seed+' · '+batch.votes+' comparisons · '+(architecture?batch.room_votes+' room votes · ':'')+(batch.votes?'Ranked by your choices':'Choose a favorite to start learning');
    for(const [rank,{op,index,map,parts,plates}] of batch.choices.entries()){
      const card=document.createElement('section'),c=document.createElement('canvas');
      c.width=c.height=144;
      const ctx=c.getContext('2d');
      let draft;
      if(architecture){
        const data=draft=await api('/api/draft',{base_revision:batch.revision,ops:[op]});
        if(ticket!==studyTicket)return;
        towerCard(c,data);
      }else map.forEach((v,k)=>{
        const h=Math.min(1,v/34);
        ctx.fillStyle=v===0?'#388fb4':v===1?'#998575':v===2?'#fff2c6':v===240?'#233d30':'rgb('+[79+139*h,110+99*h,84+112*h].join(',')+')';
        ctx.fillRect(k%144,Math.floor(k/144),1,1);
      });
      const title=document.createElement('h3'),note=document.createElement('small'),actions=document.createElement('div');
      title.textContent=rank===2?'Wildcard':(batch.votes?'Rank ':'Option ')+(rank+1);
      note.textContent=architecture?plates+' slabs · '+op.twist+'° · '+parts.toLocaleString()+' parts':Math.round(op.density*100)+'% density · '+Math.round(op.radius*256)+' m lake · '+parts.toLocaleString()+' parts';
      actions.className='pane-head';
      actions.append(button('Prefer','',()=>run(async()=>{
        await perform('edit',batch.choices.filter(other=>other.index!==index).map(other=>({op:architecture?'prefer_tower':'prefer',seed:batch.seed,winner:index,loser:other.index})),batch.revision);
        studySeed=(batch.seed+1)>>>0;
        await openStudies();
      })),button('Build','action',()=>run(async()=>{
        await perform('edit',[op],batch.revision);
        $('explore').close();
        if(architecture){
          select(op.id+'-0-0');
          for(const key of Object.keys(objects))if(key.startsWith(op.id+'-'))selection.add(key);
          frame();select(null);return;
        }
        select(op.id+'-11-ground');
        for(const key of Object.keys(objects))if(key.startsWith(op.id+'-')&&key.endsWith('-ground'))selection.add(key);
        frame();select(null);
      })));
      if(draft?.plan){
        let floor=false,previous;
        const summary=document.createElement('small');
        const refreshRoutes=()=>{
          const routes=draft.plan.routes;
          summary.textContent=routes.reduce((n,r)=>n+r.reachable,0)+' / '+routes.reduce((n,r)=>n+r.rooms,0)+' rooms linked to entrances';
          const issue=routes.find(r=>r.first_break);
          if(issue)summary.textContent+=' · '+(issue.obstruction||issue.first_break);
        };
        refreshRoutes();
        const like=button('Prefer these rooms','',()=>run(async()=>{
          await perform('edit',[{op:'prefer_rooms',winner:op.room_seed,loser:previous}],batch.revision);
          batch.revision=revision;like.disabled=true;like.textContent='Preference saved';
        }));
        like.hidden=true;
        const toggle=button('Floor plan','',()=>{
          floor=!floor;
          if(floor)floorCard(c,draft.plan);else towerCard(c,draft);
          toggle.textContent=floor?'Tower':'Floor plan';
        });
        const roll=button('Reroll rooms','',()=>run(async()=>{
          const next={...op,room_seed:((op.room_seed??op.seed)+1)>>>0};
          const updated=await api('/api/draft',{base_revision:batch.revision,ops:[next]});
          if(ticket!==studyTicket||!updated.plan)return;
          previous=op.room_seed??op.seed;
          draft=updated;op.room_seed=next.room_seed;refreshRoutes();
          like.hidden=false;like.disabled=false;like.textContent='Prefer these rooms';
          floor=true;toggle.textContent='Tower';floorCard(c,updated.plan);
          roll.textContent='Rooms · '+op.room_seed;
        }));
        const row=document.createElement('div');row.className='pane-head';
        row.append(toggle,roll);
        card.append(title,c,note,row,summary,actions,like);box.append(card);continue;
      }
      card.append(title,c,note,actions);box.append(card);
    }
  }catch(e){if(ticket===studyTicket)status.textContent=e.message}
}

let walkTicket=0,walkFrame=0;
function stopWalk(){
  cancelAnimationFrame(walkFrame);
  walkTicket++;
}
$('walk-close').onclick=()=>$('walk').close();
$('walk').onclose=stopWalk;
$('walk-floor').onchange=$('walk-refresh').onclick=()=>run(()=>openWalk($('walk-floor').value));
$('walk-arrange').onclick=()=>run(async()=>{
 const id=$('walk-floor').value;
 await change([{op:'arrange',id,seed:revision,density:Number($('room-density').value),lifestyle:$('room-life').value}]);
 await openWalk(id);
});
async function openWalk(id){
  stopWalk();
  const ticket=walkTicket, picker=$('walk-floor'), map=$('walk-map');
  const ids=Object.keys(objects).filter(k=>objects[k+'-core']&&/-\d+-\d+$/.test(k)).sort((a,b)=>a.localeCompare(b,undefined,{numeric:true}));
  if(!ids.length)throw Error('Build a fitted loft in Tower studies first.');
  picker.replaceChildren(...ids.map(key=>new Option(key,key)));
  picker.value=id||([selected,selected?.replace(/-core$/,'')].find(k=>ids.includes(k))||ids[0]);
  if(!picker.value)throw Error('Unknown loft floor.');
  if(!$('walk').open)$('walk').showModal();
  $('walk-summary').textContent='Checking routes…';
  $('walk-detail').textContent='';
  map.hidden=true;
  for(const side of ['west','east'])$('walk-'+side).disabled=true;
  let plan;
  try{plan=await api('/api/walk',{revision,id:picker.value})}
  catch(error){if(ticket===walkTicket)$('walk-summary').textContent=error.message;return}
  if(ticket!==walkTicket)return;
  const tower=plan.tower;
  const connections=tower.west_east_by_floor;
  for(const option of picker.options){
    const index=Number(option.value.split('-').pop());
    if(option.value!==tower.tower+'-'+index||!connections[index])continue;
    const [west,east]=connections[index];
    option.textContent=option.value+(west&&east?'':!west&&!east?' · both disconnected':west?' · east disconnected':' · west disconnected');
  }
  $('walk-summary').textContent=tower.reachable+' / '+tower.rooms+' rooms connected to entrance · '+(tower.obstruction||tower.first_break||'Stairs clear');
  $('walk-detail').textContent=plan.nearby_obstacles.length?'Red · '+plan.nearby_obstacles.join(', '):'Green to stairs · orange to entrance on ground floor';
  map.hidden=false;floorCard(map,plan);
  for(const room of plan.rooms){
    const b=$('walk-'+room.side);
    b.disabled=!room.reachable;
    b.textContent=room.reachable?'Walk from '+room.side+' · '+room.meters.toFixed(2)+' m · '+Math.round(room.area_ft2)+' ft²':room.side+' blocked';
    b.onclick=()=>{
      cancelAnimationFrame(walkFrame);
      const path=room.path.concat(plan.exit_path?.slice().reverse()||[]);
      const start=performance.now();
      function tick(now){
        if(ticket!==walkTicket)return;
        const i=Math.min(path.length-1,Math.floor((now-start)/60));
        floorCard(map,plan);
        const ctx=map.getContext('2d');ctx.beginPath();ctx.arc(...path[i],.21,0,2*Math.PI);
        ctx.fillStyle='#145bde';ctx.fill();ctx.lineWidth=.06;ctx.strokeStyle='white';ctx.stroke();
        if(i<path.length-1)walkFrame=requestAnimationFrame(tick);
      }
      walkFrame=requestAnimationFrame(tick);
    };
  }
}

// One orthographic atlas per finish. Only cropped canvases survive the render.
const elevationCache=new Map();
let elevationTicket=0;
$('elev-close').onclick=()=>$('elevations').close();
$('elev-page').onchange=$('elev-finish').onchange=()=>run(openElevations);
async function openElevations(){
  const ticket=++elevationTicket,finish=$('elev-finish').value;
  const dialog=$('elevations'),grid=$('elev-grid'),status=$('elev-status');
  if(!dialog.open)dialog.showModal();
  grid.replaceChildren();status.textContent='Drawing elevations…';
  if(!elevationCache.has(finish)){
    const rows=await api('/api/elevations',{finish});
    if(ticket!==elevationTicket||!dialog.open)return;
    elevationCache.set(finish,rows);
  }
  const offset=Number($('elev-page').value)*9;
  const key=finish+offset;
  if(!elevationCache.has(key))elevationCache.set(key,drawElevations(elevationCache.get(finish).slice(offset,offset+9)));
  const titles=['Picture window','Bedroom window','Office glazing','Balcony','Entrance','Shopfront','Vent screen','Stair glazing','Cornice','Round arch','Oculus','Projecting bay','Steel grid','Shutters','Clerestory','Ribbon','French window','Twin lights','Factory','Café awning','Oriel','Privacy screen','Sash + planter','Triptych','Porthole','Sunbreakers','Lantern'];
  status.textContent='Select a piece to place at the view center · Previews use 4.8 m bays';
  elevationCache.get(key).forEach(({piece,canvas,count},i)=>{
    const b=document.createElement('button');b.type='button';
    b.append(canvas,titles[offset+i]+' · '+count);
    b.onclick=async()=>{
      if(![...dialog.querySelectorAll('input')].every(input=>input.reportValidity()))return;
      const width=Number($('elev-width').value),count=Number($('elev-count').value);
      const id=unique('front');
      const yaw=90*Math.round(Math.atan2(camera.position.x-target.x,camera.position.z-target.z)/(Math.PI/2));
      const shift=width*(count-1)/2;
      const position=[target.x-shift*Math.cos(yaw*degrees),0,target.z+shift*Math.sin(yaw*degrees)];
      grid.inert=true;
      try{
        await change([{op:'facade_kit',piece,id,width,count,finish,seed:42,position,yaw}]);
        dialog.close();select(id);target.set(position[0]+shift*Math.cos(yaw*degrees),1.6,position[2]-shift*Math.sin(yaw*degrees));
        const distance=Math.max(6,width*count/camera.aspect*1.35);
        camera.position.set(target.x+Math.sin(yaw*degrees)*distance,2.5+distance*.14,target.z+Math.cos(yaw*degrees)*distance);invalidate();
      }catch(e){status.textContent=e.message}
      finally{grid.inert=false}
    };
    grid.append(b);
  });
}
function drawElevations(rows,fit=false){
  const stage=new THREE.Scene(),materials=new Map(),eye=new THREE.OrthographicCamera(-9,9,6.75,-6.75,.1,60);
  stage.background=new THREE.Color('#26313c');
  eye.position.z=20;
  const sun=new THREE.DirectionalLight('#ffe6c9',2.65);sun.position.set(5,8,6);
  stage.add(sun,new THREE.HemisphereLight('#e4efff','#b8aba3',1.7));
  const old=renderer.getSize(new THREE.Vector2()),ratio=renderer.getPixelRatio(),planes=renderer.clippingPlanes;
  try{
    rows.forEach(({parts},i)=>{
      const group=new THREE.Group();
      group.position.set((i%3-1)*6,(1-Math.floor(i/3))*4.5-1.36,0);
      group.rotation.set(.24,-.31,0);
      for(const part of parts){
        const color=part.shape==='pane'?'#7196ae':part.color;
        if(!materials.has(color))materials.set(color,new THREE.MeshStandardMaterial({color}));
        const mesh=new THREE.Mesh(geometries[part.shape],materials.get(color));
        mesh.position.fromArray(part.p);mesh.scale.fromArray(part.s);mesh.rotation.set(...part.r.map(v=>v*degrees));
        group.add(mesh);
      }
      if(fit){
        const bounds=new THREE.Box3().setFromObject(group);
        const size=bounds.getSize(new THREE.Vector3());
        const center=bounds.getCenter(new THREE.Vector3()).sub(group.position);
        const factor=Math.min(4.95/size.x,3.52/size.y);
        group.scale.setScalar(factor);
        group.position.addScaledVector(center,-factor);
        group.position.y+=1.47;
      }
      stage.add(group);
    });
    renderer.clippingPlanes=[];renderer.setPixelRatio(1);renderer.setSize(864,648,false);
    renderer.render(stage,eye);
    return rows.map(({piece,parts},i)=>{
      const tile=document.createElement('canvas');tile.width=288;tile.height=216;
      tile.getContext('2d').drawImage(renderer.domElement,i%3*288,Math.floor(i/3)*216,288,216,0,0,288,216);
      return {piece,canvas:tile,count:parts.length};
    });
  }finally{
    for(const material of materials.values())material.dispose();
    renderer.clippingPlanes=planes;renderer.setPixelRatio(ratio);renderer.setSize(old.x,old.y,false);invalidate();
  }
}

let bookTicket=0;
async function openBook(){
 const ticket=++bookTicket,dialog=$('module-book'),style=$('book-style'),grid=$('book-grid');
 if(!dialog.open)dialog.showModal();
 if(!style.options.length){
  const data=await api('/api/modules');
  if(ticket!==bookTicket)return;
  for(const name of data.styles)style.add(new Option(name,name));
 }
 const rows=await api('/api/module-sheet',{style:style.value,page:+$('book-page').value});
 if(ticket!==bookTicket||!dialog.open)return;
 grid.replaceChildren();
 for(const {piece,canvas,count} of drawElevations(rows,+$('book-page').value>=2)){
  const b=document.createElement('button');b.type='button';b.append(canvas,piece+' · '+count);
  b.onclick=()=>{const input=$('book-plan');input.value=(input.value+' '+piece).trim();input.focus()};
  grid.append(b);
 }
}
$('book-close').onclick=()=>$('module-book').close();
$('book-style').onchange=$('book-page').onchange=()=>run(openBook);
$('book-form').onsubmit=async e=>{
 e.preventDefault();
 const button=e.target.querySelector('button');button.disabled=true;
 try{
  await command('kit '+unique('wing')+' '+$('book-style').value+' '+$('book-plan').value);
  $('module-book').close();
 }catch(error){$('book-status').textContent=error.message}
 finally{button.disabled=false}
};
