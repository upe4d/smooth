// Встроенная форма использует тот же адрес загрузки, что и сервис обмена.
const L=(a,b)=>useRussian?a:b;
document.body.replaceChildren();
document.body.style.cssText='display:block;margin:0;padding:0;background:#171612;color:#fafafa;font:14px/1.5 Segoe UI,sans-serif';
function el(tag,text,css,parent=document.body){
 const item=document.createElement(tag);item.textContent=text;item.style.cssText=css;parent.append(item);return item
}
const box=el('div','','padding:clamp(16px,3vw,30px)');
el('div',L('Передать картинку','Share an image'),'font-size:22px;font-weight:600',box);
el('div',L('Ссылка действует 5 минут. С одного IP доступна одна активная ссылка.','Links last 5 minutes. Only one link can be active per IP address.'),'color:#c6c4be;margin:4px 0 18px',box);
const choose=el('button','','width:100%;display:flex;align-items:center;justify-content:center;flex-direction:column;gap:8px;cursor:pointer;background:#262520;border:1px dashed #716d59;color:#fafafa;border-radius:16px;min-height:clamp(150px,35vh,360px);padding:16px;font:inherit',box);
const input=el('input','','display:none',box);input.type='file';input.accept='image/png,image/jpeg,image/gif,image/webp';
const img=el('img','','display:none;max-width:100%;max-height:34vh;border-radius:10px',choose);
const title=el('span',L('Выберите файл или вставьте картинку (Ctrl+V)','Choose a file or paste an image (Ctrl+V)'),'font-weight:600;color:#ffcf16;overflow-wrap:anywhere;max-width:100%',choose);
el('span',L('JPG, PNG, GIF или WebP до 50 МиБ','JPG, PNG, GIF or WebP up to 50 MiB'),'color:#bbb9b3',choose);
const row=el('div','','display:flex;flex-wrap:wrap;gap:12px;align-items:center;margin-top:16px',box);
const button='background:#ffcf16;color:#171612;padding:10px 16px;border:0;border-radius:12px;font:600 14px Segoe UI;cursor:pointer';
const send=el('button',L('Создать ссылку','Create link'),button,row);
const status=el('span','','color:#cfcdc6',row);status.setAttribute('role','status');
let file,busy=false;
choose.onclick=()=>input.click();
choose.onmouseenter=()=>choose.style.borderColor='#ffcf16';choose.onmouseleave=()=>choose.style.borderColor='#716d59';
function select(f){
 if(!f||busy)return;
 if(!input.accept.split(',').includes(f.type)||!f.size||f.size>52428800){file=null;img.style.display='none';title.textContent=L('Выберите другой файл','Choose a different file');return}
 file=f;status.textContent='';title.textContent=f.name;img.style.display='block';
 if(img.src)URL.revokeObjectURL(img.src);img.src=URL.createObjectURL(f);
}
input.onchange=()=>select(input.files[0]);
document.addEventListener('paste',e=>select(e.clipboardData.files[0]));
document.ondragover=e=>e.preventDefault();document.ondrop=e=>{e.preventDefault();select(e.dataTransfer.files[0])};
send.onclick=async()=>{
 if(!file){input.click();return}
 busy=choose.disabled=send.disabled=true;status.textContent=L('Загрузка…','Uploading…');
 try{
  const data=new FormData();data.append('image',file);
  const response=await fetch('/i/',{method:'POST',body:data,signal:AbortSignal.timeout(120000)});
  const result=await response.json();
  if(response.status!==201||!result.id||!Number.isFinite(+result.expires))throw Error();
  const url=new URL('/i/',location.origin);url.searchParams.set('id',result.id);
  const link=el('input','','flex:1 1 210px;min-width:0;background:#302f2a;color:white;border:1px solid #494741;padding:10px;border-radius:10px;order:-1',row);
  link.value=url.href;link.readOnly=true;link.onclick=()=>link.select();
  send.disabled=false;send.textContent=L('Копировать','Copy');
  send.onclick=async()=>{try{await navigator.clipboard.writeText(url.href);send.textContent=L('Скопировано','Copied')}catch{link.select()}};
  const timer=setInterval(()=>{let n=Math.ceil(result.expires-Date.now()/1000);
   if(n<=0){clearInterval(timer);link.remove();status.textContent=L('Срок ссылки истёк','Link expired');send.textContent=L('Новая картинка','New image');send.onclick=()=>location.reload();return}
   status.textContent=L('Осталось ','Expires in ')+Math.floor(n/60)+':'+String(n%60).padStart(2,'0')
  },1000);
  status.textContent=L('Ссылка готова','Link ready');
 }catch{busy=choose.disabled=send.disabled=false;status.textContent=L('Не удалось загрузить. Проверьте файл и наличие активной ссылки.','Upload failed. Check the file and any active link.')}
};
