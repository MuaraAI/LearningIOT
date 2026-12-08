// JavaScript ES module: city.js, Canvas 2D procedural isometric showcase.
const TAU = Math.PI * 2;
const random = seed => () => ((seed = Math.imul(1664525, seed) + 1013904223 | 0) >>> 0) / 4294967296;
const rand = random(42);
const items = [], roads = [], pins = new Map();
const step = 100;
const blocks = [
  '  hhhw  ',
  ' hhhhbww',
  'hhbhbbbh',
  'hbpbttbh',
  'hhbctcbh',
  'hbbttbbs',
  'hbppbbhh',
  'hphbbhhh',
  ' hhhbhh ',
  '  hh    ',
];
const pinGroups = {
  '1,3':[0], '1,5':[4], '2,2':[1], '2,3':[10], '2,5':[6], '2,6':[3], '3,2':[5], '3,4':[11], '3,6':[12], '4,5':[13], '4,6':[2], '5,1':[17], '5,2':[8], '5,4':[15], '5,5':[14], '5,6':[9], '6,1':[18,19,20,21,22], '6,2':[7], '6,4':[16]
};
const roofs = [];
function put(type,x,z,w,d,h,extra={}) {const o={type,x,z,w,d,h,...extra};items.push(o);return o;}
for (const [row,line] of blocks.entries()) for (const [col,type] of [...line].entries()) {
  if (type===' ') continue;
  const x=(col-4)*step,z=(row-5)*step;
  roads.push([x,z]);
  const lot=[];
  if(type==='h') {
    for(let i=0;i<3;i++) for(let j=0;j<3;j++) if(rand()>.09) lot.push(put('house',x+15+i*24,z+14+j*24,13+rand()*7,14+rand()*6,6+rand()*6));
    for(let i=0;i<5;i++) put('tree',x+12+rand()*75,z+12+rand()*74,3+rand()*4,0,4+rand()*6);
  } else if(type==='b'||type==='t') {
    const tall=type==='t';
    lot.push(put('tower',x+13,z+12,46+rand()*23,32+rand()*14,tall?52+rand()*100:18+rand()*42,{tier:tall&&rand()>.45}));
    lot.push(put('tower',x+20,z+61,39+rand()*32,23,12+rand()*32));
  } else if(type==='c') {
    lot.push(put('round',x+49,z+45,25,0,50+rand()*41));
    lot.push(put('tower',x+14,z+70,50,15,14));
  } else if(type==='p') {
    lot.push(put('park',x+50,z+50,34,30,3));
    for(let i=0;i<13;i++) put('tree',x+10+rand()*80,z+8+rand()*83,3+rand()*3,0,4+rand()*6);
  } else if(type==='s') lot.push(put('track',x+50,z+50,39,24,2));
  else if(type==='w') lot.push(put('farm',x+11,z+14,73,65,0));
  const markers=pinGroups[row+','+col] || [];
  markers.forEach((id,i)=>{
    const b=lot[Math.min(i,lot.length-1)];
    const centered=['round','park','track'].includes(b.type);
    const cluster=markers.length>2;
    const pin_x=cluster?x+13+i%3*33:b.x+(centered?0:b.w/2);
    const pin_z=cluster?z+12+Math.floor(i/3)*44:b.z+(centered?0:b.d/2);
    pins.set(id,[pin_x,pin_z,b.h+9+(id===5?9:0)+(b.tier?15:0)]);
    if(id===5) roofs.push([x+6,z+6,88,88]);
  });
}
const coast = Array.from({length:72},(_,i)=>{
  const t=i*TAU/72, pulse=1+.073*Math.sin(t*3+1)+.043*Math.cos(t*7)+.035*Math.sin(t*11+.9);
  return [Math.cos(t)*658*pulse-4,Math.sin(t)*560*pulse-11,0];
});
const inside = (x,z) => {
  let hit=false;
  for(let i=0,j=coast.length-1;i<coast.length;j=i++){
    const [a,b]=coast[i],[c,d]=coast[j];
    if((b>z)!==(d>z)&&x<(c-a)*(z-b)/(d-b)+a) hit=!hit;
  }
  return hit;
};
for(let i=0;i<1450;i++){
  const x=rand()*1280-640,z=rand()*1100-550;
  if(!inside(x,z)||![[-10,0],[10,0],[0,-10],[0,10]].every(([a,b])=>inside(x+a,z+b))||roads.some(([a,b])=>x>a-10&&x<a+110&&z>b-10&&z<b+110))continue;
  if(rand()>.28) put('tree',x,z,2+rand()*5,0,5+rand()*9,{pine:rand()>.35});
}
for(const [x,z] of [[-140,-515],[90,-492],[303,-403],[524,-220],[-479,-180]])put('wind',x,z,0,0,51);
put('beacon',568,25,9,0,43);
put('dock',130,490,31,86,1);
put('boat',164,637,20,11,4);
put('boat',433,-491,16,8,4);
const rippleRand=random(117);
const ripples=Array.from({length:165},()=>[rippleRand()*2250-1125,rippleRand()*1800-900,7+rippleRand()*53]);
const palette = {
 dark:{sea:'#0b1927',wave:'#142737',edge:'#758ca1',halo:'#101f2f',land:'#132432',lot:'#172838',road:'#101f2e',roof:'#273a4d',left:'#1c2e40',right:'#203448',line:'#869db1',detail:'#566e84',window:'#b8ccdb',green:'#69b5a3',white:'#c3d4e2'},
 light:{sea:'#c8e1ec',wave:'#b0cbd9',edge:'#577887',halo:'#b8d5de',land:'#e1ebdf',lot:'#d2e0d6',road:'#bacdd1',roof:'#eef3ec',left:'#b2c9cf',right:'#cadcdd',line:'#526e80',detail:'#7a949d',window:'#617e90',green:'#235d52',white:'#597586'}
};
export {pins};
export function view(width,height,angle,zoom,panX,panY) {
  const scale=Math.max(width<620?.4:0,Math.min(width/1630,height/820))*zoom;
  const c=Math.cos(angle),s=Math.sin(angle), cx=width/2+panX,cy=height*.405+panY;
  return {scale, depth:(x,z)=>s*x+c*z, project:(x,z,y=0)=>[cx+(c*x-s*z)*scale,cy+((s*x+c*z)*.49-y)*scale]};
}
export function paint(ctx, width, height, camera, light, selected, time) {
  const {project:P,scale,depth}=camera, p=palette[light?'light':'dark'];
  ctx.fillStyle=p.sea;ctx.fillRect(0,0,width,height);
  ctx.lineJoin='round';ctx.lineCap='round';
  const poly=(pts,fill,stroke=p.line,w=.72)=>{
    ctx.beginPath();pts.forEach(([x,z,y],i)=>{const [a,b]=P(x,z,y);i?ctx.lineTo(a,b):ctx.moveTo(a,b);});
    if(fill){ctx.closePath();ctx.fillStyle=fill;ctx.fill();}if(stroke){ctx.lineWidth=w*Math.max(.75,scale);ctx.strokeStyle=stroke;ctx.stroke();}
  };
  const line=(a,b,stroke=p.detail,w=.7)=>poly([a,b],null,stroke,w);
  const quad=(x,z,w,d,y=0)=>[[x,z,y],[x+w,z,y],[x+w,z+d,y],[x,z+d,y]];
  const ellipse=(x,z,r,d,y,fill,stroke=p.line)=>poly(Array.from({length:32},(_,i)=>[x+Math.cos(i*TAU/32)*r,z+Math.sin(i*TAU/32)*d,y]),fill,stroke);
  for(const [x,z,w] of ripples){const [a,b]=P(x,z,-17); if(a< -w||a>width+w||b<0||b>height)continue; ctx.strokeStyle=p.wave;ctx.lineWidth=.65;ctx.beginPath();ctx.moveTo(a,b);ctx.bezierCurveTo(a+w*.3,b-3,a+w*.56,b+2,a+w,b-1);ctx.stroke();}
  poly(coast.map(([x,z])=>[x*1.052,z*1.07,-8]),p.halo,null);poly(coast,p.land,p.edge,1.05);
  for(const [x,z] of roads){
    poly(quad(x,z,100,100),p.road,p.detail,.4);
    poly(quad(x+6,z+6,88,88),p.lot,p.detail,.75);
    for(let j=15;j<90;j+=9){line([x+j,z+2],[x+j+4,z+2]);line([x+2,z+j],[x+2,z+j+4]);}
    for(let j=1;j<6;j++){line([x+j,z-5],[x+j,z+6],p.line,.64);line([x-5,z+j],[x+6,z+j],p.line,.64);}
  }
  if(selected===5)for(const [x,z,w,d] of roofs){const q=quad(x,z,w,d);poly([...q,q[0]],null,p.green,1.55);}
  const box=(x,z,w,d,h,y=0,kind='')=>{
    const low=quad(x,z,w,d,y),high=quad(x,z,w,d,y+h);
    for(let i=0;i<4;i++){
      const j=(i+1)%4, k=(i+2)%4;
      if(depth(low[i][0]+low[j][0],low[i][1]+low[j][1]) < depth(low[k][0]+low[(i+3)%4][0],low[k][1]+low[(i+3)%4][1]))continue;
      poly([low[i],low[j],high[j],high[i]],i%2?p.left:p.right);
      if(!kind)continue;
      const columns=Math.max(2,Math.floor((i%2?d:w)/5.4)), floors=Math.max(1,Math.floor(h/5.6));
      for(let f=1;f<=floors;f++){
        const H=y+(f-.45)*h/floors, px=low[i][0],pz=low[i][1],dx=low[j][0]-px,dz=low[j][1]-pz;
        if(kind==='glass')line([px+dx*.045,pz+dz*.045,H],[px+dx*.955,pz+dz*.955,H],p.line,1);
        for(let col=1;col<=columns;col++){
          const r=(col-.5)/columns;
          line([px+dx*r,pz+dz*r,H-1.1],[px+dx*r,pz+dz*r,H+1.1],(col+f+i)%4===1?p.window:p.detail,kind==='glass'?.72:1.13);
        }
      }
    }
    poly(high,p.roof);
  };
  const order=items.map(o=>[depth(o.x+(o.type==='tower'||o.type==='house'?o.w/2:0),o.z+(o.type==='tower'||o.type==='house'?o.d/2:0)),o]).sort((a,b)=>a[0]-b[0]);
  for(const [,o] of order){
    const {type,x,z,w,d,h}=o;
    if(type==='tower'){
      box(x,z,w,d,h,0,h>39?'glass':'windows');
      if(o.tier){box(x+5,z+4,w-10,d-8,10,h,'glass');box(x+11,z+8,w-22,d-16,7,h+10,'windows');}
      else {box(x+5,z+5,7,5,2.2,h);if(h>85){line([x+w*.5,z+d*.5,h],[x+w*.5,z+d*.5,h+17],p.white,1.2);}}
    }else if(type==='house'){
      box(x,z,w,d,h,0,'windows');
      const top=quad(x,z,w,d,h),a=[x,z+d*.5,h+6],b=[x+w,z+d*.5,h+6];
      poly([top[0],top[1],b,a],p.roof);poly([a,b,top[2],top[3]],p.right);
      poly([top[0],top[3],a],p.left);poly([top[1],top[2],b],p.left);
    }else if(type==='tree'){
      line([x,z,0],[x,z,h*.42],p.line,.58);
      if(o.pine){for(let j=0;j<3;j++)poly([[x-w*(1-j*.2),z,h*.26+j*h*.18],[x,z,h*.74+j*h*.19],[x+w*(1-j*.2),z,h*.26+j*h*.18]],p.land,p.line,.59);}
      else ellipse(x,z,w*.56,w*.76,h*.65,p.land);
    }else if(type==='round'||type==='beacon'){
      const levels=Math.max(5,Math.floor(h/5));
      for(let j=0;j<=levels;j++)ellipse(x,z,w*(type==='beacon'?1-j*.047:1),w*(type==='beacon'?1-j*.047:1),j*h/levels,j%2?p.left:p.roof,j%3?p.line:p.white);
    }else if(type==='farm'){
      poly(quad(x,z,w,d),p.land,p.detail);for(let j=5;j<d;j+=5)line([x+2,z+j],[x+w-2,z+j],p.detail,.85);
    }else if(type==='wind'){
      line([x,z,0],[x,z,h],p.line,2.2);
      const phase=time*.001+(x+z)*.02;
      for(let i=0;i<3;i++){
        const t=phase+i*TAU/3;
        line([x,z,h],[x+Math.cos(t)*16,z, h+Math.sin(t)*16],p.white,1.25);
      }
    }else if(type==='track'||type==='park'){
      const ring=(r,q)=>ellipse(x,z,r,q,h,p.road,p.line);
      ring(w,d);ring(w-4,d-3);ring(w-8,d-6);
      if(type==='park')ellipse(x,z,7,7,h+1,p.left,p.white);
    }else if(type==='dock'||type==='boat'){
      box(x,z,w,d,h);if(type==='boat')box(x+5,z+2,w*.45,d*.6,3,h);
    }
  }
}
