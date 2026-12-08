// JavaScript ES module: classroom.js, local lesson progression and browser simulations.
import {lessons} from './lessons.js';
const key='pulau-iot.completed.v1';
const $=id=>document.getElementById(id);
const el=(tag,text)=>Object.assign(document.createElement(tag),text===undefined?{}:{textContent:text});
const button=(label,action,className='')=>Object.assign(el('button',label),{type:'button',onclick:action,className});
const directory=$('directory'),dialog=$('lesson'),body=$('lesson-body');
let completed=new Set(), stop=()=>{}, storage_failed=false;
try{const stored=JSON.parse(localStorage.getItem(key)||'[]');if(Array.isArray(stored))completed=new Set(lessons.filter(l=>stored.includes(l.id)).map(l=>l.id));}catch{}
export const current=()=>lessons.findIndex(l=>!completed.has(l.id));
export const done=i=>completed.has(lessons[i].id);
const pad=i=>String(i+1).padStart(2,'0');

export function bind_classroom(on_change){
  function update(){
    const i=current();
    $('more').textContent=`${completed.size} / ${lessons.length} pos`;
    $('trail-pos').textContent=i<0?'Semua pos selesai':`Pos ${pad(i)} · ${lessons[i].district}`;
    $('trail-title').textContent=i<0?'Jalur IoT tuntas':lessons[i].title;
    $('resume').textContent=i<0?'Lihat semua pos':completed.size?'Lanjut belajar':'Mulai belajar';
    on_change();
  }
  function browse(){
    $('lesson-list').replaceChildren(...lessons.map((l,i)=>{
      const row=el('li'), marker=el('span',pad(i)),label=el('span');
      marker.className='number';label.append(el('strong',l.title),el('small',done(i)?'Selesai':i===current()?'Pos berikutnya':l.district));
      const choice=button('',()=>open(i),'directory-row');choice.append(marker,label);row.append(choice);return row;
    }));
    if(!directory.open)directory.showModal();
  }
  function open(i){
    stop();stop=()=>{};
    if(directory.open)directory.close();
    const l=lessons[i], heading=el('h2',l.title);heading.id='lesson-title';heading.tabIndex=-1;
    $('lesson-meta').textContent=`Pos ${pad(i)} dari ${lessons.length} · ${l.district}`;
    const steps=el('ol');steps.className='steps';
    l.steps.forEach(([title,text])=>{const item=el('li');item.append(el('h3',title),el('p',text));steps.append(item);});
    body.replaceChildren(heading,el('p',l.intro),steps);
    if(l.code)add_code(body,l.code);
    if(l.lab)stop=mount_lab(body,l.lab);
    const [question,options,correct,why]=l.quiz;
    const form=el('form'),group=el('fieldset'),message=el('p');
    form.className='quiz';group.append(el('legend','Cek pemahaman'),el('p',question));
    options.forEach((answer,j)=>{const label=el('label',answer),input=el('input');input.type='radio';input.name='answer';input.value=j;input.required=true;label.prepend(input);group.append(label);});
    message.role='status';message.className='feedback';
    const check=el('button','Periksa jawaban');check.className='primary';
    const next=button(i+1<lessons.length?'Ke pos berikutnya':'Kembali ke peta',()=>{if(i+1<lessons.length)open(i+1);else dialog.close();},'primary');
    next.hidden=!done(i);form.append(group,check,message,next);body.append(form);
    form.onsubmit=e=>{
      e.preventDefault();const right=Number(new FormData(form).get('answer'))===correct;
      if(right){
        completed.add(l.id);
        try{localStorage.setItem(key,JSON.stringify([...completed]));}catch{storage_failed=true;}
        next.hidden=false;update();
      }
      message.textContent=right?`Benar. ${why}${storage_failed?' Progres tidak bisa disimpan setelah tab ditutup.':''}`:`Belum tepat. ${why} Coba lagi.`;
    };
    if(!dialog.open)dialog.showModal();dialog.scrollTop=0;heading.focus({preventScroll:true});
  }
  $('resume').onclick=()=>current()<0?browse():open(current());
  dialog.addEventListener('close',()=>{if(!dialog.open){stop();stop=()=>{};}});
  update();return {browse,open};
}
function add_code(parent,source){
  const details=el('details'),pre=el('pre');pre.append(el('code',source));details.append(el('summary','Lihat kode Arduino untuk ESP32'),pre);parent.append(details);return pre.firstChild;
}
function mount_lab(parent,type){
  const section=el('section');section.className='lab';section.append(el('h3','Simulasi di browser'));parent.append(section);
  const output=el('output');output.className='lab-output';
  if(type==='mqtt'){
    const topic='kota/lampu-01/cahaya',label=el('label','Topik langganan'),select=el('select');
    for(const value of [topic,'kota/lampu-02/cahaya'])select.add(new Option(value));
    label.append(select);output.textContent='Belum ada pesan. Terbitkan pesan untuk menguji langganan.';
    section.append(el('p',`Topik publikasi: ${topic}`),label,button('Terbitkan pesan',()=>{
      output.textContent=select.value===topic?'Diterima: {"adc":1260,"lampu":"nyala"}':'Tidak diterima: topik langganan berbeda.';
    },'primary'),output);return ()=>{};
  }
  const light=el('span');light.className='bulb';light.setAttribute('aria-hidden','true');
  const range=el('input'),label=el('label'),value=el('span');range.type='range';
  label.append(value,range);output.setAttribute('aria-live','off');
  section.append(label,light,output);
  if(type==='blink'){
    range.min=250;range.max=2000;range.step=50;range.value=500;
    let timer=0,on=false;
    const control=button('Jalankan LED',()=>timer?pause():start(),'primary');section.append(control);
    const code=add_code(section,'');
    const show=()=>{light.classList.toggle('on',on);output.textContent=timer?(on?'LED menyala':'LED mati'):'Simulasi dijeda';};
    function pause(){clearInterval(timer);timer=0;on=false;control.textContent='Jalankan LED';show();}
    function start(){clearInterval(timer);on=true;timer=setInterval(()=>{on=!on;show();},Number(range.value));control.textContent='Jeda LED';show();}
    range.oninput=()=>{const ms=range.value;value.textContent=`Jeda per fase: ${ms} ms`;code.textContent=`const int LED = 23;\n\nvoid setup() {\n  pinMode(LED, OUTPUT);\n}\n\nvoid loop() {\n  digitalWrite(LED, HIGH);\n  delay(${ms});\n  digitalWrite(LED, LOW);\n  delay(${ms});\n}`;if(timer)start();};
    range.oninput();show();return pause;
  }
  range.min=0;range.max=100;range.value=70;
  const online=el('input');online.type='checkbox';online.checked=true;
  if(type==='project'){const network=el('label',' Jaringan tersedia');network.className='network';network.prepend(online);section.insertBefore(network,light);}
  function render(){
    const percent=Number(range.value), adc=Math.round(percent/100*4095), lamp=percent<40;
    value.textContent=`Cahaya: ${percent}%`;light.classList.toggle('on',lamp);
    output.textContent=`ADC ${adc} · Lampu ${lamp?'menyala':'mati'}${type==='project'?(online.checked?' · Dasbor menerima status':' · Dasbor tidak menerima data'):''}`;
  }
  range.oninput=online.onchange=render;render();return ()=>{};
}