// Сохраняем исходную форму и механизм шифрования PrivateBin.
if(window===top && location.pathname==='/n/'&&!location.search){
 const $=id=>document.getElementById(id),L=(a,b)=>useRussian?a:b;
 if(!$('sendbutton')||!$('message')||!$('pasteExpiration'))return;
 const box=document.createElement('main');
 box.style.cssText='max-width:820px;margin:auto;padding:24px;color:#fafafa;font:14px Segoe UI,sans-serif';
 box.innerHTML='<h2 style="font-size:22px"></h2><p></p><textarea id="draft" style="resize:vertical;width:100%;height:30vh;border:1px solid #494741;background:#282722;color:white;padding:14px;border-radius:14px"></textarea><div style="display:flex;gap:12px;flex-wrap:wrap;margin:14px 0;align-items:center"><label for="expiry"></label><select id="expiry" style="padding:8px;border-radius:10px;background:#302f2a;color:white"></select><button id="submitNote" style="border:0;background:#ffcf16;color:black;padding:9px 14px;border-radius:11px"></button></div><div id="answer" style="overflow-wrap:anywhere" role="status"></div>';
 document.body.append(box);
 document.body.style.setProperty('background','#171612','important');
 document.body.style.setProperty('padding','0','important');
 for(const el of document.body.children)if(el!==box)el.style.setProperty('display','none','important');
 for(const el of box.querySelectorAll('[style]')){const rules=el.getAttribute('style');el.removeAttribute('style');el.style.cssText=rules}
 box.querySelector('h2').textContent=L('Заметка по ссылке','Share a note');
 box.querySelector('p').textContent=L('Заметку сможет открыть каждый, у кого есть ссылка.','Anyone with the link can read your note.');
 box.querySelector('label').textContent=L('Удалить через','Expires in');
 $('draft').placeholder=L('Введите текст заметки','Type your note');
 const times=['5 minutes','10 minutes','1 hour','1 day','1 week','1 month','1 year','Never'];
 Array.from($('pasteExpiration').options).forEach((o,i)=>$('expiry').add(new Option(L(o.text,times[i]),o.value)));
 $('expiry').value='1day';
 const send=$('submitNote');send.textContent=L('Создать ссылку','Create link');
 send.onclick=()=>{
 if(!$('draft').value.trim())return $('draft').focus();
 $('message').value=$('draft').value;$('message').dispatchEvent(new Event('input',{bubbles:true}));
 $('pasteExpiration').value=$('expiry').value;$('pasteExpiration').dispatchEvent(new Event('change',{bubbles:true}));
 send.disabled=true;$('answer').textContent=L('Создаём ссылку…','Creating link…');$('sendbutton').click();
 let n=0;const timer=setInterval(()=>{
 const a=$('pastelink').querySelector('a');
 if(a&&a.href.startsWith('https://tools.crrl.ru/n/')){
 clearInterval(timer);$('answer').textContent=a.href;const b=document.createElement('button');b.textContent=L('Копировать','Copy');b.onclick=async()=>{await navigator.clipboard.writeText(a.href);b.textContent=L('Скопировано','Copied')};$('answer').append(' ',b);
 send.disabled=false;send.textContent=L('Новая заметка','New note');send.onclick=()=>location.replace('/n/');
 }else if(++n>100){clearInterval(timer);send.disabled=false;$('answer').textContent=L('Ссылка не получена. Проверьте соединение.','No link received. Check your connection.')}
 },300);
 };
}
