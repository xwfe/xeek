'use strict';
// 合成数据仅在内存中变化，不连接渠道，不访问密码库。
const paths={password:'<rect x="5" y="10" width="14" height="11" rx="3"/><path d="M8 10V7a4 4 0 0 1 8 0v3"/>',verify:'<path d="m12 3 8 3v6c0 5-8 9-8 9s-8-4-8-9V6Z"/><path d="m8 12 3 3 5-6"/>',identity:'<rect x="3" y="5" width="18" height="14" rx="3"/><circle cx="8" cy="10" r="2"/><path d="M5 16c0-3 6-3 6 0M15 10h3M15 14h3"/>',bank:'<rect x="3" y="5" width="18" height="14" rx="3"/><path d="M3 10h18M7 15h4"/>',settings:'<path d="M4 7h16M4 17h16"/><circle cx="9" cy="7" r="3"/><circle cx="15" cy="17" r="3"/>',bell:'<path d="M6 10a6 6 0 0 1 12 0v5l2 2H4l2-2ZM10 21h4"/>',mail:'<rect x="3" y="5" width="18" height="14" rx="3"/><path d="m3 7 9 6 9-6"/>'};
const icon=(key)=>'<svg class="glyph" viewBox="0 0 24 24" aria-hidden="true">'+paths[key]+'</svg>';
const NAV = [
  {id:'password',label:'密码'},
  {id:'verify',label:'验证'},
  {id:'identity',label:'证件'},
  {id:'bank',label:'金融'},
  {id:'settings',label:'设置'},
];
const items=[
{id:'jp',page:'bank',type:'银行卡',title:'日本旅行卡',region:'日本 · 发卡地',country:'jp',detail:'尾号 8826',expiry:'2027-03-31'},
{id:'us',page:'bank',type:'银行卡',title:'美国虚拟卡',region:'美国 · 发卡地',country:'us',detail:'尾号 4021',expiry:'2027-07-31'},
{id:'gb',page:'bank',type:'金融账户',title:'英国金融账户',region:'英国 · 开户地',country:'gb',detail:'GBP · 账户已遮罩'},
{id:'wallet',page:'bank',type:'电子钱包',title:'电子钱包',detail:'账户已遮罩'},
{id:'securities',page:'bank',type:'证券账户',title:'证券账户',detail:'资料核实 · 手工记录'},
{id:'sub',page:'bank',type:'订阅',title:'开发工具订阅',detail:'每月 · 演示订阅',expiry:'2026-12-20'},
{id:'login',page:'password',type:'登录账户',title:'开发账户',detail:'密码已遮罩'},
{id:'api',page:'password',type:'API 凭据',title:'API 凭据',detail:'定期复核'},
{id:'otp',page:'verify',type:'动态口令',title:'动态口令',detail:'固定演示资料'},
{id:'passkey',page:'verify',type:'通行密钥',title:'通行密钥',detail:'尚未接入系统'},
{id:'ssh',page:'verify',type:'SSH 密钥',title:'开发服务器',detail:'密钥已遮罩'},
{id:'recover',page:'verify',type:'恢复码',title:'账户恢复码',detail:'内容已遮罩'},
{id:'sim',page:'verify',type:'号码与套餐',title:'英国手机号码',region:'英国 · 号码归属地',country:'gb',detail:'保号维护'},
{id:'passport',page:'identity',type:'护照',title:'日本旅行证件',region:'日本 · 签发地（合成）',country:'jp',detail:'证件号码已遮罩',expiry:'2027-08-01'},
{id:'visa',page:'identity',type:'签证',title:'美国签证',region:'美国 · 签发地',country:'us',detail:'号码已遮罩'},
{id:'doc',page:'identity',type:'文档',title:'地址证明',detail:'附件示例'},
];
const initial=[
{id:1,target:'jp',trigger:'到期前',date:'2027-03-31',time:'09:00',zone:'Asia/Tokyo',period:'每月',offset:['30','7','1'],channel:['local'],status:'active'},
{id:2,target:'sim',trigger:'维护后滚动',date:'2026-12-08',time:'09:00',zone:'Europe/London',period:'每90天',offset:['7'],channel:['local','mail'],status:'active'},
{id:3,target:'sub',trigger:'周期重复',date:'2026-12-20',time:'09:00',zone:'Asia/Tokyo',period:'每月',offset:['7'],channel:['local','hook'],status:'active'}
];
let rules=structuredClone(initial),nextId=4,page='bank',filter='全部',selected='jp',mode='records',editing=null,focusFrom=null,scope='all';
const q=(s)=>document.querySelector(s);
const e=(x)=>String(x).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const titles={local:'本机通知',mail:'邮件 · 未配置',hook:'Webhook · 未配置'};
function art(country){
 const base='<svg class="art" viewBox="0 0 320 150" preserveAspectRatio="xMidYMid slice" aria-hidden="true">';
 if(country==='jp')return base+'<rect width="320" height="150" fill="#e4ddd2"/><g class="flag"><path d="M125 6Q210 -10 325 8V106Q226 87 125 109Z" fill="#f8eee4"/><circle cx="231" cy="52" r="34" fill="#c74453"/></g><path d="M91 150 202 39 320 150" fill="#647b92"/><path d="m171 70 31-31 34 34-21-7-13 10-13-10Z" fill="#f8eee4"/><path d="M254 139V92h10v47m31 0V92h10v47M246 92h66v-8h-66m7 25h53" stroke="#8b3039" stroke-width="6" fill="none"/><g fill="#e4a5b2"><circle cx="310" cy="33" r="15"/><circle cx="292" cy="44" r="12"/><circle cx="317" cy="53" r="13"/></g></svg>';
 if(country==='us')return base+'<rect width="320" height="150" fill="#547491"/><g class="flag"><rect x="125" width="220" height="113" fill="#f4eee1"/><path d="M125 9H345M125 28H345M125 47H345M125 66H345M125 85H345M125 104H345" stroke="#b83f50" stroke-width="9"/><rect x="125" width="94" height="62" fill="#233b68"/><g fill="#fff"><path d="m141 9 2 5 6 0-4 4 2 6-6-3-5 3 2-6-4-4h5Z"/><path d="m161 25 2 5 6 0-4 4 2 6-6-3-5 3 2-6-4-4h5Z"/><path d="m181 9 2 5 6 0-4 4 2 6-6-3-5 3 2-6-4-4h5Z"/><path d="m201 25 2 5 6 0-4 4 2 6-6-3-5 3 2-6-4-4h5Z"/></g></g><path d="M150 150V100h21V85h16v65h11V72h18v78h13V94h25v56h12V54h12v96h17V80h25v70Z" fill="#2f465d"/><path d="M288 139h-39l8-40 9-9-2-19-11-21 6-4 13 22 12 1 8 26-9 11Z" fill="#85aa9e"/><circle cx="271" cy="68" r="9" fill="#85aa9e"/><path d="m263 61 1-8 5 5 4-8 3 9 7-6-2 10" fill="#85aa9e"/></svg>';
 return base+'<rect width="320" height="150" fill="#263b64"/><g class="flag"><rect x="125" width="200" height="115" fill="#233b68"/><path d="m125 0 200 115m0-115L125 115" stroke="#eee9e0" stroke-width="18"/><path d="m125 0 200 115m0-115L125 115" stroke="#b74351" stroke-width="7"/><path d="M125 57h200M225 0v115" stroke="#eee9e0" stroke-width="28"/><path d="M125 57h200M225 0v115" stroke="#b74351" stroke-width="15"/></g><circle cx="285" cy="112" r="34" stroke="#e0c9a8" stroke-width="3" fill="none"/><path d="m285 78-16 34 16 34 17-34Z" stroke="#e0c9a8" stroke-width="1" fill="none"/><path d="M206 150V70h8V54l8-25 8 25v16h8v80Z" fill="#d0b488"/><circle cx="222" cy="70" r="9" fill="#f0e0bb"/><path d="M222 64v7l4 3" stroke="#554d4d" fill="none"/></svg>';
}
const item=(id)=>items.find(x=>x.id===id);
const ruleText=(r)=>r.trigger+' · '+r.date+(r.trigger==='周期重复'||r.trigger==='维护后滚动'?' · '+r.period:'')+' · '+r.offset.join('、')+' 天前';
const allFilters=()=>['全部',...new Set(items.filter(x=>x.page===page).map(x=>x.type))];
const toast=(msg)=>{q('#toast').textContent=msg;q('#toast').hidden=false;clearTimeout(toast.timer);toast.timer=setTimeout(()=>q('#toast').hidden=true,3000)};
function renderNav(){q('#tabs').innerHTML=NAV.map(x=>'<button data-tab="'+x.id+'" '+(x.id===(mode==='center'?'settings':page)?'aria-current="page"':'')+'>'+icon(x.id)+'<span>'+x.label+'</span></button>').join('')}
function render(){
 renderNav();
 if(mode==='center'){renderCenter();return}
 if(page==='settings'){q('#main').innerHTML='<section><div class="headline"><h1>设置</h1></div><div class="group"><div class="line">'+icon('bell')+'<div><strong>提醒中心</strong><small>所有资料的规则和维护事项</small></div><button data-act="center">查看</button></div><div class="line">'+icon('mail')+'<div><strong>通知渠道</strong><small>本机、邮件、Webhook</small></div><button data-act="channels">配置</button></div></div></section>';q('#detail').innerHTML='';return}
 const list=items.filter(x=>x.page===page&&(filter==='全部'||x.type===filter));
 if(!list.some(x=>x.id===selected))selected=list[0]?.id;
 q('#main').innerHTML='<section><div class="headline"><div><small>个人资料库</small><h1>'+NAV.find(x=>x.id===page).label+'</h1></div><button data-act="center" aria-label="查看全部提醒">'+icon('bell')+'</button></div><div class="seg" aria-label="资料分类">'+allFilters().map(f=>'<button data-filter="'+f+'" aria-pressed="'+(f===filter)+'">'+f+'</button>').join('')+'</div><div class="cards">'+list.map(x=>'<button class="card '+(x.country?'region':'')+'" data-item="'+x.id+'" aria-pressed="'+(x.id===selected)+'">'+(x.country?art(x.country):'')+'<small>'+e(x.region||x.type)+'</small><strong>'+e(x.title)+'</strong><span class="card-bottom">'+e(x.detail)+'</span><span class="tag">'+rules.filter(r=>r.target===x.id&&r.status==='active').length+' 项提醒</span></button>').join('')+'</div></section>';
 renderDetail();observe();
}
function renderDetail(){const x=item(selected);if(!x){q('#detail').innerHTML='';return}const rr=rules.filter(r=>r.target===x.id);q('#detail').innerHTML='<section class="detail-panel"><small>'+e(x.type)+'</small><h2>'+e(x.title)+'</h2><div class="line"><div><small>资料</small><strong>'+e(x.detail)+'</strong></div></div><div class="line">'+icon('bell')+'<div><strong>提醒</strong><small>'+rr.length+' 条规则</small></div><button data-new="'+x.id+'">添加</button></div>'+rr.map(ruleRow).join('')+'<button class="primary wide" data-new="'+x.id+'">新增提醒</button></section>'}
function ruleRow(r){return '<div class="line">'+icon('bell')+'<div><strong>'+e(ruleText(r))+'</strong><small>'+e(r.channel.map(c=>titles[c]).join(' / '))+' · '+({active:'待处理',paused:'已暂停',done:'已完成'}[r.status])+(r.snooze?' · 已延后一天':'')+'</small></div><button data-edit="'+r.id+'">编辑</button></div><div class="meta"><button data-toggle="'+r.id+'" '+(r.status==='done'?'disabled':'')+'>'+(r.status==='paused'?'恢复':'暂停')+'</button><button data-snooze="'+r.id+'" '+(r.status!=='active'?'disabled':'')+'>延后一天</button><button data-delete="'+r.id+'">删除</button><button data-done="'+r.id+'">'+(r.status==='done'?'撤销完成':'完成')+'</button></div>'}
function renderCenter(){const counts={all:rules.length,active:rules.filter(r=>r.status==='active').length,paused:rules.filter(r=>r.status==='paused').length,done:rules.filter(r=>r.status==='done').length};const rr=rules.filter(r=>scope==='all'||r.status===scope);q('#main').innerHTML='<section><div class="headline"><div><small>维护事项</small><h1>提醒中心</h1></div><button data-act="channels">通知渠道</button></div><div class="stats">'+Object.entries({all:'全部',active:'待处理',paused:'已暂停',done:'已完成'}).map(([id,name])=>'<button class="stat" data-scope="'+id+'" aria-pressed="'+(id===scope)+'"><small>'+name+'</small><strong>'+counts[id]+'</strong></button>').join('')+'</div>'+ (rr.length?rr.map(r=>'<div class="group"><h3>'+e(item(r.target).title)+'</h3>'+ruleRow(r)+'</div>').join(''):'<div class="group">暂无此类提醒</div>')+'</section>';q('#detail').innerHTML='<section class="detail-panel"><h2>新增提醒</h2><p class="hint">选择要关联的资料</p><label><select id="target-select">'+items.map(x=>'<option value="'+x.id+'">'+e(x.title)+'</option>').join('')+'</select></label><button class="primary wide" data-act="new-center">新增规则</button></section>'}
function openRule(target,id){editing=id??null;focusFrom=document.activeElement;const x=item(target);const r=rules.find(x=>x.id===id);const form=q('#rule-form');form.reset();form.dataset.target=target;q('#editor-title').textContent=r?'编辑提醒':'新增提醒';q('#target-name').textContent=x.title;if(r){for(const name of ['trigger','date','time','zone','period'])form.elements[name].value=r[name];for(const name of ['offset','channel'])for(const box of form.querySelectorAll('[name='+name+']'))box.checked=r[name].includes(box.value)}else if(x.expiry){form.elements.date.value=x.expiry;form.elements.trigger.value='到期前'}updateEditor();q('#editor').showModal()}
function updateEditor(){const t=q('#rule-form').elements.trigger.value;q('#period-field').hidden=!['周期重复','维护后滚动'].includes(t);q('#rule-hint').textContent=t==='手工事件'?'事件由用户确认，不自动获取外部状态。':'仅保存本次预览；外部渠道未接入。'}
q('#rule-form').addEventListener('change',updateEditor);
q('#rule-form').addEventListener('submit',ev=>{ev.preventDefault();const fd=new FormData(ev.target);const offset=fd.getAll('offset'),channel=fd.getAll('channel');if(!offset.length||!channel.length){q('#rule-hint').textContent='至少选择一个提前量和一个通知渠道。';return}const old=rules.find(r=>r.id===editing);const r={id:old?.id??nextId++,target:ev.target.dataset.target,trigger:fd.get('trigger'),date:fd.get('date'),time:fd.get('time'),zone:fd.get('zone'),period:fd.get('period'),offset,channel,status:old?.status??'active'};rules=old?rules.map(x=>x.id===old.id?r:x):[...rules,r];q('#editor').close();render();toast('已保存演示规则，未安排真实通知')});
function showChannels(){focusFrom=document.activeElement;q('#channel-list').innerHTML=[['本机通知','待系统权限验证'],['邮件','未配置 · 需要授权'],['HTTPS Webhook','未配置 · 需要授权'],['自托管 Relay','后续 · 可选独立服务'],['Bark / ntfy / Telegram','后续渠道适配']].map(([name,status])=>'<div class="line"><div><strong>'+name+'</strong><small>'+status+'</small></div><button data-test="preview">预览</button></div>').join('');q('#channel-list').insertAdjacentHTML('beforeend','<p class="hint" id="channel-preview" role="status">测试内容仅显示通用文本。</p>');q('#channels').showModal()}
document.addEventListener('click',ev=>{const b=ev.target.closest('button');if(!b||b.disabled)return;const d=b.dataset;if(d.tab){page=d.tab;mode='records';filter='全部';render();return}if(d.filter){filter=d.filter;render();return}if(d.item){selected=d.item;render();if(innerWidth<=780)q('#detail').scrollIntoView({behavior:matchMedia('(prefers-reduced-motion: reduce)').matches?'auto':'smooth',block:'start'});return}if(d.scope){scope=d.scope;render();return}if(d.delete){rules=rules.filter(r=>r.id!==Number(d.delete));render();toast('已删除演示规则');return}if(d.test){q('#channel-preview').textContent='测试预览：有一项 keex 维护事项待处理。未发送消息。';return}if(d.close){q('#'+d.close).close();return}if(d.new){openRule(d.new);return}if(d.edit){const r=rules.find(x=>x.id===Number(d.edit));openRule(r.target,r.id);return}for(const key of ['toggle','done','snooze'])if(d[key]){const r=rules.find(x=>x.id===Number(d[key]));if(key==='toggle')r.status=r.status==='paused'?'active':'paused';if(key==='done')r.status=r.status==='done'?'active':'done';if(key==='snooze')r.snooze=true;render();toast('仅更新演示状态');return}if(d.act==='new-center'){openRule(q('#target-select').value);return}if(d.act==='channels'){showChannels();return}if(d.act==='center'||b.id==='center'){mode='center';scope='all';render();return}if(b.id==='theme'){document.documentElement.dataset.theme=document.documentElement.dataset.theme==='light'?'dark':'light'}});
for(const id of ['editor','channels'])q('#'+id).addEventListener('close',()=>{if(focusFrom?.isConnected)focusFrom.focus()});
const observer=new IntersectionObserver(entries=>entries.forEach(x=>x.target.classList.toggle('offscreen',!x.isIntersecting)));
function observe(){observer.disconnect();document.querySelectorAll('.card.region').forEach(x=>observer.observe(x))}
document.addEventListener('visibilitychange',()=>document.body.classList.toggle('paused',document.hidden));
render();
