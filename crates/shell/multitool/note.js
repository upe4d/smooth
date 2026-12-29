// Используем штатное шифрование PrivateBin и его выбор срока хранения.
if(window===top && location.pathname==='/n/'&&!location.search){
 const $=id=>document.getElementById(id),L=(a,b)=>useRussian?a:b;
 if(!['sendbutton','message','pasteExpiration','passwordinput'].every($)||$('relabNote'))return;
 const box=document.createElement('main');box.id='relabNote';
 for(const el of document.body.children)el.style.setProperty('display','none','important');
 document.body.style.cssText='display:block!important;background:#171612!important;padding:0!important;width:100%!important;max-width:none!important';
 document.body.append(box);
 // Стили элементов задаём через DOM для совместимости со страницей сервиса.
 function make(tag,parent,text,css){
  const el=document.createElement(tag);el.textContent=text||'';el.style.cssText=css||'';parent.append(el);return el
 }
 box.style.cssText='width:100%;box-sizing:border-box;padding:clamp(14px,3vw,30px);color:#fafafa;font:14px/1.45 Segoe UI,sans-serif;color-scheme:dark';
 const line='display:flex;align-items:center;gap:10px;flex-wrap:wrap;margin-top:12px';
 const field='box-sizing:border-box;min-width:0;background:#292823;color:#fafafa;border:1px solid #494741;border-radius:12px;padding:10px 13px;font:inherit;';
 function button(parent,text,primary=false){
  const b=make('button',parent,text,field+'cursor:pointer;white-space:nowrap;'+(primary?'background:#ffcf16;color:#181610;font-weight:600;border-color:#ffcf16;':''));
  b.onmouseenter=()=>b.style.borderColor='#ffcf16';b.onmouseleave=()=>b.style.borderColor=primary?'#ffcf16':'#494741';return b
 }
 make('h2',box,L('Заметка по ссылке','Share a note'),'font:600 22px Segoe UI;margin:0 0 6px');
 const hint=make('div',box,'','color:#c6c4be;margin-bottom:14px');
 const draft=make('textarea',box,'',field+'display:block;resize:vertical;width:100%;height:clamp(145px,calc(100vh - 245px),65vh);font-size:15px;line-height:1.55');
 draft.placeholder=L('Введите текст заметки','Type your note');draft.setAttribute('aria-label',draft.placeholder);
 const controls=make('div',box,'',line);
 const expLabel=make('label',controls,L('Удалить через','Expires in'),'display:flex;align-items:center;gap:8px');
 const expiry=make('select',expLabel,'',field);
 const times=['5 minutes','10 minutes','1 hour','1 day','1 week','1 month','1 year','Never'];
 Array.from($('pasteExpiration').options).forEach((o,i)=>expiry.add(new Option(L(o.text,times[i]),o.value)));
 expiry.value='1day';
 const group=make('div',controls,'','display:flex;flex:1 1 245px;min-width:0;gap:6px');
 const pass=make('input',group,'',field+'flex:1;width:100%');pass.type='password';pass.autocomplete='new-password';
 pass.placeholder=L('Пароль (необязательно)','Password (optional)');pass.setAttribute('aria-label',pass.placeholder);
 const reveal=button(group,L('Показать','Show'));
 reveal.onclick=()=>{pass.type=pass.type==='password'?'text':'password';reveal.textContent=pass.type==='password'?L('Показать','Show'):L('Скрыть','Hide')};
 const send=button(controls,L('Создать ссылку','Create link'),true);
 const answer=make('div',box);answer.setAttribute('role','status');
 const explain=()=>hint.textContent=pass.value?L('Для обеих ссылок нужен пароль. Передайте его отдельно.','Both links require the password. Send it separately.'):L('Без пароля заметку откроет любой, у кого есть ссылка.','Without a password, anyone with the link can read the note.');
 pass.oninput=explain;explain();
 function link(title,url){
  const row=make('div',answer,'',line);
  make('span',row,title,'width:78px;color:#cfcdc6');
  const input=make('input',row,'',field+'flex:1 1 140px');input.readOnly=true;input.value=url;input.setAttribute('aria-label',title);input.onclick=()=>input.select();
  const copy=button(row,L('Копировать','Copy'));
  copy.onclick=async()=>{try{await navigator.clipboard.writeText(url)}catch{input.select();if(!document.execCommand('copy')){copy.textContent='Ctrl+C';return}}
   copy.textContent=L('Скопировано','Copied');setTimeout(()=>copy.textContent=L('Копировать','Copy'),1800)}
 }
 async function shorten(url){
  const state=make('div',answer,L('Сокращаем ссылку…','Shortening link…'),line);
  try{
   // Ключ после # добавляем только локально. Сервис получает только адрес с идентификатором.
   const base=new URL(url),key=base.hash;
   if(base.origin!==location.origin||base.pathname!=='/n/'||!/^\?[a-f0-9]+$/i.test(base.search)||!key)throw Error();
   base.hash='';
   const res=await fetch('/shortener/api.php',{method:'POST',credentials:'omit',referrerPolicy:'no-referrer',redirect:'error',headers:{'Content-Type':'application/json'},body:JSON.stringify({url:base.href}),signal:AbortSignal.timeout(12000)});
   const data=await res.json();if(!res.ok||!data.url)throw Error();
   const short=new URL(data.url);if(short.protocol!=='https:'||short.username||short.password||short.hash||short.href.length>=base.href.length)throw Error();
   short.hash=key;state.remove();link(L('Короткая','Short'),short.href)
  }catch{state.textContent=L('Сократить не удалось. Полная ссылка готова.','Could not shorten. The full link is ready.');button(state,L('Повторить','Retry')).onclick=()=>{state.remove();shorten(url)}}
 }
 send.onclick=()=>{
  if(!draft.value.trim())return draft.focus();
  $('message').value=draft.value;$('message').dispatchEvent(new Event('input',{bubbles:true}));
  $('passwordinput').value=pass.value;$('passwordinput').dispatchEvent(new Event('input',{bubbles:true}));
  $('pasteExpiration').value=expiry.value;$('pasteExpiration').dispatchEvent(new Event('change',{bubbles:true}));
  const locked=!!pass.value;
  draft.readOnly=pass.disabled=expiry.disabled=reveal.disabled=send.disabled=true;
  answer.textContent=L('Создаём ссылку…','Creating link…');$('sendbutton').click();
  let n=0;const timer=setInterval(()=>{
   const a=$('pasteurl');
   if(a&&a.href.startsWith('https://tools.crrl.ru/n/')&&a.hash){
    clearInterval(timer);answer.replaceChildren();pass.value=$('passwordinput').value='';
    draft.style.height='clamp(110px,36vh,340px)';group.remove();expLabel.remove();
    hint.textContent=locked?L('Заметка защищена паролем. Передайте пароль отдельно.','Password protected. Send the password separately.'):L('Любой, у кого есть ссылка, может прочитать заметку.','Anyone with the link can read this note.');
    make('span',controls,expiry.selectedOptions[0].textContent,'color:#cbc9c2;order:-1;margin-right:auto');
    send.disabled=false;send.textContent=L('Новая заметка','New note');send.onclick=()=>location.replace('/n/');
    link(L('Полная','Full'),a.href);shorten(a.href);
   }else if(++n>100){
    clearInterval(timer);draft.readOnly=pass.disabled=expiry.disabled=reveal.disabled=send.disabled=false;
    answer.textContent=L('Ссылка не получена. Проверьте соединение.','No link received. Check your connection.')
   }
  },300);
 };
}
