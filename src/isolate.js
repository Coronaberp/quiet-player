(() => {
  document.getElementById('__quiet_style')?.remove();
  document.querySelectorAll('[data-quiet-player]').forEach(e=>e.removeAttribute('data-quiet-player'));
  const choices=[...document.querySelectorAll('iframe,video')].map(el=>({el,r:el.getBoundingClientRect()})).filter(x=>x.r.width>=300&&x.r.height>=150).sort((a,b)=>b.r.width*b.r.height-a.r.width*a.r.height);
  if(!choices.length) return;
  const media=choices[0].el; let el=media;
  for(let p=media.parentElement;p&&p!==document.body;p=p.parentElement){
    const r=p.getBoundingClientRect(),name=((p.id||'')+' '+(typeof p.className==='string'?p.className:'')).toLowerCase();
    if(/player|video|plyr|jwplayer|vjs|media|embed/.test(name)&&r.width>=choices[0].r.width*.9&&r.height>=choices[0].r.height*.9&&r.width<=choices[0].r.width*1.8&&r.height<=choices[0].r.height*1.8){el=p;break}
  }
  if(media.tagName==='VIDEO'&&el===media){media.setAttribute('data-quiet-had-controls',media.controls?'yes':'no');media.controls=true}
  el.setAttribute('data-quiet-player','');
  const s=document.createElement('style');s.id='__quiet_style';s.textContent=`html,body{background:#000!important;overflow:hidden!important}body *{visibility:hidden!important}[data-quiet-player],[data-quiet-player] *{visibility:visible!important}[data-quiet-player]{position:fixed!important;inset:0!important;width:100vw!important;height:100vh!important;max-width:none!important;max-height:none!important;margin:0!important;border:0!important;z-index:2147483647!important}[data-quiet-player] iframe:only-child{width:100%!important;height:100%!important}`;document.head.appendChild(s);
})()
