const {test}=require('node:test'),assert=require('node:assert/strict'),crypto=require('node:crypto'),fs=require('node:fs'),path=require('node:path');
const Z=require('../app/src/main/assets/zlt_api.js');
const {LanApi}=require('../app/src/main/assets/lan_api.js');
const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,'fixtures/zlt-x300gt.json'),'utf8'));
const ok=(body)=>({ok:true,status:200,text:async()=>typeof body==='string'?body:JSON.stringify(body)});
const sha=s=>crypto.createHash('sha256').update(s).digest('hex');

function createMockFetch(overrides={}){
  const calls=[];let csrfCount=0;
  const wifiBase={wifiMasterSwitch:'1',wifiOpen:'1',broadcast:'1',wifiIsolate:'0',wifiSames:'0',authenticationType:'3',key:Z.encodeUtf8Base64('TestPass123')};
  const fetch=async(url,opts={})=>{
    const body=opts.body?JSON.parse(opts.body):null;
    calls.push({url,body});
    if(overrides.handler){const r=await overrides.handler(url,body,calls);if(r)return r;}
    if(!url.endsWith('/cgi-bin/http.cgi'))return {ok:false,status:404,text:async()=>''};
    const {cmd,method}=body;
    if(cmd===Z.CMD.INIT)return ok(fixture.initInfo);
    if(cmd===Z.CMD.LOGIN_TOKEN)return ok({success:true,cmd:232,token:'tok_abc123'});
    if(cmd===Z.CMD.LOGIN){
      if(body.username==='root'&&body.passwd===sha('tok_abc123admin'))return ok({success:true,cmd:100,user_level:'1',sessionId:'sid_live_1'});
      return ok({success:false,cmd:100,login_fail:'fail',login_times:'1'});
    }
    if(cmd===Z.CMD.CSRF_TOKEN)return ok({success:true,cmd:233,token:'csrf_'+(++csrfCount)});
    if(body.sessionId!=='sid_live_1')return ok({success:false,message:'NO_AUTH'});
    if(cmd===Z.CMD.CONFIG)return ok(fixture.configData);
    if(cmd===Z.CMD.LOOP)return ok(fixture.loopData);
    if(cmd===Z.CMD.DEVICE_INFO)return ok(fixture.deviceInfo);
    if(cmd===Z.CMD.STATUS)return ok(fixture.status);
    if(cmd===Z.CMD.NETWORK_INFO)return ok(fixture.networkInfo);
    if(cmd===Z.CMD.ROUTER_INFO)return ok(fixture.routerInfo);
    if(cmd===Z.CMD.CLIENTS)return ok(fixture.clients);
    if(cmd===Z.CMD.DHCP_INFO)return ok({success:true,cmd:208,lan_ip:'192.168.0.1',lan_netmask:'255.255.255.0',lan_real_iface:'br0',lan_dhcp_enable:'1',dhcp_start_ip:'192.168.0.100',dhcp_end_ip:'192.168.0.200'});
    if(cmd===Z.CMD.NETWORK_MODE)return ok(method==='POST'?{success:true}:fixture.networkMode);
    if(cmd===Z.CMD.BANDS)return ok(method==='POST'?{success:true}:fixture.frequencyBand);
    if(cmd===Z.CMD.CELL_LOCK)return ok(method==='POST'?{success:true}:fixture.cellLock);
    if(cmd===Z.CMD.WIFI_STATUS)return ok({success:true,cmd:417,wifiStatus:'1'});
    if(cmd===Z.CMD.WIFI_24G)return ok(method==='POST'?{success:true}:Object.assign({},wifiBase,{ssid:Z.encodeUtf8Base64('X300 GT-2.4G-TEST'),wifi24Channel:'1'}));
    if(cmd===Z.CMD.WIFI_5G)return ok(method==='POST'?{success:true}:Object.assign({},wifiBase,{ssid:Z.encodeUtf8Base64('X300 GT-5G-TEST'),wifi5Channel:'36'}));
    if(cmd===Z.CMD.WIFI_6G)return ok(method==='POST'?{success:true}:Object.assign({},wifiBase,{authenticationType:'4',ssid:Z.encodeUtf8Base64('X300 GT-6G-TEST'),wifi5Channel:'36'}));
    if(cmd===Z.CMD.SMS_LIST){
      if(method==='POST')return ok({success:true,message:'0'});
      const inbox=[
        Z.encodeUtf8Base64('1 0 10086 2026/12/04 15:49:32 【测试】验证码：123456'),
        Z.encodeUtf8Base64('2 1 11888 2026-12-23 18:26:44 已读消息 hello world'),
      ].join(',');
      const sent=[Z.encodeUtf8Base64('1 1 10086 2026-12-23 18:26:44 回复测试')].join(',');
      return ok({success:true,cmd:12,sms_list:body.subcmd===1?sent:inbox,sms_unread:'1'});
    }
    if(cmd===Z.CMD.SMS_SEND)return ok({success:true,message:'0'});
    if(cmd===Z.CMD.SMS_DELETE)return ok({success:true,message:'0'});
    if(cmd===Z.CMD.AT)return ok({success:true,message:'success',flag:'OK\r\n'});
    if(cmd===Z.CMD.REBOOT)return ok({success:true});
    return ok({success:true});
  };
  return {fetch,calls};
}

test('pure-JS sha256 matches Node crypto across ASCII, UTF-8, and multi-block vectors',()=>{
  for(const input of ['','tok_abc123admin','中文密码测试🔥','a'.repeat(128)]){
    assert.equal(Z.sha256(input),sha(input));
  }
});

test('UTF-8 Base64 round-trips Chinese SMS content and SSIDs accurately',()=>{
  for(const s of ['X300 GT-6G-测试','【移动】验证码：021345','你好 🌍!']){
    assert.equal(Z.decodeUtf8Base64(Z.encodeUtf8Base64(s)),s);
  }
});

test('ZLT detect identifies cmd 1008 init endpoint and LanApi routes to zlt engine',async()=>{
  const mock=createMockFetch();
  assert.equal(await Z.detect({host:'http://192.168.0.1',fetch:mock.fetch}),true);
  const api=new LanApi({host:'http://192.168.0.1',fetch:mock.fetch});
  const res=await api.login('root','admin');
  assert.equal(res.line.mode,'zlt');
  assert.match(res.line.label,/ZLT X300 GT/);
  assert.equal(res.data.modelName,'ZLT X300 GT');
});

test('ZLT rejects non-matching endpoints cleanly',async()=>{
  const badFetch=async()=>ok({ok:false,result:'not-zlt'});
  assert.equal(await Z.detect({host:'http://192.168.1.1',fetch:badFetch}),false);
});

test('ZLT auth failure throws AUTH_REJECTED with lockout guard and never retries',async()=>{
  const mock=createMockFetch();
  const engine=Z.create({host:'http://192.168.0.1',fetch:mock.fetch});
  await assert.rejects(()=>engine.connect('root','wrong'),err=>err.code==='AUTH_REJECTED'&&/失败次数：1/.test(err.message));
  assert.equal(mock.calls.filter(c=>c.body?.cmd===Z.CMD.LOGIN).length,1);
});

test('ZLT NO_AUTH and LOGIN_TIMEOUT trigger SESSION_EXPIRED',async()=>{
  const mock=createMockFetch({
    handler:(_u,b)=>b?.cmd===Z.CMD.LOOP?ok({success:false,message:'LOGIN_TIMEOUT'}):null,
  });
  const engine=Z.create({host:'http://192.168.0.1',fetch:mock.fetch});
  await assert.rejects(()=>engine.connect('root','admin'),err=>err.code==='SESSION_EXPIRED');
});

test('ZLT normalize parses 5G+(SA) 2CC, neighbors, memory, max temp, and cmd 1009 monthly traffic',()=>{
  const n=Z.normalize({
    deviceInfo:fixture.deviceInfo,
    configData:fixture.configData,
    status:fixture.status,
    networkInfo:fixture.networkInfo,
    routerInfo:fixture.routerInfo,
    loopData:fixture.loopData,
    clientCount:3,
  });
  assert.equal(n.deviceName,'ZLT');
  assert.equal(n.deviceModel,'X300 GT');
  assert.equal(n.swVersion,'3.02.3');
  assert.equal(n.hwVersion,'7.823.908');
  assert.equal(n.mode,'5GA');
  assert.equal(n.bandTag,'N41+N79');
  assert.equal(n.caSummary,'DL 200MHz · 2CC');
  assert.equal(n.carriers.length,2);
  assert.equal(n.carriers[0].type,'PCC');
  assert.equal(n.carriers[0].pci,'238');
  assert.equal(n.carriers[1].type,'SCC');
  assert.equal(n.carriers[1].band,'N79');
  assert.equal(n.carriers[1].pci,'297');
  assert.equal(n.rsrp,'-38');
  assert.equal(n.sinr,'31');
  assert.equal(n.neighbors.length,1);
  assert.equal(n.neighbors[0].pci,'809');
  assert.equal(n.neighbors[0].earfcn,'504990');
  assert.equal(n.neighbors[0].band,'N41');
  assert.equal(n.cpuUsage,'19.8');
  assert.equal(n.ramUsage,'72.8');
  assert.equal(n.modemTemp,'55.7°');
  assert.equal(n.zltTraffic.dlMb,401848.79);
  assert.equal(n.zltTraffic.ulMb,21072.12);
  assert.equal(n.zltTraffic.totalMb,422920.91);
  assert.equal(n.onlineNum,'3');
});

test('ZLT speed computes delta from wan_rx_bytes/wan_tx_bytes and guards resets',async()=>{
  let rx=1000000,tx=500000,now=1000;
  const origNow=Date.now;
  Date.now=()=>now;
  try{
    const mock=createMockFetch({
      handler:(_u,b)=>b?.cmd===Z.CMD.ROUTER_INFO?ok(Object.assign({},fixture.routerInfo,{wan_rx_bytes:String(rx),wan_tx_bytes:String(tx)})):null,
    });
    const engine=Z.create({host:'http://192.168.0.1',fetch:mock.fetch});
    await engine.connect('root','admin');
    rx=1250000;tx=550000;now=2000;
    const s1=await engine.speed();
    assert.equal(s1.down,'250.00');
    assert.equal(s1.up,'50.00');
    // Simulate counter reset
    rx=1000;tx=500;now=3000;
    const s2=await engine.speed();
    assert.equal(s2.down,null);
    assert.equal(s2.up,null);
  }finally{Date.now=origNow;}
});

test('ZLT band hex bitmask decodes live masks and round-trips cleanly',()=>{
  const nrBands=Z.parseHexBands('7040000001A00A0800D5');
  assert.ok(nrBands.includes(1)&&nrBands.includes(41)&&nrBands.includes(78)&&nrBands.includes(79));
  assert.equal(Z.encodeHexBands(nrBands),'7040000001A00A0800D5');
  const lteBands=Z.parseHexBands('40000007A00A0800D5');
  assert.ok(lteBands.includes(1)&&lteBands.includes(3)&&lteBands.includes(38));
  assert.equal(Z.encodeHexBands(lteBands),'40000007A00A0800D5');
  assert.equal(Z.encodeHexBands([1,3,41]),'10000000005');
});

test('ZLT Wi-Fi loads 2.4G/5G/6G, merges clients with 6G RSSI/rate, decodes SMS and runs AT without CSRF refresh',async()=>{
  const events=[];
  const mock=createMockFetch();
  const engine=Z.create({host:'http://192.168.0.1',fetch:mock.fetch,evalJS:js=>events.push(js)});
  await engine.connect('root','admin');

  await engine.action({action:'air6WifiLoad'});
  const wifiEvt=events.find(e=>e.includes('air6WifiData'));
  assert.ok(wifiEvt.includes('"6G"')&&wifiEvt.includes('X300 GT-6G-TEST'));

  await engine.action({action:'air6Clients'});
  const cliEvt=events.find(e=>e.includes('air6ClientsData'));
  assert.ok(cliEvt.includes('6G Wi-Fi')&&cliEvt.includes('-71')&&cliEvt.includes('864'));

  await engine.action({action:'smsList'});
  await engine.action({action:'smsGet',recv:[{Index:'r1'},{Index:'r2'}],send:[{Index:'s1'}]});
  const smsEvt=events.find(e=>e.includes('recv_msg_list'));
  assert.ok(smsEvt.includes('【测试】验证码：123456')&&smsEvt.includes('2026/12/04 15:49:32')&&smsEvt.includes('2026/12/23 18:26:44'));

  const csrfBefore=mock.calls.filter(c=>c.body?.cmd===Z.CMD.CSRF_TOKEN).length;
  await engine.action({action:'sendAtCommand',cmd:'AT'});
  const csrfAfter=mock.calls.filter(c=>c.body?.cmd===Z.CMD.CSRF_TOKEN).length;
  assert.equal(csrfAfter,csrfBefore);
  assert.ok(events.some(e=>e.includes('atResult')&&e.includes('OK')));
});

test('ZLT write controls send proper CSRF token and refresh token after POST',async()=>{
  const mock=createMockFetch();
  const events=[];
  const engine=Z.create({host:'http://192.168.0.1',fetch:mock.fetch,evalJS:js=>events.push(js)});
  await engine.connect('root','admin');
  const csrfBefore=mock.calls.filter(c=>c.body?.cmd===Z.CMD.CSRF_TOKEN).length;
  await engine.action({action:'air6SetRat',rat:'10'});
  const postCall=mock.calls.find(c=>c.body?.cmd===Z.CMD.NETWORK_MODE&&c.body?.method==='POST');
  assert.equal(postCall.body.networkMode,'10');
  assert.equal(postCall.body.token,'csrf_1');
  assert.equal(mock.calls.filter(c=>c.body?.cmd===Z.CMD.CSRF_TOKEN).length,csrfBefore+1);

  await engine.action({action:'air6SetCell',rat:'nr',arfcn:'504990',pci:'238',band:'41'});
  const cellPost=mock.calls.find(c=>c.body?.cmd===Z.CMD.CELL_LOCK&&c.body?.method==='POST');
  assert.equal(cellPost.body.subcmd,1);
  assert.equal(cellPost.body.nr_lock_cell_band,'41');
  assert.equal(cellPost.body.nr_lock_freq,'504990');
  assert.equal(cellPost.body.nr_lock_pci,'238');
});

test('ZLT handles leading prefix text before JSON body',async()=>{
  const mock=createMockFetch({
    handler:(_u,b)=>b?.cmd===Z.CMD.INIT?ok('  garbage\n'+JSON.stringify(fixture.initInfo)):null,
  });
  assert.equal(await Z.detect({host:'http://192.168.0.1',fetch:mock.fetch}),true);
});

test('ZLT 3-tier polling uses 3 fast CGI calls and populates clientCount immediately on connect',async()=>{
  const mock=createMockFetch();
  const engine=Z.create({host:'http://192.168.0.1',fetch:mock.fetch});
  await engine.connect('root','admin');
  const first=await engine.sample({fresh:false});
  assert.equal(first.onlineNum,'3');
  mock.calls.length=0;
  await engine.sample({fresh:false});
  const cmds=mock.calls.map(c=>c.body?.cmd);
  assert.deepEqual(cmds.sort(),[Z.CMD.STATUS,Z.CMD.NETWORK_INFO,Z.CMD.ROUTER_INFO].sort());
});

test('ZLT deduplicates concurrent GET requests',async()=>{
  let hold=false,inflightResolve=null;
  const mock=createMockFetch({
    handler:(_u,b)=>{
      if(hold&&b?.cmd===Z.CMD.LOOP&&!inflightResolve){
        return new Promise(resolve=>{inflightResolve=()=>resolve(ok(fixture.loopData));});
      }
      return null;
    },
  });
  const engine=Z.create({host:'http://192.168.0.1',fetch:mock.fetch});
  await engine.connect('root','admin');
  mock.calls.length=0;
  hold=true;
  const p1=engine.probe(),p2=engine.probe();
  await new Promise(r=>setImmediate(r));
  assert.equal(mock.calls.filter(c=>c.body?.cmd===Z.CMD.LOOP).length,1);
  inflightResolve();
  await Promise.all([p1,p2]);
});

test('ZLT cellScan, restart schedule, and antenna actions emit expected payloads',async()=>{
  const events=[];
  const mock=createMockFetch({
    handler:(_u,b)=>{
      if(b?.cmd===Z.CMD.CELL_SCAN)return ok({success:true,pcid_5g:'238,809',earfcn_5g:'504990,504990',band_5g:'41,41',rsrp_5g:'-38,-71',rsrq_5g:'-11,-19',sinr_5g:'31,-7'});
      if(b?.cmd===Z.CMD.RESTART_SCHED)return ok(b.method==='POST'?{success:true}:{success:true,timrRestartSwitch:'1',restartMode:'0',restartHour:'04',restartMinute:'30',restartWeek:'1,4'});
      if(b?.cmd===Z.CMD.ANTENNA)return ok(b.method==='POST'?{success:true,flag:'0'}:{success:true,antennaMode:'0'});
      return null;
    },
  });
  const engine=Z.create({host:'http://192.168.0.1',fetch:mock.fetch,evalJS:js=>events.push(js)});
  await engine.connect('root','admin');
  await engine.action({action:'zltCellScan'});
  assert.ok(events.some(e=>e.includes('zltCellScanData')&&e.includes('"238"')&&e.includes('"809"')));
  await engine.action({action:'air6ExtraRead',kind:'restart'});
  assert.ok(events.some(e=>e.includes('"kind":"restart"')&&e.includes('"04"')));
  await engine.action({action:'air6ExtraSave',kind:'restart',restart:{timrRestartSwitch:'1',restartMode:'0',restartHour:'04',restartMinute:'30'}});
  assert.ok(mock.calls.some(c=>c.body?.cmd===Z.CMD.RESTART_SCHED&&c.body?.method==='POST'));
  await engine.action({action:'air6AdvancedRead',kind:'antenna'});
  await engine.action({action:'air6AdvancedSave',kind:'antenna',value:'4'});
  assert.ok(mock.calls.some(c=>c.body?.cmd===Z.CMD.ANTENNA&&c.body?.method==='POST'&&c.body?.antennaMode==='4'));
});

test('zlt_ui.js is allowlisted in CoreJsInterface.kt and parses cleanly without forbidden hooks',()=>{
  const bridge=fs.readFileSync(path.join(__dirname,'../app/src/main/java/com/fhcpeboard/android/CoreJsInterface.kt'),'utf8');
  assert.match(bridge,/"zlt_ui\.js"/);
  const uiSrc=fs.readFileSync(path.join(__dirname,'../app/src/main/assets/zlt_ui.js'),'utf8');
  const acorn=require('../tools/node_modules/acorn');
  acorn.parse(uiSrc,{ecmaVersion:'latest'});
  assert.ok(!/home\.mifon\.com|invokeService|userLogin|activateWithCode|submitActivateCode|raw\.githubusercontent\.com/.test(uiSrc));
});

test('Soft-OS computeSignalScore grades excellent, fair, poor, single-metric and missing values',()=>{
  const H=require('../app/src/main/assets/zlt_ui.js');
  const best=H.computeSignalScore('-75','25');
  assert.ok(best.score>=9.3&&best.score<=10,'expected >=9.3, got '+best.score);
  assert.equal(best.gradeTone,'good');
  assert.equal(best.gradeText,'信号优秀');
  const fair=H.computeSignalScore('-108','5');
  assert.ok(fair.score>=4&&fair.score<7,'expected fair score, got '+fair.score);
  assert.equal(fair.gradeTone,'warn');
  const poor=H.computeSignalScore('-130','-6');
  assert.ok(poor.score<3,'expected poor score, got '+poor.score);
  assert.equal(poor.gradeTone,'bad');
  const single=H.computeSignalScore('-80','--');
  assert.equal(single.score,10);
  const empty=H.computeSignalScore('--','');
  assert.equal(empty.score,null);
  assert.equal(empty.scoreText,'--');
});

test('Soft-OS parseTrafficGb and computeQuotaState handle units and alert thresholds',()=>{
  const H=require('../app/src/main/assets/zlt_ui.js');
  assert.equal(H.parseTrafficGb({zltTraffic:{totalMb:2048}},'--'),2);
  assert.equal(H.parseTrafficGb({},'89.26 GB'),89.26);
  assert.equal(H.parseTrafficGb({},'512 MB'),0.5);
  assert.equal(H.parseTrafficGb({},'1.5 TB'),1536);
  assert.equal(H.parseTrafficGb({},'--'),null);
  assert.equal(H.computeQuotaState(10,{gb:0,warn:80}).status,'idle');
  assert.equal(H.computeQuotaState(40,{gb:100,warn:80}).status,'normal');
  assert.equal(H.computeQuotaState(85,{gb:100,warn:80}).status,'warn');
  assert.equal(H.computeQuotaState(120,{gb:100,warn:80}).status,'over');
});

test('Soft-OS sortNeighborCells excludes serving/carrier cells and sorts descending by RSRP',()=>{
  const H=require('../app/src/main/assets/zlt_ui.js');
  const sorted=H.sortNeighborCells([
    {band:'N41',pci:'1',rsrp:'-75',isServing:true,isCarrier:true},
    {band:'N79',pci:'2',rsrp:'-78',isServing:false,isCarrier:true},
    {band:'N41',pci:'10',rsrp:'-102',isServing:false,isCarrier:false},
    {band:'N41',pci:'20',rsrp:'-81',isServing:false,isCarrier:false},
    {band:'B3',pci:'30',rsrp:'--',isServing:false,isCarrier:false},
  ]);
  assert.deepEqual(sorted.map(c=>c.pci),['20','10','30']);
  assert.ok(sorted[0].barPct>sorted[1].barPct);
  assert.equal(sorted[0].tone,'good');
  assert.equal(sorted[2].barPct,4);
});

test('ZLT eSIM read, slot switch, profile switch, URL save, download error mapping, and reset work cleanly',async()=>{
  const events=[];
  const mock=createMockFetch({
    handler:(_u,b)=>{
      if(b?.cmd===Z.CMD.SIM_SWITCH){
        if(b.method==='POST')return ok({success:true});
        return ok({success:true,current_card_type:'0',current_card_cfg_mode:'0',sim_auto_change_sw:'0'});
      }
      if(b?.cmd===Z.CMD.ESIM_INFO){
        return ok({success:true,e:'89001234567890123456789012345678',esim_status:'1',iccid:'89860000000000000001',vendor:'3'});
      }
      if(b?.cmd===Z.CMD.ESIM_LIST){
        if(b.method==='POST')return ok({success:true});
        return ok({success:true,list:[{type:'1',ICCID:'89860000000000000001',apn:'cmnet',state:'1'},{type:'2',ICCID:'89860000000000000002',apn:'3gnet',state:'0'}]});
      }
      if(b?.cmd===Z.CMD.ESIM_URL){
        if(b.method==='POST')return ok({success:true});
        return ok({success:true,esimUrl:'https://esim.example.com/smdp'});
      }
      if(b?.cmd===Z.CMD.ESIM_DOWNLOAD)return ok({success:true,flag:'1',isSuccess:'-15'});
      if(b?.cmd===Z.CMD.ESIM_RESET)return ok({success:true,flag:'1',isSuccess:'0'});
      return null;
    },
  });
  const engine=Z.create({host:'http://192.168.0.1',fetch:mock.fetch,evalJS:js=>events.push(js)});
  await engine.connect('root','admin');
  await engine.action({action:'air6ExtraRead',kind:'esim'});
  assert.ok(events.some(e=>e.includes('"kind":"esim"')&&e.includes('89001234567890123456789012345678')&&e.includes('89860000000000000002')));
  await engine.action({action:'air6ExtraSave',kind:'sim_switch',cardType:'1',autoSwitch:true});
  assert.ok(mock.calls.some(c=>c.body?.cmd===Z.CMD.SIM_SWITCH&&c.body?.method==='POST'&&c.body?.current_card_type==='1'&&c.body?.sim_auto_change_sw==='1'));
  await engine.action({action:'air6ExtraSave',kind:'esim_switch',iccid:'89860000000000000002'});
  assert.ok(mock.calls.some(c=>c.body?.cmd===Z.CMD.ESIM_LIST&&c.body?.method==='POST'&&c.body?.command==='switchProfile'&&c.body?.ICCID==='89860000000000000002'));
  await engine.action({action:'air6ExtraSave',kind:'esim_url',esimUrl:'https://smdp.example.org'});
  assert.ok(mock.calls.some(c=>c.body?.cmd===Z.CMD.ESIM_URL&&c.body?.method==='POST'&&c.body?.esimUrl==='https://smdp.example.org'));
  events.length=0;
  await engine.action({action:'air6ExtraSave',kind:'esim_download'});
  assert.ok(events.some(e=>e.includes('"ok":false')&&e.includes('网络错误')));
  events.length=0;
  await engine.action({action:'air6ExtraSave',kind:'esim_reset'});
  assert.ok(mock.calls.some(c=>c.body?.cmd===Z.CMD.ESIM_RESET&&c.body?.method==='POST'));
  assert.ok(events.some(e=>e.includes('"ok":true')&&e.includes('eSIM 已重置')));
});
