use crate::settings::{self, Shared};
use std::{io::{Read, Write}, net::{TcpListener, TcpStream}, path::PathBuf, time::Duration};

const PAGE: &str = r##"<!doctype html><meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>WaveletRust</title><link rel="stylesheet" href="/dashboard.css">
<body class="min-h-screen bg-canvas font-sans text-slate-200">
<header class="dashboard-header">
<h1 class="text-2xl font-bold">WaveletRust</h1>
<label class="eq-control">EQ
<input type="checkbox" role="switch" id="enabled" class="eq-switch" aria-label="Enable EQ" onchange="applySettings()"></label>
<div class="process-metrics" aria-label="WaveletRust process usage">
<div class="metric"><span class="text-muted">RAM</span> <b id="ram-usage">—</b></div>
<div class="metric"><span class="text-muted">CPU</span> <b id="cpu-usage">—</b></div>
</div>
<div class="status-row"><p id="status" class="state text-sm" role="status" aria-live="polite">Loading</p>
<small id="hint" class="text-muted" hidden></small></div>
</header>
<main class="mx-auto max-w-2xl space-y-4 p-5">
<div class="header-space" aria-hidden="true"></div>
<section class="panel"><h2 class="mb-3 text-xl font-semibold">Equalizer</h2><svg class="my-4 w-full rounded-lg bg-canvas" viewBox="0 0 300 110" width="100%" role="img" aria-label="EQ gain graph"><path d="M10 55H290" stroke="#64748b" stroke-dasharray="4 4"/><polyline id="curve" fill="none" stroke="#60a5fa" stroke-width="3"/></svg>
<div class="space-y-3" id="bands"></div>
<p id="msg" role="status" aria-live="polite"></p></section>
<section class="panel"><h2 class="mb-3 text-xl font-semibold">Audio Effects</h2>
<div id="effects" class="space-y-3"></div>
<p class="text-sm text-muted">Android approximations. Strong boosts may clip.</p></section>
<details class="panel"><summary class="cursor-pointer text-xl font-semibold">Audio Settings</summary>
<div class="space-y-3">
<div><label class="block text-sm" for="preamp">Preamp Gain <b id="preamp-value">0.0 dB</b></label>
<input class="block w-full accent-accent" type="range" id="preamp" min="-20" max="20" step="0.1" value="0" oninput="el('preamp-value').textContent=Number(this.value).toFixed(1)+' dB';if(loaded)queueSettings()">
<button class="action" onclick="el('preamp').value=0;el('preamp').dispatchEvent(new Event('input'));syncThumbs()">Reset preamp</button></div>
<div><label class="block text-sm" for="balance">Channel Balance <b id="balance-value">Center</b></label>
<div class="flex justify-between text-sm text-muted"><span>Left</span><span>Right</span></div>
<input class="block w-full accent-accent" type="range" id="balance" min="-20" max="20" step="0.1" value="0" oninput="balanceChanged()">
<button class="action" onclick="el('balance').value=0;balanceChanged();syncThumbs()">Center balance</button></div>
</div></details>
<section class="panel"><h2 class="mb-3 text-xl font-semibold">Presets</h2>
<label class="block text-sm" for="presets">Preset</label>
<select class="field" id="presets" onchange="selectPreset()">
<option value="">Choose a preset</option>
<optgroup label="Built-in"><option value="builtin:0">Flat</option><option value="builtin:1">Bass cut</option></optgroup>
</select>
<input class="field" id="name" maxlength="32" placeholder="Preset name" aria-label="Preset name">
<div class="button-row"><button class="action" onclick="presetAction('save')">Save / replace</button>
<button class="action" id="undo-preset" onclick="undoPreset()" disabled>Undo changes</button>
<button class="action preset-select-action" onclick="presetAction('rename')" disabled>Rename</button><button class="action preset-select-action" onclick="presetAction('delete')" disabled>Delete</button></div></section>
<section class="panel"><h2 class="mb-3 text-xl font-semibold">Device profiles</h2>
<p id="route-name" class="text-sm">Checking audio route</p>
<label class="block text-sm" for="device-preset">Preset for this Bluetooth device</label>
<select class="field" id="device-preset" disabled></select>
<div class="button-row"><button class="action" id="assign-device" onclick="assignDevice()" disabled>Save assignment</button></div>
<p id="device-status" role="status" aria-live="polite"></p></section>
<section class="panel"><h2 class="mb-3 text-xl font-semibold">Module update</h2><p id="version">Loading version</p>
<div class="button-row"><button class="action" onclick="checkUpdate()">Check for update</button>
<button class="action" id="install" onclick="installUpdate()" disabled>Install update</button></div>
<p id="update-status" role="status" aria-live="polite"></p></section>
<script>
const bands=document.querySelector('#bands'), vals=Array(31).fill(0), hz=Array.from({length:31},(_,i)=>20*Math.pow(1000,i/30));
const bandRows=[];
const groups=[
  {name:'Low',range:'20–252 Hz',end:12},
  {name:'Mid',range:'317–2,518 Hz',end:22},
  {name:'High',range:'3,170–20,000 Hz',end:31}
];
let groupIndex=0;
const groupTracks=groups.map((group,index)=>{
  const details=document.createElement('details');
  details.className='eq-group';
  const summary=document.createElement('summary');
  summary.innerHTML='<span>'+group.name+'</span><small>'+group.range+'</small>';
  const strip=document.createElement('div');
  strip.className='band-strip';strip.setAttribute('aria-label',group.name+' equalizer bands');
  details.append(summary,strip);bands.append(details);
  return strip;
});
for(let i=0;i<31;i++){
  while(i>=groups[groupIndex].end)groupIndex++;
  let row=document.createElement('div');row.className='band-item text-sm';
  row.innerHTML='<div class="band-track eq-track"><div class="eq-knob" role="slider" tabindex="0" aria-orientation="vertical" aria-label="'+Number(hz[i].toPrecision(4))+' Hz gain" aria-valuemin="-12" aria-valuemax="12" aria-valuenow="0"></div></div><div class="band-frequency">'+Number(hz[i].toPrecision(4))+' Hz</div><b id="v'+i+'">0 dB</b>';
  const reset=document.createElement('button');
  reset.type='button';reset.className='action';reset.textContent='Reset';
  reset.setAttribute('aria-label','Reset '+Number(hz[i].toPrecision(4))+' Hz');
  reset.addEventListener('click',()=>change(i,0));
  const steps=document.createElement('div');steps.className='band-steps';
  for(const [symbol,delta] of [['−',-1],['+',1]]){
    const button=document.createElement('button');button.type='button';button.textContent=symbol;
    button.setAttribute('aria-label',(delta<0?'Decrease ':'Increase ')+Number(hz[i].toPrecision(4))+' Hz by 0.1 dB');
    button.addEventListener('click',()=>change(i,Math.round(Math.max(-12,Math.min(12,vals[i]+delta/10))*10)/10));
    steps.append(button);
  }
  row.append(steps);
  row.append(reset);
  groupTracks[groupIndex].append(row);bandRows.push(row);
  const track=row.querySelector('.eq-track'), knob=row.querySelector('.eq-knob');
  let pointer=null, startY=0, startValue=0;
  knob.addEventListener('pointerdown',e=>{
    if(pointer!==null||e.button!==0)return;
    pointer=e.pointerId;startY=e.clientY;startValue=vals[i];
    knob.setPointerCapture(pointer);
  });
  knob.addEventListener('pointermove',e=>{
    if(e.pointerId!==pointer)return;
    const travel=track.clientHeight-knob.offsetHeight;
    if(travel>0)change(i,Math.round(Math.max(-12,Math.min(12,startValue+(startY-e.clientY)*24/travel))*10)/10);
  });
  const finish=e=>{if(e.pointerId===pointer)pointer=null};
  knob.addEventListener('pointerup',finish);
  knob.addEventListener('pointercancel',finish);
  knob.addEventListener('lostpointercapture',finish);
  knob.addEventListener('keydown',e=>{
    const delta={ArrowLeft:-0.1,ArrowDown:-0.1,ArrowRight:0.1,ArrowUp:0.1,PageDown:-1,PageUp:1};
    if(!(e.key in delta)&&e.key!=='Home'&&e.key!=='End')return;
    e.preventDefault();
    const v=e.key==='Home'?-12:e.key==='End'?12:vals[i]+delta[e.key];
    change(i,Math.round(Math.max(-12,Math.min(12,v))*10)/10);
  });
}
function change(i,v){v=Math.max(-12,Math.min(12,Number(v)));vals[i]=v;document.querySelector('#v'+i).textContent=v.toFixed(1)+' dB';const knob=bandRows[i].querySelector('.eq-knob');knob.style.setProperty('--position',((v+12)/24*100)+'%');knob.setAttribute('aria-valuenow',v);knob.setAttribute('aria-valuetext',v.toFixed(1)+' dB');document.querySelector('#curve').setAttribute('points',vals.map((g,j)=>(10+280*j/30)+','+(55-g*3)).join(' '));if(loaded)queueSettings()}
function preset(n){
  applyPresetSnapshot({bands:vals.map((_,i)=>n&&hz[i]<=230?-6:0),effects:Array(5).fill(0)});
}
const el=id=>document.getElementById(id);
// Keep the range input as the value source and keyboard-accessible slider.
function makeThumbOnly(input){
  const track=document.createElement('div'), knob=document.createElement('div');
  track.className='eq-track';knob.className='eq-knob';
  knob.setAttribute('aria-hidden','true');
  input.before(track);track.append(knob);
  input.classList.add('thumb-value');
  const min=Number(input.min), max=Number(input.max), step=Number(input.step)||1;
  const sync=()=>{
    const position=((Number(input.value)-min)/(max-min)*100)+'%';
    knob.style.setProperty('--position',position);
    track.style.setProperty('--position',position);
  };
  if(input.id.startsWith('fx'))track.classList.add('effect-track');
  input.addEventListener('input',sync);
  input.syncThumb=sync;sync();
  let pointer=null, startX=0, startValue=0;
  knob.addEventListener('pointerdown',e=>{
    if(pointer!==null||e.button!==0)return;
    pointer=e.pointerId;startX=e.clientX;startValue=Number(input.value);
    input.focus({preventScroll:true});knob.setPointerCapture(pointer);
  });
  knob.addEventListener('pointermove',e=>{
    if(e.pointerId!==pointer)return;
    const travel=track.clientWidth-knob.offsetWidth;if(travel<=0)return;
    const raw=startValue+(e.clientX-startX)*(max-min)/travel;
    const v=Math.max(min,Math.min(max,min+Math.round((raw-min)/step)*step));
    if(Number(input.value)!==Number(v.toFixed(4))){
      input.value=v.toFixed(4);input.dispatchEvent(new Event('input',{bubbles:true}));
    }
  });
  const finish=e=>{if(e.pointerId===pointer)pointer=null};
  knob.addEventListener('pointerup',finish);
  knob.addEventListener('pointercancel',finish);
  knob.addEventListener('lostpointercapture',finish);
}
const effectNames=['Clarity','Ambience','Surround Sound','Dynamic Boost','Bass Boost'];
const effectValues=Array(5).fill(0);
effectNames.forEach((name,i)=>{
  const row=document.createElement('div');
  row.innerHTML='<label class="block text-sm" for="fx'+i+'">'+name+' <b id="fxv'+i+'">0</b></label><input class="block w-full accent-accent" type="range" min="0" max="10" step="1" value="0" id="fx'+i+'">';
  el('effects').append(row);
  el('fx'+i).addEventListener('input',e=>{effectValues[i]=Number(e.target.value);el('fxv'+i).textContent=e.target.value;if(loaded)queueSettings()});
});
['preamp','balance',...effectNames.map((_,i)=>'fx'+i)].forEach(id=>makeThumbOnly(el(id)));
function syncThumbs(){
  ['preamp','balance',...effectNames.map((_,i)=>'fx'+i)].forEach(id=>el(id).syncThumb());
}
let currentDevice=null;
async function loadDevice(force=false){
  try{
    const r=await fetch('/api/device');if(!r.ok)throw Error();
    const d=await r.json();
    if(!force&&currentDevice===d.name&&el('device-preset').options.length)return;
    currentDevice=d.name;
    el('route-name').textContent=d.name?'Bluetooth: '+d.name:'No active Bluetooth route';
    const select=el('device-preset');
    select.replaceChildren(new Option('No assignment',''));
    for(const o of el('presets').options){
      if(o.value.startsWith('saved:'))select.add(new Option(o.textContent,o.value.slice(6)));
    }
    select.value=d.preset||'';select.disabled=!d.name;el('assign-device').disabled=!d.name;
  }catch(e){el('route-name').textContent='Unable to read audio route'}
}
async function assignDevice(){
  if(!currentDevice)return;
  const body=currentDevice+'|'+el('device-preset').value;
  try{
    const r=await fetch('/api/device',{method:'POST',headers:{'Content-Type':'text/plain','X-Wavelet-Request':'1'},body});
    if(!r.ok)throw Error();el('device-status').textContent='Assignment saved';
  }catch(e){el('device-status').textContent='Unable to save assignment'}
}
function balanceChanged(){
  el('balance').syncThumb?.();
  const v=Number(el('balance').value);
  el('balance-value').textContent=v===0?'Center':(v<0?'L ':'R ')+Math.abs(v).toFixed(1)+' dB';
  if(loaded)queueSettings();
}
let loaded=false, pendingEdits=false, saving=false;
let updateTarget=null;
function displayState(label,kind,hint){
  el('status').textContent=label;el('status').dataset.kind=kind;
  const detail=label==='EQ active'?(hint.match(/session \d+/)?.[0]||''):label==='EQ disabled'?'':hint;
  el('hint').textContent=detail||'';el('hint').hidden=!detail;
}
function dirty(){pendingEdits=true;displayState('Unsaved changes','pending','Press Save settings to apply changes.')}
async function load(){let r=await fetch('/api/settings');let o=await r.json();el('enabled').checked=o.enabled;el('preamp').value=(o.preamp||0)/100;el('preamp-value').textContent=Number(el('preamp').value).toFixed(1)+' dB';el('balance').value=(o.balance||0)/100;balanceChanged();(o.effects||Array(5).fill(0)).forEach((v,i)=>{effectValues[i]=v;el('fx'+i).value=v;el('fxv'+i).textContent=v});syncThumbs();o.bands.forEach((v,i)=>change(i,v/100));loaded=true}
let timer, sending=false, revision=0, sent=0;
function queueSettings(){revision++;pendingEdits=true;updatePresetMarker();clearTimeout(timer);timer=setTimeout(applySettings,75)}
async function applySettings(){
  clearTimeout(timer);
  if(sending)return;
  if(revision===sent)revision++;
  sending=true;const current=revision;
  saving=true;displayState('Applying settings','pending','Waiting for the audio bridge.');
  try {
    let body='enabled='+el('enabled').checked+'\ntakeover='+el('enabled').checked+'\npreamp='+Math.round(Number(el('preamp').value)*100)+'\nbalance='+Math.round(Number(el('balance').value)*100)+'\neffects='+effectValues.join(',')+'\nbands='+vals.map(v=>Math.round(v*100)).join(',')+'\n';
    let r=await fetch('/api/settings',{method:'POST',headers:{'Content-Type':'text/plain','X-Wavelet-Request':'1'},body});
    if(!r.ok) throw Error('Save failed');
    sent=current;pendingEdits=revision!==sent;el('msg').textContent='Applied automatically';
  } catch(e){el('msg').textContent='Apply failed';displayState('Apply failed','error','Check the connection and change a setting to retry.')}
  finally{saving=false;sending=false;if(revision!==current)queueSettings();else if(!pendingEdits)await refreshStatus()}
}
function dirty(){queueSettings()}
async function refreshMetrics(){
  try{
    let r=await fetch('/api/metrics');if(!r.ok)throw Error();
    let m=await r.json();
    el('ram-usage').textContent=m.ramKiB==null?'—':(m.ramKiB/1024).toFixed(1)+' MiB';
    el('cpu-usage').textContent=m.cpuPercent==null?'—':m.cpuPercent.toFixed(1)+'%';
  }catch(e){el('ram-usage').textContent='—';el('cpu-usage').textContent='—'}
}
async function refreshStatus(){
  if(pendingEdits||saving)return;
  try{
    let r=await fetch('/api/status');if(!r.ok)throw Error();
    let status=await r.text();
    if(status.startsWith('EQ active')) displayState('EQ active','active',status);
    else if(status==='EQ disabled') displayState('EQ disabled','','');
    else if(status.includes('Waiting')) displayState('Waiting for audio','pending','Play audio in a supported media app to attach EQ.');
    else if(status.includes('stopped')||status.includes('ERR')) displayState('EQ unavailable','error',status);
    else if(status.includes('retry')||status.includes('exited')) displayState('Retrying audio bridge','pending',status);
    else displayState('Starting EQ','pending',status);
  }catch(e){displayState('Disconnected','error','Unable to reach the daemon.')}
}
let presetBaseline=null, previousPreset='';
const presetSnapshot=()=>({bands:vals.slice(),effects:effectValues.slice()});
function applyPresetSnapshot(snapshot){
  snapshot.bands.forEach((v,i)=>change(i,v));
  if(snapshot.effects) snapshot.effects.forEach((v,i)=>{
    effectValues[i]=v;el('fx'+i).value=v;el('fxv'+i).textContent=v;
  });
  syncThumbs();if(loaded)queueSettings();
}
function updatePresetMarker(){
  const select=el('presets');
  const modified=!!presetBaseline&&previousPreset!==''&&
    (vals.some((v,i)=>v!==presetBaseline.bands[i])||
    (presetBaseline.effects&&effectValues.some((v,i)=>v!==presetBaseline.effects[i])));
  for(const option of select.options){
    if(!option.dataset.label)option.dataset.label=option.textContent;
    option.textContent=option.dataset.label+(modified&&option.value===previousPreset?' *':'');
  }
  el('undo-preset').disabled=!modified;
}
function undoPreset(){
  if(!presetBaseline)return;
  applyPresetSnapshot(presetBaseline);updatePresetMarker();syncPresetButtons();
}
function syncPresetButtons(){
  const selected=el('presets').value.startsWith('saved:');
  document.querySelectorAll('.preset-select-action').forEach(b=>b.disabled=!selected);
}
function selectPreset(){
  const value=el('presets').value;syncPresetButtons();
  if(value.startsWith('builtin:')){
    preset(Number(value.slice(8)));previousPreset=value;
    presetBaseline=presetSnapshot();updatePresetMarker();
  }
  else if(value.startsWith('saved:'))presetAction('load');
  else {previousPreset=value;presetBaseline=null;updatePresetMarker();}
}
async function listPresets(){
  const select=el('presets'), previous=select.value;
  const placeholder=new Option('Choose a preset','');
  const builtins=document.createElement('optgroup');builtins.label='Built-in';
  builtins.append(new Option('Flat','builtin:0'),new Option('Bass cut','builtin:1'));
  select.replaceChildren(placeholder,builtins);
  try{
    const r=await fetch('/api/presets');if(!r.ok)throw Error();
    const names=await r.json();
    if(names.length){
      const saved=document.createElement('optgroup');saved.label='Saved';
      saved.append(...names.map(n=>new Option(n,'saved:'+n)));select.append(saved);
    }
    if(Array.from(select.options).some(o=>o.value===previous))select.value=previous;
  }catch(e){el('msg').textContent='Unable to load saved presets'}
  syncPresetButtons();
}
async function presetAction(action){
  const name=el('name').value.trim(), value=el('presets').value, selected=value.startsWith('saved:')?value.slice(6):'';
  if(action!=='save'&&!selected)return;
  const body=action+'|'+selected+'|'+name+'|'+vals.map(v=>Math.round(v*100)).join(',')+';'+effectValues.join(',');
  try{
    const r=await fetch('/api/presets',{method:'POST',headers:{'Content-Type':'text/plain','X-Wavelet-Request':'1'},body});
    if(!r.ok)throw Error();
    if(action==='load'){
      const [bandsText,fxText]=(await r.text()).split(';');
      const v=bandsText.split(',');
      if(v.length!==31||el('presets').value!==value)return;
      // Legacy presets contain only EQ bands and leave current effects unchanged.
      applyPresetSnapshot({bands:v.map(g=>Number(g)/100),effects:fxText?fxText.split(',').map(Number):null});
      previousPreset=value;presetBaseline=presetSnapshot();updatePresetMarker();return;
    }
    await listPresets();
    const next=action==='delete'?'':'saved:'+name;
    if(Array.from(el('presets').options).some(o=>o.value===next))el('presets').value=next;
    previousPreset=el('presets').value;
    presetBaseline=previousPreset?presetSnapshot():null;
    syncPresetButtons();updatePresetMarker();el('name').value='';await loadDevice(true);
  }catch(e){el('msg').textContent='Preset operation failed'}
}
async function checkUpdate(){
  const msg=el('update-status');el('install').disabled=true;msg.textContent='Checking GitHub…';
  try {
    for(let i=0;i<35;i++){
      let r=await fetch('/api/update/check');if(!r.ok)throw Error();
      let data=await r.json();if(data.checking){await new Promise(r=>setTimeout(r,1000));continue}
      if(data.error)throw Error();
      el('version').textContent='Installed '+data.installed;
      msg.textContent=data.available?'Update available: '+data.latest:'Up to date';
      updateTarget=data.available?data.latest:null;
      el('install').disabled=!data.available;return;
    }throw Error();
  }catch(e){msg.textContent='Unable to check GitHub. Try again.'}
}
async function installUpdate(){
  if(!updateTarget)return;
  const target=updateTarget;
  el('install').disabled=true;const msg=el('update-status');msg.textContent='Starting update…';
  try{
    let r=await fetch('/api/update/install',{method:'POST',headers:{'X-Wavelet-Request':'1'},body:'install=1'});
    if(!r.ok)throw Error();
    for(let i=0;i<240;i++){
      await new Promise(r=>setTimeout(r,1500));
      try{
        let response=await fetch('/api/update/status',{cache:'no-store'});if(!response.ok)throw Error();
        let s=await response.text();msg.textContent=s;
        if(s.startsWith('Update failed')||s.startsWith('No newer'))return;
        if(s.startsWith('Installed')||s.startsWith('Magisk installation complete')||s.startsWith('Update activated')){
          let version=await fetch('/api/update/version',{cache:'no-store'});
          if(version.ok&&(await version.text()).trim()===target){
            msg.textContent='Update activated. Refreshing...';
            location.reload();return;
          }
          msg.textContent='Finishing update...';
        }
      }catch(e){msg.textContent='Waiting for daemon restart…'}
    }msg.textContent='Update status timed out. Check Magisk.';
  }catch(e){msg.textContent='Unable to start update';el('install').disabled=false}
}
const localDashboard=['127.0.0.1','localhost'].includes(location.hostname);
const dashboardHeader=document.querySelector('.dashboard-header');
function sizeHeaderSpace(){
  document.documentElement.style.setProperty('--header-height',dashboardHeader.offsetHeight+'px');
}
if('ResizeObserver' in window) new ResizeObserver(sizeHeaderSpace).observe(dashboardHeader);
window.addEventListener('resize',sizeHeaderSpace);
sizeHeaderSpace();
let compact=false, scrollFrame=false;
function updateHeader(){
  scrollFrame=false;
  const next=window.scrollY>(compact?32:100);
  if(next!==compact){compact=next;document.querySelector('.dashboard-header').classList.toggle('compact',compact)}
}
window.addEventListener('scroll',()=>{
  if(!scrollFrame){scrollFrame=true;requestAnimationFrame(updateHeader)}
},{passive:true});
updateHeader();
if(!localDashboard){
  el('install').hidden=true;
  el('update-status').textContent='Install updates from the phone dashboard.';
}
fetch('/api/update/version').then(r=>r.text()).then(v=>el('version').textContent='Installed '+v).catch(()=>{});
load();listPresets().then(loadDevice);refreshStatus();setInterval(refreshStatus,3000);
setInterval(()=>loadDevice(),15000);
refreshMetrics();setInterval(refreshMetrics,3000);
</script></main></body>"##;

fn serve(mut stream: TcpStream, shared: &Shared, path: &PathBuf) -> std::io::Result<()> {
    let peer = stream.peer_addr()?.ip();
    let local = peer.is_loopback();
    if !allowed_peer(peer) { return Ok(()); }
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        let n = stream.read(&mut chunk)?;
        if n == 0 { return Ok(()); }
        buf.extend_from_slice(&chunk[..n]);
        if buf.len() > 8192 { return Ok(()); }
        if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            let headers = String::from_utf8_lossy(&buf[..end]);
            let length = headers.lines().filter_map(|l| l.split_once(':'))
                .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
                .and_then(|(_, v)| v.trim().parse::<usize>().ok()).unwrap_or(0);
            if length > 1024 { return Ok(()); }
            if buf.len() >= end + 4 + length { break; }
        }
    }
    let request = String::from_utf8_lossy(&buf);
    let headers = request.split_once("\r\n\r\n").map(|p| p.0).unwrap_or("");
    let header = |name: &str| headers.lines().skip(1).filter_map(|l| l.split_once(':'))
        .find(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, value)| value.trim());
    let Some(host) = header("Host") else { return Ok(()) };
    let host_ok = host.eq_ignore_ascii_case("localhost:8766") || host.strip_suffix(":8766")
        .and_then(|s| s.parse::<std::net::Ipv4Addr>().ok())
        .is_some_and(|ip| ip.is_loopback() || ip.is_private() || ip.is_link_local());
    if !host_ok { return Ok(()); }
    let same_origin = header("Origin").is_none_or(|origin| origin == format!("http://{host}"));
    if !same_origin { return Ok(()); }
    let permitted = headers.lines().any(|l| l.eq_ignore_ascii_case("X-Wavelet-Request: 1"));
    let request_line = request.lines().next().unwrap_or("");
    let first = if request_line.starts_with("GET /?") && request_line.ends_with(" HTTP/1.1") {
        "GET / HTTP/1.1"
    } else { request_line };
    let (code, mime, body) = match first {
        "GET / HTTP/1.1" => ("200 OK", "text/html; charset=utf-8", PAGE.to_owned()),
        "GET /api/update/version HTTP/1.1" => ("200 OK", "text/plain", crate::update::version()),
        "GET /api/update/check HTTP/1.1" => ("200 OK", "application/json", crate::update::check()),
        "GET /api/update/status HTTP/1.1" => ("200 OK", "text/plain", crate::update::status()),
        "POST /api/update/install HTTP/1.1" => {
            let body = request.split_once("\r\n\r\n").map(|p| p.1).unwrap_or("");
            let origin_ok = headers.lines().any(|l| l.eq_ignore_ascii_case("Origin: http://127.0.0.1:8766") || l.eq_ignore_ascii_case("Origin: http://localhost:8766"));
            if !local || !permitted || !origin_ok || body != "install=1" { ("403 Forbidden", "text/plain", "Forbidden".into()) }
            else if crate::update::start() { ("202 Accepted", "text/plain", "Started".into()) }
            else { ("500 Internal Server Error", "text/plain", "Start failed".into()) }
        }
        "GET /dashboard.css HTTP/1.1" => ("200 OK", "text/css", include_str!("../assets/dashboard.css").to_owned()),
        "GET /api/metrics HTTP/1.1" => ("200 OK", "application/json", crate::metrics::json()),
        "GET /api/device HTTP/1.1" => match crate::devices::assignment_json(path) {
            Ok(json) => ("200 OK", "application/json", json),
            Err(_) => ("500 Internal Server Error", "text/plain", "Device read failed".into()),
        },
        "POST /api/device HTTP/1.1" => {
            if !permitted { return Ok(()); }
            let body = request.split_once("\r\n\r\n").map(|p| p.1).unwrap_or("");
            let _guard = shared.lock().unwrap();
            match crate::devices::assign_current(path, body) {
                Ok(()) => ("200 OK", "text/plain", "Saved".into()),
                Err(_) => ("400 Bad Request", "text/plain", "Invalid assignment".into()),
            }
        }
        "GET /api/status HTTP/1.1" => ("200 OK", "text/plain", shared.lock().unwrap().1.clone()),
        "GET /api/settings HTTP/1.1" => {
            let s = &shared.lock().unwrap().0;
            ("200 OK", "application/json", format!("{{\"enabled\":{},\"takeover\":{},\"preamp\":{},\"balance\":{},\"effects\":{:?},\"bands\":{:?}}}", s.enabled, s.takeover, s.preamp, s.balance, s.effects, s.bands))
        }
        "GET /api/presets HTTP/1.1" => {
            match crate::presets::load(&path.with_extension("presets")) {
                Ok(map) => {
                    let names = map.keys().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(",");
                    ("200 OK", "application/json", format!("[{names}]"))
                }
                Err(_) => ("500 Internal Server Error", "text/plain", "Preset read failed".into()),
            }
        }
        "POST /api/presets HTTP/1.1" => {
            if !permitted { return Ok(()); }
            let _guard = shared.lock().unwrap();
            let body = request.split_once("\r\n\r\n").map(|p| p.1).unwrap_or("");
            match crate::presets::action(&path.with_extension("presets"), body) {
                Ok(result) => ("200 OK", "text/plain", result),
                Err(_) => ("400 Bad Request", "text/plain", "Invalid preset operation".into()),
            }
        }
        "POST /api/settings HTTP/1.1" => {
            if !permitted { return Ok(()); }
            let body = request.split_once("\r\n\r\n").map(|p| p.1).unwrap_or("");
            match settings::Settings::parse(body) {
                Ok(s) if settings::save(path, &s).is_ok() => {
                    let mut state = shared.lock().unwrap();
                    if state.0 != s {
                        state.1 = if s.enabled { "Applying EQ settings".into() } else { "EQ disabled".into() };
                        state.0 = s;
                    }
                    ("200 OK", "text/plain", "Saved".into())
                }
                _ => ("400 Bad Request", "text/plain", "Invalid settings or save failed".into()),
            }
        }
        _ => ("404 Not Found", "text/plain", "Not found".into()),
    };
    write!(stream, "HTTP/1.1 {code}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n{body}", body.len())
}

fn allowed_peer(peer: std::net::IpAddr) -> bool {
    peer.is_loopback() ||
        matches!(peer, std::net::IpAddr::V4(ip) if ip.is_private() || ip.is_link_local())
}

#[cfg(test)]
mod network_tests {
    use super::allowed_peer;
    #[test]
    fn restricts_dashboard_to_local_network() {
        for ip in ["127.0.0.1", "192.168.1.9", "10.0.0.1", "172.16.0.1", "169.254.1.1"] {
            assert!(allowed_peer(ip.parse().unwrap()));
        }
        for ip in ["8.8.8.8", "172.32.0.1", "0.0.0.0"] {
            assert!(!allowed_peer(ip.parse().unwrap()));
        }
    }
}

pub fn run(shared: Shared, path: PathBuf) -> std::io::Result<()> {
    let listener = TcpListener::bind("0.0.0.0:8766")?;
    listener.set_nonblocking(true)?;
    while !crate::STOP.load(std::sync::atomic::Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                let shared = shared.clone();
                let path = path.clone();
                std::thread::spawn(move || { let _ = serve(stream, &shared, &path); });
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => return Err(e),
        }
    }
    Ok(())
}
