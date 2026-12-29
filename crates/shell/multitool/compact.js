// Подстраиваем серверную форму под окно, сохраняя исходный обработчик API.
(()=>{
 const get=s=>document.querySelector(s),field=get('input'),send=get('main button:not(#copy)'),article=get('article'),out=get('output');
 if(!field||!send||!article||!out)return;
 const css=(el,rules)=>{if(el)Object.assign(el.style,rules)};
 css(document.body,{background:'#171612',fontSize:'14px'});
 css(get('main'),{maxWidth:'none',padding:'clamp(16px,3vw,30px)'});
 css(get('#badge'),{display:'none'});
 css(get('h1'),{fontSize:'22px',margin:'0 0 4px'});
 css(get('p'),{marginBottom:'18px'});
 css(get('section'),{display:'flex',flexWrap:'wrap',alignItems:'end',gap:'10px'});
 css(field.parentElement,{flex:'1 1 235px',minWidth:'0'});
 css(field,{background:'#302f2a',borderColor:'#44433d',height:'40px',padding:'8px 11px'});
 get('section').append(send);
 css(send,{margin:'0',height:'40px',padding:'8px 16px',background:'#ffcf16',color:'#171612',border:'none',fontWeight:'600'});
 css(article,{background:'#262520',border:'none',marginTop:'16px',padding:'14px 16px',alignItems:'center',flexWrap:'wrap',gap:'12px'});
 css(out,{flex:'1 1 180px',minWidth:'0',margin:'0',fontSize:'16px',overflowWrap:'anywhere'});
 const empty=out.textContent;
 function sync(){article.style.display=out.textContent===empty?'none':'flex'}
 new MutationObserver(sync).observe(out,{childList:true,subtree:true,characterData:true});sync();
 field.onkeydown=e=>{if(e.key==='Enter'){e.preventDefault();send.click()}};
})();
