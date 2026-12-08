// JavaScript ES module: main.js, browser controls for the island preview.
import {lessons} from './lessons.js';
import {bind_classroom,current,done} from './classroom.js';
import {pins,view,paint} from './city.js';

const $ = id => document.getElementById(id);
const canvas=document.querySelector('canvas'),ctx=canvas.getContext('2d',{alpha:false});
const play=$('play'), theme=$('theme');
const motion=matchMedia('(prefers-reduced-motion: reduce)');
const initial_angle=Math.PI/4;
let angle=initial_angle,target=angle, zoom=1, x=0,y=0,width=0,height=0, light=false, playing=false;
let hover=null, frame=0,last=0,time=0;
const touches=new Map();
const clamp=(v,min,max)=>Math.max(min,Math.min(max,v));
const buttons=lessons.map((p,i)=>{
  const pin=document.createElement('button');pin.className='pin';pin.title=p.title;pin.setAttribute('aria-haspopup','dialog');$('pins').append(pin);
  pin.addEventListener('pointerenter',e=>{if(e.pointerType==='mouse'&&!playing){hover=i;draw_soon();}});
  pin.addEventListener('pointerleave',()=>{hover=null;draw_soon();});
  pin.addEventListener('click',()=>{set_play(false);hover=null;classroom.open(i);});
  return pin;
});
const classroom=bind_classroom(()=>{
  buttons.forEach((pin,i)=>{
    pin.textContent=done(i)?'✓':String(i+1).padStart(2,'0');
    pin.setAttribute('aria-label',`Pos ${i+1}: ${lessons[i].title}${done(i)?', selesai':''}`);
    pin.toggleAttribute('data-current',i===current());pin.toggleAttribute('data-done',done(i));
  });
});
function draw_soon(){if(ctx&&!frame)frame=requestAnimationFrame(draw);}
function draw(now){
  frame=0;const delta=last?Math.min(now-last,40):16;last=now;
  if(playing){time+=delta;angle+=delta*.00019;target=angle;}
  else if(Math.abs(angle-target)>.001){angle=motion.matches?target:angle+(target-angle)*(1-Math.exp(-delta/92));}
  else angle=target;
  const camera=view(width,height,angle,zoom,x,y), id=lessons[hover??current()]?.pin;
  paint(ctx,width,height,camera,light,id,time);
  buttons.forEach((pin,i)=>{
    const [px,py]=camera.project(...pins.get(lessons[i].pin)), visible=px>=22&&px<=width-22&&py>=22&&py<=height-22;
    pin.hidden=!visible;pin.style.left=`${px}px`;pin.style.top=`${py}px`;
  });
  if(playing||angle!==target)draw_soon();else last=0;
}
function resize(){
  width=canvas.clientWidth;height=canvas.clientHeight;
  if(!ctx)return;
  const ratio=Math.min(devicePixelRatio,2);canvas.width=Math.round(width*ratio);canvas.height=Math.round(height*ratio);ctx.setTransform(ratio,0,0,ratio,0,0);draw_soon();
}
function set_play(value){
  playing=value;play.setAttribute('aria-pressed',String(value));play.title=value?'Jeda tur pulau':'Mulai tur pulau';play.setAttribute('aria-label',play.title);
  play.querySelector('path').setAttribute('d',value?'M7 5h4v14H7zM14 5h4v14h-4z':'M9 5.5v13l10-6.5z');
  if(value)hover=null;
  draw_soon();
}
function reset(){set_play(false);angle=target=initial_angle;zoom=1;x=y=time=0;hover=null;draw_soon();}
function zoom_at(f,px,py){
  const next=clamp(zoom*f,.5,3.5), q=next/zoom;zoom=next;
  x=px-width/2-(px-width/2-x)*q;y=py-height*.405-(py-height*.405-y)*q;
}
function open_directory(){set_play(false);classroom.browse();}
play.onclick=()=>set_play(!playing);
$('turn').onclick=()=>{set_play(false);target-=Math.PI/2;};
$('home').onclick=reset;
$('layers').onclick=$('browse').onclick=open_directory;
theme.onclick=()=>{
  light=!light;document.documentElement.toggleAttribute('data-light',light);
  theme.title=light?'Pakai tema gelap':'Pakai tema terang';theme.setAttribute('aria-label',theme.title);theme.setAttribute('aria-pressed',String(light));
  theme.querySelector('svg').innerHTML=light?'<circle cx="12" cy="12" r="4"/><path d="M12 1v2m0 18v2M1 12h2m18 0h2M4 4l2 2m12 12 2 2m0-16-2 2M6 18l-2 2"/>':'<path d="M21.7 15.5A10 10 0 0 1 8.5 2.3a10.1 10.1 0 1 0 13.2 13.2Z" fill="currentColor" stroke="none"/>';
  draw_soon();
};
document.querySelectorAll('dialog').forEach(dialog=>{dialog.onclick=e=>{if(e.target===dialog)dialog.close();};dialog.addEventListener('close',draw_soon);});
$('resume').addEventListener('click',()=>set_play(false));
motion.addEventListener('change',e=>{if(e.matches)set_play(false);});
canvas.addEventListener('pointerdown',e=>{
  if(e.button!==0||touches.size>=2)return;
  set_play(false);hover=null;touches.set(e.pointerId,[e.clientX,e.clientY]);canvas.setPointerCapture(e.pointerId);canvas.classList.add('drag');
});
canvas.addEventListener('pointermove',e=>{
  const previous=touches.get(e.pointerId);if(!previous)return;
  const px=e.clientX,py=e.clientY,dx=px-previous[0],dy=py-previous[1];
  const other=[...touches].find(([id])=>id!==e.pointerId)?.[1];
  if(other){const [ox,oy]=other;zoom_at(Math.hypot(px-ox,py-oy)/Math.max(1,Math.hypot(previous[0]-ox,previous[1]-oy)),(px+ox)/2,(py+oy)/2);}
  x+=dx/(other?2:1);y+=dy/(other?2:1);touches.set(e.pointerId,[px,py]);draw_soon();
});
canvas.addEventListener('lostpointercapture',e=>{touches.delete(e.pointerId);if(!touches.size)canvas.classList.remove('drag');});
$('map').addEventListener('wheel',e=>{
  e.preventDefault();set_play(false);
  if(e.ctrlKey||e.deltaMode||(!e.deltaX&&Math.abs(e.deltaY)>=40))zoom_at(Math.exp(-clamp(e.deltaY*(e.deltaMode===1?24:1),-180,180)*.002),e.clientX,e.clientY);
  else {x-=e.deltaX;y-=e.deltaY;}
  draw_soon();
},{passive:false});
window.addEventListener('resize',resize);
if(ctx){resize();$('status').hidden=true;}else {$('status').textContent='Peta tidak bisa dimuat. Pilih Mulai belajar atau buka daftar pos.';play.disabled=$('turn').disabled=$('home').disabled=true;}
