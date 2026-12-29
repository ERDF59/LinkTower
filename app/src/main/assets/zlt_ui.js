/* ZLT X300 GT telemetry cards, device artwork, native controls,
 * and cross-device Soft-OS × Material 3 UI widgets. */
(function(){
  'use strict';

  function clamp(v,min,max){return Math.max(min,Math.min(max,v));}
  function pct(v,min,max){return clamp((v-min)/(max-min)*100,0,100);}
  function toNum(v){
    if(v===null||v===undefined||v==='')return null;
    const s=String(v).trim();
    if(!s||s==='--')return null;
    const m=/^-?\d+(?:\.\d+)?/.exec(s);
    if(!m)return null;
    const n=Number(m[0]);
    return Number.isFinite(n)?n:null;
  }
  function round1(v){return Math.round(v*10)/10;}
  function fmtGb(gb){
    if(!Number.isFinite(gb)||gb<0)return '--';
    return gb>=100?gb.toFixed(1)+' GB':gb>=10?gb.toFixed(2)+' GB':gb>=1?gb.toFixed(2)+' GB':(gb*1024).toFixed(0)+' MB';
  }
  function maskId(val){
    const s=String(val??'').trim();
    if(!s||s==='--')return '--';
    if(s.length<=8)return s;
    return s.slice(0,4)+'••••'+s.slice(-4);
  }

  function computeSignalScore(rsrp,sinr){
    const r=toNum(rsrp),s=toNum(sinr);
    if(r===null&&s===null){
      return {score:null,scoreText:'--',litSegments:0,gradeText:'等待数据',gradeTone:'indigo'};
    }
    let sc;
    if(r!==null&&s!==null)sc=round1(pct(r,-140,-80)/20+pct(s,-10,30)/20);
    else if(r!==null)sc=round1(pct(r,-140,-80)/10);
    else sc=round1(pct(s,-10,30)/10);
    sc=clamp(sc,0,10);
    let gradeText='信号很差',gradeTone='bad';
    if(sc>=8.5){gradeText='信号优秀';gradeTone='good';}
    else if(sc>=7.0){gradeText='信号良好';gradeTone='indigo';}
    else if(sc>=5.0){gradeText='信号一般';gradeTone='warn';}
    else if(sc>=3.0){gradeText='信号偏弱';gradeTone='warn';}
    return {
      score:sc,
      scoreText:sc.toFixed(1),
      litSegments:Math.round(sc),
      gradeText,
      gradeTone,
    };
  }

  function parseTrafficGb(data,fallbackText){
    const zltMb=toNum(data?.zltTraffic?.totalMb);
    if(zltMb!==null&&zltMb>=0)return zltMb/1024;
    const monthBytes=toNum(data?.monthTotalBytes);
    if(monthBytes!==null&&monthBytes>=0)return monthBytes/1073741824;
    const raw=String(fallbackText??'').trim();
    const m=/(\d+(?:\.\d+)?)\s*(TB|GB|MB|KB|B)\b/i.exec(raw);
    if(!m)return null;
    const val=Number(m[1]),unit=m[2].toUpperCase();
    if(!Number.isFinite(val)||val<0)return null;
    if(unit==='TB')return val*1024;
    if(unit==='GB')return val;
    if(unit==='MB')return val/1024;
    if(unit==='KB')return val/1048576;
    return val/1073741824;
  }

  function computeQuotaState(usedGb,cfg){
    const gb=toNum(cfg?.gb)??0;
    const warn=clamp(Math.round(toNum(cfg?.warn)??80),1,100);
    const used=toNum(usedGb);
    if(!(gb>0)){
      return {
        configured:false,
        pct:0,
        barPct:0,
        status:'idle',
        titleText:used!==null?'本月已用 '+fmtGb(used):'本月流量',
        pctText:'点击设置预警',
        tipText:'设置每月流量上限后，可显示进度条与超额提醒。',
      };
    }
    const rawPct=used!==null?used/gb*100:0;
    const barPct=used!==null&&used>0?clamp(rawPct,1.2,100):0;
    const pctText=rawPct.toFixed(rawPct<10?1:0)+'%';
    if(rawPct>=100){
      return {
        configured:true,pct:rawPct,barPct:100,status:'over',
        titleText:'本月 '+fmtGb(used)+' / '+gb+' GB',
        pctText,
        tipText:'已超出额度 '+fmtGb(used-gb)+'，建议控制大流量应用。',
      };
    }
    if(rawPct>=warn){
      return {
        configured:true,pct:rawPct,barPct,status:'warn',
        titleText:'本月 '+fmtGb(used)+' / '+gb+' GB',
        pctText,
        tipText:'已达到 '+pctText+'，剩余约 '+fmtGb(Math.max(0,gb-(used||0)))+'。',
      };
    }
    return {
      configured:true,pct:rawPct,barPct,status:'normal',
      titleText:'本月 '+(used!==null?fmtGb(used):'--')+' / '+gb+' GB',
      pctText,
      tipText:used!==null?'剩余约 '+fmtGb(Math.max(0,gb-used))+' 可用（阈值 '+warn+'%）。':'等待流量数据更新…',
    };
  }

  function sortNeighborCells(allCells){
    const list=Array.isArray(allCells)?allCells:[];
    return list
      .filter(c=>c&&!c.isServing&&!c.isCarrier)
      .map(c=>{
        const r=toNum(c.rsrp);
        const barPct=r!==null?Math.round(clamp(pct(r,-140,-70),4,100)):4;
        let tone='indigo';
        if(r===null)tone='bad';
        else if(r>=-85)tone='good';
        else if(r>=-100)tone='indigo';
        else if(r>=-112)tone='warn';
        else tone='bad';
        return Object.assign({},c,{rsrpNum:r,barPct,tone});
      })
      .sort((a,b)=>(b.rsrpNum??-999)-(a.rsrpNum??-999));
  }

  const helpers={computeSignalScore,parseTrafficGb,computeQuotaState,sortNeighborCells,maskId,pct,clamp,toNum};
  if(typeof module!=='undefined'&&module.exports)module.exports=helpers;
  if(typeof window!=='undefined')window.__softUiHelpers=helpers;
  if(typeof document==='undefined'||typeof window==='undefined')return;

  const el=id=>document.getElementById(id);
  const send=(action,data)=>sendToScriptable(action,data);
  const haptic=kind=>{try{AndroidBoard?.haptic?.(kind||'tap');}catch(_){}};
  const isZlt=()=>document.body?.dataset?.lanFamily==='zlt';

  // Real ZLT X300 GT transparent 3x retina WebP render.
  const ZLT_X300GT_IMG='data:image/webp;base64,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';
  window.__DEV_IMG__=Object.assign(window.__DEV_IMG__||{},{x300:ZLT_X300GT_IMG});

  function syncDeviceArtwork(){
    const imgs=[el('hcDeviceImg'),el('csThumbImg'),el('hcImg'),...document.querySelectorAll('.hc-img')].filter(Boolean);
    const seen=new Set();
    for(const img of imgs){
      if(seen.has(img))continue;seen.add(img);
      if(isZlt()){
        if(!('zltOrig' in img.dataset))img.dataset.zltOrig=img.getAttribute('src')||'';
        if(!('zltOrigDisplay' in img.dataset))img.dataset.zltOrigDisplay=img.style.display||'';
        if(img.getAttribute('src')!==ZLT_X300GT_IMG)img.setAttribute('src',ZLT_X300GT_IMG);
        img.style.display='';
      }else if('zltOrig' in img.dataset){
        if(img.dataset.zltOrig)img.setAttribute('src',img.dataset.zltOrig);
        else img.removeAttribute('src');
        img.style.display=img.dataset.zltOrigDisplay||'';
        delete img.dataset.zltOrig;
        delete img.dataset.zltOrigDisplay;
      }
    }
  }
  const prevSetDevImg=window._setDevImg;
  window._setDevImg=function(model){
    const out=prevSetDevImg?.apply(this,arguments);
    if(isZlt())syncDeviceArtwork();
    return out;
  };

  // 1. Compact inline score badge inside existing #gaugeCard .card-mini-title (no duplicate card).
  const runtimeCard=el('lanRuntimeCard'),gaugeCard=el('gaugeCard');
  const gaugeTitle=gaugeCard?.querySelector('.card-mini-title');
  let gaugeBadge=el('softGaugeBadge');
  if(gaugeTitle&&!gaugeBadge){
    gaugeBadge=document.createElement('span');
    gaugeBadge.id='softGaugeBadge';
    gaugeBadge.className='soft-grade-badge indigo';
    gaugeBadge.style.cssText='display:none;margin-left:auto';
    gaugeTitle.appendChild(gaugeBadge);
  }
  function renderGaugeBadge(data){
    if(!gaugeBadge)return;
    const res=computeSignalScore(data?.rsrp,data?.sinr);
    if(res.score===null){gaugeBadge.style.display='none';return;}
    gaugeBadge.style.display='inline-flex';
    gaugeBadge.textContent=res.scoreText+' · '+res.gradeText;
    gaugeBadge.className='soft-grade-badge '+res.gradeTone;
  }

  // 2. ZLT 5G RF Engineering Telemetry Card on Overview.
  const rfCard=document.createElement('div');
  rfCard.id='zltRfCard';
  rfCard.className='card zlt-rf-card';
  rfCard.style.display='none';
  rfCard.innerHTML=
    '<div class="zlt-rf-head">'+
      '<span class="zlt-rf-title">5G 射频工程参数</span>'+
      '<span id="zltRfTag" class="zlt-rf-pill">NR</span>'+
    '</div>'+
    '<div class="zlt-rf-grid">'+
      '<div><span>MIMO 层数</span><strong id="zltRank">--</strong></div>'+
      '<div><span>CQI</span><strong id="zltCqi">--</strong></div>'+
      '<div><span>MCS 下/上</span><strong id="zltMcs">--</strong></div>'+
      '<div><span>最高调制</span><strong id="zltQam">--</strong></div>'+
      '<div><span>BLER</span><strong id="zltBler">--</strong></div>'+
      '<div><span>闪存占用</span><strong id="zltFlash">--</strong></div>'+
    '</div>'+
    '<div id="zltRfFoot" class="zlt-rf-foot">gNB -- · TAC -- · APN --</div>';
  if(runtimeCard?.parentNode)runtimeCard.insertAdjacentElement('afterend',rfCard);
  else if(gaugeCard?.parentNode)gaugeCard.parentNode.insertBefore(rfCard,gaugeCard);

  function fmtVal(v,suffix){
    const s=String(v??'').trim();
    return s&&s!=='--'?s+(suffix||''):'--';
  }
  function renderRfCard(data){
    const m=data?.zltMeta;if(!m)return;
    const rank=fmtVal(m.rank);
    el('zltRank').textContent=rank!=='--'?'Rank '+rank:'--';
    el('zltCqi').textContent=fmtVal(m.cqi);
    const dl=fmtVal(m.dlMcs),ul=fmtVal(m.ulMcs);
    el('zltMcs').textContent=dl==='--'&&ul==='--'?'--':dl+' / '+ul;
    const shortQam=v=>String(v||'').trim().replace(/QAM/gi,'Q')||'--';
    const qDl=shortQam(m.maxDlQam),qUl=shortQam(m.maxUlQam);
    el('zltQam').textContent=(qDl==='--'&&qUl==='--')?'--':qDl+' / '+qUl;
    el('zltBler').textContent=m.bler!==undefined&&m.bler!==null&&m.bler!==''&&m.bler!=='--'?m.bler+'%':'--';
    el('zltFlash').textContent=fmtVal(m.flashUsedPct||data.flashUsedPct);
    const isNr=/5G|NR/i.test(String(data.rawMode||data.mode||''));
    el('zltRfTag').textContent=data.rawMode&&data.rawMode!=='--'?data.rawMode:(isNr?'5G NR':'LTE');
    el('zltRfFoot').textContent=(isNr?'gNB ':'eNB ')+fmtVal(m.enodebId)+' · TAC '+fmtVal(m.tac)+' · APN '+fmtVal(m.apn);
  }

  // 3. Monthly Traffic Quota Bar & Local Alert Modal inside #trafficCard.
  const QUOTA_KEY='cpe_soft_quota_v1';
  let quotaOverNotified=false,lastUsedGb=null;
  function loadQuotaCfg(){
    try{
      const o=JSON.parse(localStorage.getItem(QUOTA_KEY)||'{}')||{};
      return {gb:Number(o.gb)||0,warn:clamp(Math.round(Number(o.warn)||80),1,100)};
    }catch(_){return {gb:0,warn:80};}
  }
  function saveQuotaCfg(cfg){
    try{localStorage.setItem(QUOTA_KEY,JSON.stringify(cfg));}catch(_){}
  }
  const quotaWrap=document.createElement('div');
  quotaWrap.id='softQuotaWrap';
  quotaWrap.className='soft-quota-wrap';
  quotaWrap.setAttribute('role','button');
  quotaWrap.setAttribute('tabindex','0');
  quotaWrap.innerHTML=
    '<div class="soft-flow-head"><span id="softQuotaTxt">本月流量</span><strong id="softQuotaPct">点击设置预警</strong></div>'+
    '<div class="soft-flow-bar"><i id="softQuotaFill"></i></div>'+
    '<div id="softQuotaTip" class="soft-flow-tip">设置每月流量上限后，可显示进度条与超额提醒。</div>';
  const trafficCard=el('trafficCard');
  if(trafficCard)trafficCard.appendChild(quotaWrap);

  const quotaModal=document.createElement('div');
  quotaModal.id='softQuotaModal';
  quotaModal.className='lock-modal-overlay';
  quotaModal.setAttribute('role','dialog');
  quotaModal.setAttribute('aria-modal','true');
  quotaModal.innerHTML=
    '<div class="lock-modal-container soft-quota-card">'+
      '<div class="air6-modal-head"><strong>流量预警设置</strong><button id="softQuotaClose" type="button" aria-label="关闭">×</button></div>'+
      '<p class="air6-hint" style="margin:0 0 6px">仅保存在本机，不会修改路由器配置。超过阈值进度条转黄，超额转红并提示一次。</p>'+
      '<label>每月上限（GB，0 表示不限制）<input id="softQuotaGb" type="number" inputmode="decimal" min="0" step="1" placeholder="例如 300"></label>'+
      '<label>预警阈值（%）<input id="softQuotaWarn" type="number" inputmode="numeric" min="1" max="100" step="5" value="80"></label>'+
      '<div class="soft-quota-actions"><button id="softQuotaCancel" type="button">取消</button><button id="softQuotaSave" type="button" class="primary">保存</button></div>'+
    '</div>';
  document.body.appendChild(quotaModal);

  function closeQuotaModal(){quotaModal.classList.remove('active');if(typeof _mDel==='function')_mDel('softQuotaModal');}
  function openQuotaModal(){
    const cfg=loadQuotaCfg();
    el('softQuotaGb').value=cfg.gb>0?String(cfg.gb):'';
    el('softQuotaWarn').value=String(cfg.warn);
    quotaModal.classList.add('active');
    if(typeof _mAdd==='function')_mAdd('softQuotaModal');
  }
  quotaWrap.onclick=openQuotaModal;
  quotaWrap.onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();openQuotaModal();}};
  el('softQuotaClose').onclick=closeQuotaModal;
  el('softQuotaCancel').onclick=closeQuotaModal;
  quotaModal.onclick=e=>{if(e.target===quotaModal)closeQuotaModal();};
  el('softQuotaSave').onclick=()=>{
    const gb=Number(el('softQuotaGb').value||0);
    const warn=Number(el('softQuotaWarn').value||80);
    if(!Number.isFinite(gb)||gb<0){if(typeof showUpdateToast==='function')showUpdateToast('上限需要是 0 或正数','warning');return;}
    if(!Number.isFinite(warn)||warn<1||warn>100){if(typeof showUpdateToast==='function')showUpdateToast('阈值请填写 1–100','warning');return;}
    saveQuotaCfg({gb,warn:Math.round(warn)});
    quotaOverNotified=false;
    haptic('confirm');
    closeQuotaModal();
    renderQuota(lastUsedGb);
    if(typeof showUpdateToast==='function')showUpdateToast(gb>0?'已设置 '+gb+' GB 月流量预警':'已取消月流量预警','success');
  };

  function renderQuota(usedGb){
    if(usedGb!==null&&usedGb!==undefined)lastUsedGb=usedGb;
    const state=computeQuotaState(lastUsedGb,loadQuotaCfg());
    el('softQuotaTxt').textContent=state.titleText;
    el('softQuotaPct').textContent=state.pctText;
    const fill=el('softQuotaFill');
    fill.style.width=state.barPct+'%';
    fill.className=state.status==='over'?'over':state.status==='warn'?'warn':'';
    const tip=el('softQuotaTip');
    tip.textContent=state.tipText;
    tip.className='soft-flow-tip'+(state.status==='over'?' over':state.status==='warn'?' warn':'');
    if(state.status==='over'&&!quotaOverNotified){
      quotaOverNotified=true;
      if(typeof showUpdateToast==='function')showUpdateToast('本月流量已超出设定额度','warning');
    }
  }
  renderQuota(null);

  // 4. Compact 4-Column Neighbor Cell Rank Card inside #page-neighbor.
  const nbRankCard=document.createElement('div');
  nbRankCard.id='softNbRankCard';
  nbRankCard.className='card soft-nb-card';
  nbRankCard.style.display='none';
  nbRankCard.innerHTML=
    '<div class="soft-nb-head"><strong>邻区强度排行</strong><span id="softNbMeta">--</span></div>'+
    '<div class="soft-nb-cols"><span>频段</span><span>PCI</span><span>信号条</span><span>RSRP</span></div>'+
    '<div id="softNbRows"></div>';
  const nbList=el('neighborListContainer');
  if(nbList?.parentNode)nbList.parentNode.insertBefore(nbRankCard,nbList);

  function renderNeighborRank(cells){
    const sorted=sortNeighborCells(cells);
    const box=el('softNbRows');
    if(!box)return;
    if(!sorted.length){nbRankCard.style.display='none';return;}
    nbRankCard.style.display='';
    el('softNbMeta').textContent=sorted.length+' 个邻区 · 按 RSRP 排序';
    box.textContent='';
    for(const c of sorted){
      const row=document.createElement('div');
      row.className='soft-nb-row';
      const band=document.createElement('span');
      band.className='soft-nb-band';
      band.textContent=String(c.band&&c.band!=='--'?c.band:(c.rat==='nr'?'NR':'LTE'));
      const pci=document.createElement('span');
      pci.className='soft-nb-pci';
      pci.textContent=c.pci!==undefined&&c.pci!==''?String(c.pci):'--';
      const barWrap=document.createElement('div');
      barWrap.className='soft-nb-bar';
      const bar=document.createElement('i');
      bar.className=c.tone;
      bar.style.width=c.barPct+'%';
      barWrap.appendChild(bar);
      const rsrp=document.createElement('span');
      rsrp.className='soft-nb-rsrp';
      rsrp.textContent=c.rsrpNum!==null?c.rsrpNum+' dBm':'--';
      row.appendChild(band);row.appendChild(pci);row.appendChild(barWrap);row.appendChild(rsrp);
      box.appendChild(row);
    }
  }

  // 5. AT Command Grouped Preset Picker inside #atModal.
  const AT_PRESETS=[
    {g:'模组信息',items:[['ATI','模组型号'],['AT+CGMI','厂商'],['AT+CGMM','模块名'],['AT+CGMR','固件版本'],['AT+CGSN','IMEI']]},
    {g:'网络注册',items:[['AT+COPS?','当前运营商'],['AT+CREG?','2G/3G 注册'],['AT+CEREG?','4G 注册'],['AT+C5GREG?','5G 注册'],['AT+CGATT?','附着状态'],['AT+CGACT?','PDP 状态']]},
    {g:'信号与小区',items:[['AT+CSQ','信号强度'],['AT+CESQ','信号质量'],['AT+ECELL','服务小区']]},
    {g:'SIM 与状态',items:[['AT+CPIN?','SIM 卡状态'],['AT+CGDCONT?','APN 配置'],['AT+CFUN?','功能模式'],['AT+CEER','最近错误原因']]},
  ];
  const atQuickRow=document.querySelector('[data-page-node-id="atQuickRow0"]');
  const atInput=el('atInput');
  if(atQuickRow&&atInput&&!el('softAtPresetBtn')){
    const toggle=document.createElement('button');
    toggle.id='softAtPresetBtn';
    toggle.type='button';
    toggle.className='soft-at-preset-btn';
    toggle.textContent='常用预设 ▾';
    atQuickRow.appendChild(toggle);
    const panelBox=document.createElement('div');
    panelBox.id='softAtPresetPanel';
    panelBox.className='soft-at-preset-panel';
    panelBox.style.display='none';
    for(const grp of AT_PRESETS){
      const title=document.createElement('div');title.className='soft-at-group';title.textContent=grp.g;
      panelBox.appendChild(title);
      const list=document.createElement('div');list.className='soft-at-list';
      for(const [cmd,label] of grp.items){
        const btn=document.createElement('button');btn.type='button';btn.className='soft-at-item';
        const code=document.createElement('code');code.textContent=cmd;
        const desc=document.createElement('span');desc.textContent=label;
        btn.appendChild(code);btn.appendChild(desc);
        btn.onclick=()=>{
          atInput.value=cmd;
          haptic('tick');
          panelBox.style.display='none';
          toggle.textContent='常用预设 ▾';
          if(typeof showUpdateToast==='function')showUpdateToast('已填入 '+cmd+'，点发送执行','success');
        };
        list.appendChild(btn);
      }
      panelBox.appendChild(list);
    }
    atQuickRow.insertAdjacentElement('afterend',panelBox);
    toggle.onclick=()=>{
      const open=panelBox.style.display==='none';
      panelBox.style.display=open?'block':'none';
      toggle.textContent=open?'收起预设 ▴':'常用预设 ▾';
      haptic('tick');
    };
  }

  // 6. Header Quick Manual Refresh Button next to #arPill.
  const arPill=el('arPill'),chipParent=arPill?.parentNode||el('hcBandChip')?.parentNode;
  if(chipParent&&!el('softRefreshBtn')){
    const rbtn=document.createElement('button');
    rbtn.id='softRefreshBtn';
    rbtn.type='button';
    rbtn.className='soft-refresh-btn';
    rbtn.setAttribute('aria-label','立即刷新');
    rbtn.innerHTML='<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M21 12a9 9 0 1 1-2.64-6.36"></path><path d="M21 3v6h-6"></path></svg>';
    rbtn.onclick=event=>{
      event?.stopPropagation?.();
      haptic('tick');
      rbtn.classList.remove('spinning');
      void rbtn.offsetWidth;
      rbtn.classList.add('spinning');
      setTimeout(()=>rbtn.classList.remove('spinning'),560);
      try{send('refresh');}catch(_){}
      try{window.lanGlobalRefresh?.();}catch(_){}
    };
    if(arPill?.nextSibling)chipParent.insertBefore(rbtn,arPill.nextSibling);
    else chipParent.appendChild(rbtn);
  }

  // 7. Tag Wi-Fi cards inside #air6WifiNetworks with 2.4G / 5G / 6G visual badges.
  const prevWifiData=window.air6WifiData;
  window.air6WifiData=function(){
    const out=prevWifiData?.apply(this,arguments);
    const box=el('air6WifiNetworks');
    box?.querySelectorAll('.air6-card').forEach(card=>{
      const t=(card.querySelector('p')?.textContent||'').toUpperCase();
      if(/\b6\s*G|6G/.test(t))card.dataset.wifiBand='6g';
      else if(/\b5\s*G|5G/.test(t))card.dataset.wifiBand='5g';
      else if(/2\.4/.test(t))card.dataset.wifiBand='24g';
    });
    return out;
  };

  // ZLT-exclusive settings rows: Scheduled Restart (cmd 263), Antenna Mode (cmd 363), Cell Scan.
  const advList=el('advSectionList');
  const zltRows=[];
  function makeZltRow(id,iconCls,svgPath,title,sub,onClick){
    const row=document.createElement('div');
    row.id=id;row.className='ios-row clickable zlt-only-row';row.style.display='none';
    row.innerHTML='<div class="row-left"><div class="row-icon '+iconCls+'"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="'+svgPath+'"></path></svg></div><div class="row-title"><span class="row-main-title">'+title+'</span><span class="row-sub-title">'+sub+'</span></div></div><div class="row-right"><span id="'+id+'_status" class="zlt-row-status">点击查看</span><svg class="chevron" viewBox="0 0 24 24"><path d="M8.59 16.59L13.17 12 8.59 7.41 10 6l6 6-6 6-1.41-1.41z"></path></svg></div>';
    row.onclick=onClick;
    if(advList)advList.insertBefore(row,el('cardStyleRow')||null);
    zltRows.push(row);
    return row;
  }

  // Overlay sheet dedicated to ZLT native controls (restart, antenna, cell scan).
  const zltModal=document.createElement('div');
  zltModal.id='zltModal';zltModal.className='lock-modal-overlay';
  zltModal.setAttribute('role','dialog');zltModal.setAttribute('aria-modal','true');
  zltModal.innerHTML=
    '<div class="lock-modal-container zlt-modal-card">'+
      '<div class="air6-modal-head"><strong id="zltModalTitle">ZLT 设置</strong><button id="zltModalClose" type="button" aria-label="关闭">×</button></div>'+
      '<div class="lock-modal-content air6-modal-content">'+
        '<section id="zltSecEsim" style="display:none">'+
          '<p id="zltEsimInfo" class="air6-hint">正在读取 SIM / eSIM 状态…</p>'+
          '<div class="zlt-esim-box">'+
            '<div class="zlt-esim-head"><strong>双卡槽切换</strong></div>'+
            '<label>当前卡槽<select id="zltSimSlot"><option value="0">实体 SIM 卡</option><option value="1">eSIM</option></select></label>'+
            '<label class="zlt-check-row"><span>智能自动切卡</span><input id="zltSimAuto" type="checkbox"></label>'+
            '<button id="zltSimSave" type="button" class="air6-primary zlt-full-btn">应用卡槽设置</button>'+
          '</div>'+
          '<div class="zlt-esim-box">'+
            '<div class="zlt-esim-head"><strong>eSIM 状态</strong><span id="zltEsimBadge" class="soft-grade-badge indigo">--</span></div>'+
            '<div class="zlt-esim-kv"><span>EID</span><code id="zltEsimEid">--</code></div>'+
            '<div class="zlt-esim-kv"><span>ICCID</span><code id="zltEsimIccid">--</code></div>'+
            '<div class="zlt-esim-mini-actions">'+
              '<button id="zltEsimReveal" type="button">显示完整卡号</button>'+
              '<button id="zltEsimCopyEid" type="button">复制 EID</button>'+
            '</div>'+
          '</div>'+
          '<div class="zlt-esim-box">'+
            '<div class="zlt-esim-head"><strong>eSIM 配置列表</strong><span id="zltEsimCount" class="zlt-row-status">0 个</span></div>'+
            '<div id="zltEsimProfiles"><p class="air6-hint" style="margin:0">暂无 eSIM 配置</p></div>'+
          '</div>'+
          '<div class="zlt-esim-box">'+
            '<div class="zlt-esim-head"><strong>下卡 / 激活 / 重置</strong></div>'+
            '<label>SM-DP+ / eSIM 服务器地址<input id="zltEsimUrl" type="url" placeholder="https://..." autocomplete="off" spellcheck="false"></label>'+
            '<div class="zlt-esim-btn-row">'+
              '<button id="zltEsimUrlSave" type="button">保存地址</button>'+
              '<button id="zltEsimDownload" type="button" class="air6-primary">下载 / 激活</button>'+
            '</div>'+
            '<button id="zltEsimReset" type="button" class="zlt-danger-btn">重置 eSIM（需二次确认）</button>'+
          '</div>'+
        '</section>'+
        '<section id="zltSecRestart" style="display:none">'+
          '<p id="zltRestartInfo" class="air6-hint">正在读取定时重启配置…</p>'+
          '<label class="zlt-check-row"><span>启用定时重启</span><input id="zltRestartEn" type="checkbox"></label>'+
          '<label>重启模式<select id="zltRestartMode"><option value="0">定时重启</option><option value="1">空闲时段重启</option><option value="2">运行时长周期重启</option></select></label>'+
          '<div id="zltRestartTimeWrap"><label>重启时间<input id="zltRestartTime" type="time" value="08:00"></label></div>'+
          '<div id="zltRestartIdleWrap" style="display:none"><label>空闲开始<input id="zltIdleStart" type="time" value="02:00"></label><label>空闲结束<input id="zltIdleEnd" type="time" value="05:00"></label></div>'+
          '<div id="zltRestartHoursWrap" style="display:none"><label>运行阈值（小时）<input id="zltPeriodicHours" type="number" min="1" max="9999" value="72"></label></div>'+
          '<div id="zltRestartWeekWrap" class="zlt-week-wrap"><span>重复星期</span><div id="zltWeekChips" class="air6-chips"></div></div>'+
          '<button id="zltRestartSave" type="button" class="air6-primary zlt-full-btn">保存定时重启</button>'+
        '</section>'+
        '<section id="zltSecAntenna" style="display:none">'+
          '<p id="zltAntennaInfo" class="air6-hint">正在读取天线状态…</p>'+
          '<label>天线模式<select id="zltAntennaMode"><option value="0">自动（默认）</option><option value="1">前向</option><option value="2">后向</option><option value="3">前向 + 后向</option><option value="4">全向</option><option value="8">内置天线</option><option value="10">外置天线</option></select></label>'+
          '<button id="zltAntennaSave" type="button" class="air6-primary zlt-full-btn">应用天线模式</button>'+
        '</section>'+
        '<section id="zltSecScan" style="display:none">'+
          '<p id="zltScanInfo" class="air6-hint">小区扫描期间可能短暂断网，点击下方按钮开始。</p>'+
          '<button id="zltScanStart" type="button" class="air6-primary zlt-full-btn">开始扫描周边小区</button>'+
          '<div id="zltScanResults" class="zlt-scan-results"></div>'+
        '</section>'+
        '<p id="zltModalMsg" class="air6-hint" role="status"></p>'+
      '</div>'+
      '<div class="air6-modal-foot"><button id="zltModalCancel" type="button">关闭</button></div>'+
    '</div>';
  document.body.appendChild(zltModal);

  const DAYS=[['1','一'],['2','二'],['3','三'],['4','四'],['5','五'],['6','六'],['0','日']];
  let selectedDays=new Set(['3']),zltBusy=false,esimReveal=false,lastEsim=null;
  function renderWeekChips(){
    const box=el('zltWeekChips');box.textContent='';
    for(const [val,label] of DAYS){
      const b=document.createElement('button');b.type='button';b.textContent='周'+label;
      b.classList.toggle('selected',selectedDays.has(val));
      b.onclick=()=>{if(selectedDays.has(val))selectedDays.delete(val);else selectedDays.add(val);renderWeekChips();};
      box.appendChild(b);
    }
  }
  renderWeekChips();
  function syncRestartFields(){
    const on=el('zltRestartEn').checked,mode=el('zltRestartMode').value;
    el('zltRestartMode').parentElement.style.display=on?'':'none';
    el('zltRestartTimeWrap').style.display=on&&mode==='0'?'':'none';
    el('zltRestartIdleWrap').style.display=on&&mode!=='0'?'':'none';
    el('zltRestartHoursWrap').style.display=on&&mode==='2'?'':'none';
    el('zltRestartWeekWrap').style.display=on&&mode!=='2'?'':'none';
  }
  el('zltRestartEn').onchange=syncRestartFields;
  el('zltRestartMode').onchange=syncRestartFields;

  function renderEsimState(esim){
    lastEsim=esim||null;
    if(!esim)return;
    const isDualSim=String(esim.cardMode)==='1';
    const sel=el('zltSimSlot');
    if(sel){
      sel.options[0].textContent=isDualSim?'SIM 1':'实体 SIM 卡';
      sel.options[1].textContent=isDualSim?'SIM 2':'eSIM';
      sel.value=String(esim.cardType||'0');
    }
    el('zltSimAuto').checked=!!esim.autoSwitch;
    const stMap={'0':['未写入','warn'],'1':['已激活','good'],'2':['未激活','indigo']};
    const [stLabel,stTone]=stMap[String(esim.status)]||['未知','indigo'];
    const badge=el('zltEsimBadge');
    badge.textContent=stLabel;
    badge.className='soft-grade-badge '+stTone;
    el('zltEsimEid').textContent=esim.eid?(esimReveal?esim.eid:maskId(esim.eid)):'--';
    el('zltEsimIccid').textContent=esim.iccid?(esimReveal?esim.iccid:maskId(esim.iccid)):'--';
    el('zltEsimReveal').textContent=esimReveal?'隐藏卡号':'显示完整卡号';
    if(esim.esimUrl&&document.activeElement!==el('zltEsimUrl'))el('zltEsimUrl').value=esim.esimUrl;
    const rowSt=el('zltRowEsim_status');
    if(rowSt)rowSt.textContent=(String(esim.cardType)==='1'?(isDualSim?'SIM 2':'eSIM'):(isDualSim?'SIM 1':'实体 SIM'))+' · '+stLabel;
    const list=Array.isArray(esim.profiles)?esim.profiles:[];
    el('zltEsimCount').textContent=list.length+' 个';
    const box=el('zltEsimProfiles');box.textContent='';
    if(!list.length){
      const empty=document.createElement('p');empty.className='air6-hint';empty.style.margin='0';empty.textContent='未检测到 eSIM Profile';box.appendChild(empty);
      return;
    }
    const typeMap={'0':'测试卡','1':'种子卡','2':'业务卡'};
    for(const p of list){
      const item=document.createElement('div');item.className='zlt-esim-profile';
      const head=document.createElement('div');head.className='zlt-esim-profile-head';
      const name=document.createElement('span');name.textContent=(typeMap[String(p.type)]||'配置')+(p.apn?' · '+p.apn:'');
      const pBadge=document.createElement('span');
      const activeP=String(p.state)==='1';
      pBadge.className='soft-grade-badge '+(activeP?'good':'indigo');
      pBadge.textContent=activeP?'已启用':'未启用';
      head.appendChild(name);head.appendChild(pBadge);item.appendChild(head);
      const meta=document.createElement('div');meta.className='zlt-esim-profile-meta';
      meta.textContent='ICCID: '+(esimReveal?(p.ICCID||'--'):maskId(p.ICCID||'--'));
      item.appendChild(meta);
      const btn=document.createElement('button');btn.type='button';btn.className='air6-primary zlt-full-btn';
      btn.style.marginTop='8px';btn.style.minHeight='36px';btn.style.padding='6px 10px';btn.style.fontSize='12.5px';
      btn.textContent=activeP?'当前已启用':String(p.type)==='1'?'种子卡（不可切换）':'启用此配置';
      btn.disabled=zltBusy||activeP||String(p.type)==='1'||!p.ICCID;
      btn.onclick=()=>{
        if(zltBusy||!p.ICCID)return;
        if(!window.confirm('确认切换到此 eSIM 配置？网络将短暂断开。'))return;
        setZltBusy(true);el('zltModalMsg').textContent='正在切换 eSIM 配置…';
        send('air6ExtraSave',{kind:'esim_switch',iccid:String(p.ICCID),requestId:'zlt-esim'});
      };
      item.appendChild(btn);
      box.appendChild(item);
    }
  }

  function setZltBusy(v){zltBusy=v;zltModal.querySelectorAll('button,input,select').forEach(n=>{if(!['zltModalClose','zltModalCancel','zltEsimReveal','zltEsimCopyEid'].includes(n.id))n.disabled=v;});}
  function closeZltModal(){zltModal.classList.remove('active');esimReveal=false;setZltBusy(false);if(typeof _mDel==='function')_mDel('zltModal');}
  window.closeZltModal=closeZltModal;
  function openZltModal(sec){
    if(!isZlt())return;
    el('zltModalTitle').textContent={esim:'SIM / eSIM 管理',restart:'定时重启',antenna:'天线模式',scan:'周边小区扫描'}[sec]||'ZLT 设置';
    for(const [k,id] of [['esim','zltSecEsim'],['restart','zltSecRestart'],['antenna','zltSecAntenna'],['scan','zltSecScan']])el(id).style.display=k===sec?'block':'none';
    el('zltModalMsg').textContent=sec==='scan'?'':'正在读取…';
    zltModal.classList.add('active');if(typeof _mAdd==='function')_mAdd('zltModal');
    if(sec==='esim'){setZltBusy(true);send('air6ExtraRead',{kind:'esim',requestId:'zlt-esim'});}
    else if(sec==='restart'){setZltBusy(true);send('air6ExtraRead',{kind:'restart',requestId:'zlt-restart'});}
    else if(sec==='antenna'){setZltBusy(true);send('air6AdvancedRead',{kind:'antenna',requestId:'zlt-antenna'});}
  }
  el('zltModalClose').onclick=closeZltModal;
  el('zltModalCancel').onclick=closeZltModal;
  zltModal.onclick=e=>{if(e.target===zltModal)closeZltModal();};

  el('zltEsimReveal').onclick=()=>{esimReveal=!esimReveal;if(lastEsim)renderEsimState(lastEsim);};
  el('zltEsimCopyEid').onclick=()=>{
    const eid=lastEsim?.eid||'';
    if(!eid){if(typeof showUpdateToast==='function')showUpdateToast('暂无可复制的 EID','warning');return;}
    try{navigator.clipboard?.writeText(eid);}catch(_){}
    haptic('tick');
    if(typeof showUpdateToast==='function')showUpdateToast('已复制 EID','success');
  };
  el('zltSimSave').onclick=()=>{
    if(zltBusy)return;
    if(!window.confirm('切换 SIM 卡槽会导致网络中断并重新注册，确认继续？'))return;
    setZltBusy(true);el('zltModalMsg').textContent='正在提交卡槽切换…';
    send('air6ExtraSave',{kind:'sim_switch',cardType:el('zltSimSlot').value,autoSwitch:el('zltSimAuto').checked,requestId:'zlt-esim'});
  };
  el('zltEsimUrlSave').onclick=()=>{
    if(zltBusy)return;
    const url=String(el('zltEsimUrl').value||'').trim();
    if(!url){if(typeof showUpdateToast==='function')showUpdateToast('请填写 eSIM 服务器地址','warning');return;}
    if(!window.confirm('确认保存 SM-DP+ / eSIM 服务器地址？'))return;
    setZltBusy(true);el('zltModalMsg').textContent='正在保存地址…';
    send('air6ExtraSave',{kind:'esim_url',esimUrl:url,requestId:'zlt-esim'});
  };
  el('zltEsimDownload').onclick=()=>{
    if(zltBusy)return;
    if(!window.confirm('确认向 eSIM 服务器发起下载与激活请求？'))return;
    setZltBusy(true);el('zltModalMsg').textContent='正在下载并激活 eSIM，请勿断电…';
    send('air6ExtraSave',{kind:'esim_download',requestId:'zlt-esim'});
  };
  el('zltEsimReset').onclick=()=>{
    if(zltBusy)return;
    if(!window.confirm('警告：重置 eSIM 可能清除当前未启用的配置，确定继续？'))return;
    if(!window.confirm('请再次确认：是否立即向设备发送 eSIM 重置指令？'))return;
    setZltBusy(true);el('zltModalMsg').textContent='正在重置 eSIM…';
    send('air6ExtraSave',{kind:'esim_reset',requestId:'zlt-esim'});
  };

  el('zltRestartSave').onclick=()=>{
    if(zltBusy)return;
    if(!window.confirm('确认保存定时重启配置？'))return;
    const on=el('zltRestartEn').checked,mode=el('zltRestartMode').value;
    const payload={timrRestartSwitch:on?'1':'0',restartMode:mode};
    if(on){
      if(mode==='0'){
        const [hh,mm]=(el('zltRestartTime').value||'08:00').split(':');
        payload.restartHour=hh||'08';payload.restartMinute=mm||'00';payload.restartSecond='00';
        payload.restartWeek=[...selectedDays].join(',');payload.busyStDetectSw='0';
      }else if(mode==='1'){
        payload.idleStartTime=el('zltIdleStart').value||'02:00';payload.idleEndTime=el('zltIdleEnd').value||'05:00';
        payload.restartWeek=[...selectedDays].join(',');
      }else{
        payload.idleStartTime=el('zltIdleStart').value||'02:00';payload.idleEndTime=el('zltIdleEnd').value||'05:00';
        payload.periodicRebootHours=el('zltPeriodicHours').value||'72';
      }
    }
    setZltBusy(true);el('zltModalMsg').textContent='正在保存…';
    send('air6ExtraSave',{kind:'restart',restart:payload,requestId:'zlt-restart'});
  };
  el('zltAntennaSave').onclick=()=>{
    if(zltBusy)return;
    if(!window.confirm('确认切换天线模式？'))return;
    setZltBusy(true);el('zltModalMsg').textContent='正在应用…';
    send('air6AdvancedSave',{kind:'antenna',value:el('zltAntennaMode').value,requestId:'zlt-antenna'});
  };
  el('zltScanStart').onclick=()=>{
    if(zltBusy)return;
    if(!window.confirm('小区扫描期间可能会短暂断网，是否继续？'))return;
    setZltBusy(true);el('zltScanResults').textContent='';el('zltModalMsg').textContent='正在扫描周边 4G / 5G 小区，请稍候…';
    send('zltCellScan',{requestId:'zlt-scan'});
  };

  makeZltRow('zltRowEsim','icon-green','M18 2H8L4 6v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V4a2 2 0 0 0-2-2zM9 9h2v2H9zm4 0h2v2h-2zm-4 4h2v2H9zm4 0h2v2h-2zm-4 4h6v2H9z','SIM / eSIM 管理','双卡切换、eSIM 下卡与配置切换',()=>openZltModal('esim'));
  makeZltRow('zltRowRestart','icon-blue','M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm1 4v6l4 2-1 2-5-3V6z','定时重启','按计划、空闲时段或运行时长自动重启',()=>openZltModal('restart'));
  makeZltRow('zltRowAntenna','icon-purple','M11 14h2v8h-2zM12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM6.3 5.3l1.4 1.4a7.5 7.5 0 0 0 0 10.6l-1.4 1.4a9.5 9.5 0 0 1 0-13.4zm11.4 0a9.5 9.5 0 0 1 0 13.4l-1.4-1.4a7.5 7.5 0 0 0 0-10.6z','天线模式','查看与切换内置/外置及定向天线',()=>openZltModal('antenna'));
  makeZltRow('zltRowScan','icon-teal','M12 3a9 9 0 1 0 9 9h-2a7 7 0 1 1-7-7V3zm0 4a5 5 0 1 0 5 5h-2a3 3 0 1 1-3-3V7zm0 4a1 1 0 1 0 0 2 1 1 0 0 0 0-2z','小区扫描','主动搜索周边 4G / 5G 基站与频点',()=>openZltModal('scan'));

  // Intercept ZLT esim/restart/antenna callbacks without breaking Air6 callbacks.
  const prevExtra=window.air6ExtraData;
  window.air6ExtraData=function(res){
    if(isZlt()&&res?.kind==='esim'){
      setZltBusy(false);
      if(res.esim)renderEsimState(res.esim);
      el('zltEsimInfo').textContent=res.ok?'已同步设备 SIM / eSIM 状态':'读取失败：'+(res.message||'请稍后重试');
      el('zltModalMsg').textContent=res.message||(res.ok?'已读取':'操作失败');
      return;
    }
    if(isZlt()&&res?.kind==='restart'){
      setZltBusy(false);
      const r=res.restart||{};
      if(res.ok&&Object.keys(r).length){
        el('zltRestartEn').checked=String(r.timrRestartSwitch)==='1';
        el('zltRestartMode').value=['0','1','2'].includes(String(r.restartMode))?String(r.restartMode):'0';
        const hh=String(r.restartHour||'08').padStart(2,'0'),mm=String(r.restartMinute||'00').padStart(2,'0');
        el('zltRestartTime').value=hh+':'+mm;
        if(r.idleStartTime)el('zltIdleStart').value=String(r.idleStartTime).padStart(5,'0');
        if(r.idleEndTime)el('zltIdleEnd').value=String(r.idleEndTime).padStart(5,'0');
        if(r.periodicRebootHours)el('zltPeriodicHours').value=String(r.periodicRebootHours);
        selectedDays=new Set(String(r.restartWeek||'').split(',').filter(Boolean));
        renderWeekChips();syncRestartFields();
        const st=el('zltRowRestart_status');if(st)st.textContent=el('zltRestartEn').checked?'已启用':'未启用';
      }
      el('zltRestartInfo').textContent=res.ok?'已同步设备定时重启配置':'读取失败';
      el('zltModalMsg').textContent=res.message||(res.ok?'已读取':'操作失败');
      return;
    }
    return prevExtra?.apply(this,arguments);
  };
  const prevAdv=window.air6AdvancedData;
  window.air6AdvancedData=function(res){
    if(isZlt()&&res?.kind==='antenna'){
      setZltBusy(false);
      const a=res.data||{};
      if(a.antennaMode!==undefined)el('zltAntennaMode').value=String(a.antennaMode);
      el('zltAntennaInfo').textContent='当前模式：'+({0:'自动',1:'前向',2:'后向',3:'前向+后向',4:'全向',8:'内置',10:'外置'}[String(a.antennaMode||'0')]||String(a.antennaMode||'--'));
      const st=el('zltRowAntenna_status');if(st)st.textContent=el('zltAntennaMode').selectedOptions?.[0]?.textContent||'自动';
      el('zltModalMsg').textContent=res.message||(res.ok?'已读取':'操作失败');
      return;
    }
    return prevAdv?.apply(this,arguments);
  };
  window.zltCellScanData=function(res){
    setZltBusy(false);
    const box=el('zltScanResults');box.textContent='';
    if(!res?.ok){el('zltModalMsg').textContent='扫描失败：'+(res?.message||'请稍后重试');return;}
    const cells=Array.isArray(res.cells)?res.cells:[];
    el('zltModalMsg').textContent='扫描完成，共发现 '+cells.length+' 个小区';
    for(const c of cells){
      const card=document.createElement('div');card.className='air6-lock-cell';
      const head=document.createElement('div');head.className='air6-lock-cell-head';
      const title=document.createElement('strong');title.textContent=(c.rat==='nr'?'5G NR':'4G LTE')+' · '+c.band;
      const badge=document.createElement('span');badge.className='air6-cell-quality '+(Number(c.rsrp)>-85?'good':Number(c.rsrp)>-100?'fair':'poor');badge.textContent='PCI '+c.pci;
      head.appendChild(title);head.appendChild(badge);card.appendChild(head);
      const sub=document.createElement('p');sub.className='air6-cell-identity';sub.textContent='频点 '+c.earfcn+' · RSRP '+c.rsrp+' dBm · RSRQ '+c.rsrq+' dB · SINR '+c.sinr+' dB';
      card.appendChild(sub);box.appendChild(card);
    }
  };

  // Enhance ZLT connected device badges with Wi-Fi 7 6G / 5G / 2.4G / Wired pill colors.
  const prevClients=window.air6ClientsData;
  window.air6ClientsData=function(res){
    const out=prevClients?.apply(this,arguments);
    if(isZlt()&&res?.ok){
      const box=el('air6Clients');
      box?.querySelectorAll('.air6-client-head span').forEach(badge=>{
        const t=badge.textContent||'';
        badge.classList.add('zlt-band-pill',t.includes('6G')?'zlt-band-6g':t.includes('5G')?'zlt-band-5g':t.includes('2.4G')?'zlt-band-24g':'zlt-band-eth');
      });
    }
    return out;
  };

  // Hook neighbor page header with quick scan button when ZLT is active.
  const scanBtn=document.createElement('button');
  scanBtn.id='zltNeighborScanBtn';scanBtn.type='button';scanBtn.className='zlt-scan-chip';scanBtn.textContent='扫描小区';scanBtn.style.display='none';
  scanBtn.onclick=()=>openZltModal('scan');
  const neighborCount=el('neighborCount');
  if(neighborCount?.parentNode)neighborCount.parentNode.appendChild(scanBtn);

  // Hook updateData, lanDeviceType & lanHandleBack cleanly.
  const prevUpdate=window.updateData;
  window.updateData=function(data){
    const out=prevUpdate?.apply(this,arguments);
    if(data?.deviceOnline){
      renderGaugeBadge(data);
      const usedGb=parseTrafficGb(data,el('totalTraffic')?.textContent);
      renderQuota(usedGb);
      renderNeighborRank(data.allCells||window.rawAllCellsData);
      if(isZlt()){renderRfCard(data);syncDeviceArtwork();}
    }else if(Array.isArray(data?.allCells)){
      renderNeighborRank(data.allCells);
    }
    return out;
  };
  const prevType=window.lanDeviceType;
  window.lanDeviceType=function(type){
    const out=prevType?.apply(this,arguments);
    const z=isZlt();
    rfCard.style.display=z?'':'none';
    const ambr=document.querySelector('.ambr-qci-card');
    if(ambr)ambr.style.display=z?'none':'';
    if(z&&runtimeCard?.parentNode&&rfCard.previousElementSibling!==runtimeCard)runtimeCard.insertAdjacentElement('afterend',rfCard);
    for(const r of zltRows)r.style.display=z?'':'none';
    scanBtn.style.display=z?'inline-flex':'none';
    if(!z)closeZltModal();
    syncDeviceArtwork();
    return out;
  };
  const prevBack=window.lanHandleBack;
  window.lanHandleBack=function(){
    if(quotaModal.classList.contains('active')){closeQuotaModal();return 'softQuotaModal';}
    if(zltModal.classList.contains('active')){closeZltModal();return 'zltModal';}
    return prevBack?.apply(this,arguments);
  };
})();
