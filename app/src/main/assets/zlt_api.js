/* ZLT X300 GT / Tozed CPE adapter (/cgi-bin/http.cgi JSON UUID protocol).
 * Verified against live ZLT X300 GT firmware 3.02.3. See docs/ZLT_X300GT_ADAPTATION.md. */
(function(root){
  'use strict';
  const NetworkMode=typeof module!=='undefined'?require('./network_mode.js'):root.NetworkMode;
  const CGI='/cgi-bin/http.cgi';
  const CMD={
    INIT:'9f2861ee-baf8-4038-bab6-774ad4e930b0',         // 1008 (unauth)
    LOGIN_TOKEN:'3830c61a-620d-47da-ae47-33d8401401c4',  // 232  (unauth)
    LOGIN:'d2aa9843-494b-4947-9621-a46ec652ecd9',        // 100  (unauth)
    CSRF_TOKEN:'f3b70f2f-8721-48c4-87ec-22d8c92dd3c9',   // 233
    CONFIG:'55f29f9b-20cd-4d72-ab20-63ba0b4d2a7a',       // 1003
    LOOP:'2ee26212-96cc-45d3-8f0d-808e4cde884a',         // 1005
    DEVICE_INFO:'ece6b6d4-61c7-4dad-af23-c8249c75c58c',  // 1001
    STATUS:'f3e328b1-c743-4aaf-be88-fdb5e32d7e51',       // 1009
    NETWORK_INFO:'89af35c9-b448-4fc7-a477-828a3e9467f8', // 1002
    ROUTER_INFO:'7069e628-4d58-4922-b2ab-9227a0c69107',  // 133
    CLIENTS:'5332f5ee-5be9-4843-b85f-1b251aa5f4ff',      // 1000
    DHCP_INFO:'8a4ca75a-b6b0-4625-bb56-d33daee49582',    // 208
    NETWORK_MODE:'371dce21-2ba8-48e3-befe-79337182358f', // 256
    BANDS:'829f5046-ffa1-4ed2-8a4c-4a4ac530d8c5',        // 161
    CELL_LOCK:'8fc99762-df1c-4f3d-880a-52d37ec11ec0',    // 160
    CELL_SCAN:'ecaf840e-cc98-4093-b147-6285658a59cc',
    WIFI_24G:'79e44d29-789a-47d5-ab6a-692f43841fc9',     // 2
    WIFI_5G:'bd9f2e03-1fc4-4b7c-bcda-8bfb6550aa88',      // 211
    WIFI_6G:'866ccfd3-db65-4dec-b5dc-fd754e66b7a9',      // 490
    WIFI_STATUS:'d4c25573-520b-49b4-af04-a7912ad3ad86',  // 417
    SMS_SETTINGS:'fcb360fb-2e3c-4928-ac85-4815580c468b', // 16
    SMS_LIST:'ee71744e-50b4-4d2a-9c2d-0c4c7b968fc5',     // 12
    SMS_SEND:'807b5715-0d22-4ee5-a564-60fe4b823543',
    SMS_DELETE:'00ed1003-91d6-4877-aa38-22b1c99eaeca',
    AT:'9703a2dc-bd34-43b5-a15c-4491638e9e32',
    REBOOT:'7a9cfe11-78bb-43aa-8041-4bcb0b839565',
    RESTART_SCHED:'420ed72a-0f96-4fc0-8e03-4fbc6c4eda91',// 263
    TRAFFIC:'24959b3c-291a-47ff-83e6-bcce57de99a3',      // 337
    ANTENNA:'2e5cc5cf-78bc-46f0-a7ac-e300671a5043',      // 363
    FOTA_SETTINGS:'6ea6a7b8-5e24-494f-826a-14e01b4246a2',// 480
    FOTA_CHECK:'e2e7ee8f-3f75-457a-8c18-bc2e726ffd04',
    SIM_SWITCH:'3f1aaa59-7e9c-4f8d-9c98-28466913cd45',
    ESIM_INFO:'9cd454ec-a605-4e11-b724-e07e84328287',
    ESIM_LIST:'c8eb7938-e4a3-4ffb-ae31-4ee8e59ddb10',
    ESIM_URL:'bb1f2aa6-807f-4386-84dc-196035a51e55',
    ESIM_DOWNLOAD:'fe0a9e09-b0ed-4ea5-8d95-21079b6ea308',
    ESIM_RESET:'0a6426c5-180e-411f-84a4-37e859f33d44',
  };
  const RAT_OPTIONS=[
    {value:'1F',label:'自动（5G / 4G / 3G / 2G）'},
    {value:'1E',label:'自动（5G / 4G / 3G）'},
    {value:'1C',label:'5G SA+NSA / 4G'},
    {value:'14',label:'5G SA / 4G'},
    {value:'10',label:'仅 5G SA'},
    {value:'C',label:'仅 5G NSA'},
    {value:'4',label:'仅 4G'},
    {value:'2',label:'仅 3G'},
  ];
  const RAT_LABELS=Object.fromEntries(RAT_OPTIONS.map(o=>[o.value,o.label]));
  const error=(message,code)=>Object.assign(Error(message),code?{code}:{});
  const val=(...values)=>String(values.find(v=>v!==undefined&&v!==null&&String(v).trim()!==''&&v!=='-')??'--');
  const num=value=>value===null||value===undefined||String(value).trim()===''?NaN:Number(value);
  const splitPlus=value=>String(value??'').split('+').map(s=>s.trim()).filter(Boolean);

  // Pure-JS synchronous SHA-256 (works in non-HTTPS WebViews without crypto.subtle).
  const SHA256_K=[
    0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
    0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
    0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
    0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
    0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
    0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
    0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
    0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2
  ];
  function utf8Bytes(str){
    const s=String(str??''),bytes=[];
    for(let i=0;i<s.length;i++){
      let c=s.charCodeAt(i);
      if(c>=0xd800&&c<=0xdbff&&i+1<s.length){
        const next=s.charCodeAt(i+1);
        if(next>=0xdc00&&next<=0xdfff){c=0x10000+((c-0xd800)<<10)+(next-0xdc00);i++;}
      }
      if(c<0x80)bytes.push(c);
      else if(c<0x800)bytes.push(0xc0|(c>>6),0x80|(c&0x3f));
      else if(c<0x10000)bytes.push(0xe0|(c>>12),0x80|((c>>6)&0x3f),0x80|(c&0x3f));
      else bytes.push(0xf0|(c>>18),0x80|((c>>12)&0x3f),0x80|((c>>6)&0x3f),0x80|(c&0x3f));
    }
    return bytes;
  }
  function bytesToUtf8(bytes){
    let out='';
    for(let i=0;i<bytes.length;){
      const b=bytes[i++];
      if(b<0x80){out+=String.fromCharCode(b);continue;}
      if((b&0xe0)===0xc0&&i<bytes.length){out+=String.fromCharCode(((b&0x1f)<<6)|(bytes[i++]&0x3f));continue;}
      if((b&0xf0)===0xe0&&i+1<bytes.length){out+=String.fromCharCode(((b&0x0f)<<12)|((bytes[i++]&0x3f)<<6)|(bytes[i++]&0x3f));continue;}
      if((b&0xf8)===0xf0&&i+2<bytes.length){
        const cp=(((b&0x07)<<18)|((bytes[i++]&0x3f)<<12)|((bytes[i++]&0x3f)<<6)|(bytes[i++]&0x3f))-0x10000;
        out+=String.fromCharCode(0xd800+(cp>>10),0xdc00+(cp&0x3ff));continue;
      }
      out+='\ufffd';
    }
    return out;
  }
  function sha256(input){
    const bytes=utf8Bytes(input),bitLen=bytes.length*8;
    bytes.push(0x80);
    while((bytes.length%64)!==56)bytes.push(0);
    const high=Math.floor(bitLen/0x100000000),low=bitLen>>>0;
    for(let i=3;i>=0;i--)bytes.push((high>>>(i*8))&0xff);
    for(let i=3;i>=0;i--)bytes.push((low>>>(i*8))&0xff);
    let h0=0x6a09e667,h1=0xbb67ae85,h2=0x3c6ef372,h3=0xa54ff53a,h4=0x510e527f,h5=0x9b05688c,h6=0x1f83d9ab,h7=0x5be0cd19;
    const w=new Array(64);
    const rotr=(x,n)=>(x>>>n)|(x<<(32-n));
    for(let off=0;off<bytes.length;off+=64){
      for(let i=0;i<16;i++)w[i]=(bytes[off+i*4]<<24)|(bytes[off+i*4+1]<<16)|(bytes[off+i*4+2]<<8)|bytes[off+i*4+3];
      for(let i=16;i<64;i++){
        const s0=rotr(w[i-15],7)^rotr(w[i-15],18)^(w[i-15]>>>3);
        const s1=rotr(w[i-2],17)^rotr(w[i-2],19)^(w[i-2]>>>10);
        w[i]=(w[i-16]+s0+w[i-7]+s1)|0;
      }
      let a=h0,b=h1,c=h2,d=h3,e=h4,f=h5,g=h6,h=h7;
      for(let i=0;i<64;i++){
        const S1=rotr(e,6)^rotr(e,11)^rotr(e,25);
        const ch=(e&f)^((~e)&g);
        const t1=(h+S1+ch+SHA256_K[i]+w[i])|0;
        const S0=rotr(a,2)^rotr(a,13)^rotr(a,22);
        const maj=(a&b)^(a&c)^(b&c);
        const t2=(S0+maj)|0;
        h=g;g=f;f=e;e=(d+t1)|0;d=c;c=b;b=a;a=(t1+t2)|0;
      }
      h0=(h0+a)|0;h1=(h1+b)|0;h2=(h2+c)|0;h3=(h3+d)|0;
      h4=(h4+e)|0;h5=(h5+f)|0;h6=(h6+g)|0;h7=(h7+h)|0;
    }
    return [h0,h1,h2,h3,h4,h5,h6,h7].map(v=>(v>>>0).toString(16).padStart(8,'0')).join('');
  }

  const B64_CHARS='ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
  function encodeUtf8Base64(str){
    const bytes=utf8Bytes(str);let out='';
    for(let i=0;i<bytes.length;i+=3){
      const b0=bytes[i],b1=i+1<bytes.length?bytes[i+1]:NaN,b2=i+2<bytes.length?bytes[i+2]:NaN;
      const n=(b0<<16)|((Number.isNaN(b1)?0:b1)<<8)|(Number.isNaN(b2)?0:b2);
      out+=B64_CHARS[(n>>18)&63]+B64_CHARS[(n>>12)&63]+(Number.isNaN(b1)?'=':B64_CHARS[(n>>6)&63])+(Number.isNaN(b2)?'=':B64_CHARS[n&63]);
    }
    return out;
  }
  function decodeUtf8Base64(b64){
    const clean=String(b64??'').replace(/[\s]/g,'');if(!clean)return '';
    const bytes=[];
    for(let i=0;i<clean.length;i+=4){
      const c0=B64_CHARS.indexOf(clean[i]),c1=B64_CHARS.indexOf(clean[i+1]);
      const ch2=clean[i+2],ch3=clean[i+3];
      const c2=ch2==='='||ch2===undefined?-1:B64_CHARS.indexOf(ch2);
      const c3=ch3==='='||ch3===undefined?-1:B64_CHARS.indexOf(ch3);
      if(c0<0||c1<0)return String(b64??'');
      const n=(c0<<18)|(c1<<12)|((c2<0?0:c2)<<6)|(c3<0?0:c3);
      bytes.push((n>>16)&0xff);
      if(c2>=0)bytes.push((n>>8)&0xff);
      if(c3>=0)bytes.push(n&0xff);
    }
    return bytesToUtf8(bytes);
  }

  function parseJsonResponse(text){
    const raw=String(text??'').trim();if(!raw)return null;
    const start=raw.indexOf('{');if(start<0)return null;
    return JSON.parse(raw.slice(start));
  }

  // Exact inverse/match of ZLT WebUI u_parseHex bitmask handling.
  function parseHexBands(hex){
    const s=String(hex??'').trim().replace(/^0x/i,'');if(!s||!/^[0-9a-f]+$/i.test(s))return [];
    let bin='';
    for(let i=0;i<s.length;i++)bin+=parseInt(s.charAt(i),16).toString(2).padStart(4,'0');
    const rev=bin.split('').reverse(),bands=[];
    for(let i=0;i<rev.length;i++)if(rev[i]==='1')bands.push(i+1);
    return bands;
  }
  function encodeHexBands(bands){
    const list=(Array.isArray(bands)?bands:String(bands??'').replace(/[BN]/gi,'').split(/[\s,/]+/))
      .map(v=>Number(v)).filter(n=>Number.isInteger(n)&&n>=1&&n<=128);
    if(!list.length)return '0';
    const maxBit=Math.max(...list),paddedLen=Math.ceil(maxBit/4)*4;
    const bits=new Array(paddedLen).fill('0');
    for(const b of list)bits[b-1]='1';
    const msb=bits.reverse().join('');
    let hex='';
    for(let i=0;i<msb.length;i+=4)hex+=parseInt(msb.slice(i,i+4),2).toString(16).toUpperCase();
    return hex.replace(/^0+/,'')||'0';
  }
  function formatBandList(bands){return bands.length?bands.slice().sort((a,b)=>a-b).join('/'):'';}
  function parseBandInput(value){
    const s=String(value??'').trim().replace(/[BN]/gi,'');if(!s)return [];
    const tokens=s.split(/[\s,/]+/).filter(Boolean);
    if(tokens.some(t=>!/^\d+$/.test(t)||Number(t)<1||Number(t)>128))throw error('请填写有效频段，例如 1/3/41');
    return [...new Set(tokens.map(Number))].sort((a,b)=>a-b);
  }

  function signal(type,...values){
    for(const value of values){
      const n=num(value);
      if(Number.isFinite(n)&&(type==='sinr'?n>=-50&&n<=60:n<0&&n>=(type==='rsrp'?-180:type==='rssi'?-140:-50)))return String(n);
    }
    return '--';
  }

  function parseMultiCc(netInfo,ratStr){
    const nrFirst=/5G|NR/i.test(String(ratStr||''));
    const build=(radio,bandStr,pciStr,freqStr,bwStr,rsrp,rsrq,sinr,rssi)=>{
      const bands=splitPlus(bandStr),pcis=splitPlus(pciStr),freqs=splitPlus(freqStr),bws=splitPlus(bwStr);
      const count=Math.max(bands.length,pcis.length,freqs.length,bws.length);
      if(!count)return [];
      const prefix=radio==='nr'?'N':'B',out=[];
      for(let i=0;i<count;i++){
        const bw=bws[i]||'',dlBw=bw?(/MHz$/i.test(bw)?bw:bw+'MHz'):'--';
        const band=bands[i]?(/^[NB]/i.test(bands[i])?bands[i].toUpperCase():prefix+bands[i]):'--';
        out.push({
          rat:radio,
          type:i===0?'PCC':'SCC',
          band,
          pci:pcis[i]||'--',
          arfcn:freqs[i]||'--',
          dlBandwidth:dlBw,
          ulBandwidth:'--',
          ulConfigured:false,
          bandwidth:'DL '+dlBw,
          rsrp:i===0?rsrp:'--',
          rsrq:i===0?rsrq:'--',
          sinr:i===0?sinr:'--',
          rssi:i===0?rssi:'--',
        });
      }
      return out;
    };
    const nr=build('nr',netInfo.currentband_5g,netInfo.PCI_5G,netInfo.FREQ_5G,netInfo.bandwidth_5g,
      signal('rsrp',netInfo.RSRP_5G),signal('rsrq',netInfo.RSRQ_5G),signal('sinr',netInfo.SINR_5G),signal('rssi',netInfo.RSSI_5G));
    const lte=build('lte',netInfo.currentband,netInfo.PCI,netInfo.FREQ,netInfo.bandwidth,
      signal('rsrp',netInfo.RSRP),signal('rsrq',netInfo.RSRQ),signal('sinr',netInfo.SINR),signal('rssi',netInfo.RSSI));
    const carriers=nrFirst?[...nr,...lte]:[...lte,...nr];
    // Mark first carrier overall as PCC if both NR and LTE are present (NSA EN-DC).
    if(nr.length&&lte.length){
      carriers.forEach((c,i)=>{c.type=i===0?'PCC':'SCC';});
    }
    return carriers;
  }

  // NR FR1 & LTE ARFCN band inference for neighbors (when firmware omits explicit band).
  const NR_RANGES=[[1,422000,434000],[3,361000,376000],[5,173800,178800],[7,524000,538000],[8,185000,192000],[20,158200,164200],[28,151600,160600],[38,514000,524000],[40,460000,480000],[41,499200,537999],[77,620000,680000],[78,620000,653333],[79,693334,733333]];
  const LTE_RANGES=[[1,0,599],[3,1200,1949],[5,2400,2649],[7,2750,3449],[8,3450,3799],[20,6150,6449],[28,9210,9659],[38,37750,38249],[40,38650,39649],[41,39650,41589],[42,41590,43589]];
  function inferBand(radio,arfcnStr,carriers){
    const a=num(arfcnStr);if(!Number.isInteger(a)||a<0)return {band:'--',bandSource:'unknown'};
    const same=Array.isArray(carriers)?carriers.find(c=>c.rat===radio&&num(c.arfcn)===a&&c.band&&c.band!=='--'):null;
    if(same)return {band:same.band,bandSource:'same-frequency'};
    const prefix=radio==='nr'?'N':'B';
    const hits=(radio==='nr'?NR_RANGES:LTE_RANGES).filter(([,lo,hi])=>a>=lo&&a<=hi).map(([b])=>prefix+b);
    return {band:hits.join('/')||'--',bandSource:hits.length>1?'candidates':hits.length?'arfcn':'unknown'};
  }
  function parseNeighbors(raw,radio,carriers){
    const text=String(raw??'').trim();if(!text)return [];
    const out=[];
    for(const entry of text.split(';')){
      const trimmed=entry.trim();if(!trimmed)continue;
      const parts=trimmed.split(',').map(s=>s.trim());
      if(parts.length<2)continue;
      const arfcn=parts[0]||'--',pci=parts[1]||'--';
      if(arfcn==='--'&&pci==='--')continue;
      const b=inferBand(radio,arfcn,carriers);
      out.push({
        rat:radio,
        earfcn:arfcn,
        pci,
        rsrp:signal('rsrp',parts[2]),
        rsrq:signal('rsrq',parts[3]),
        sinr:signal('sinr',parts[4]),
        band:b.band,
        bandSource:b.bandSource,
        isServing:false,
        isCarrier:false,
        carrierIndex:-1,
      });
    }
    return out;
  }

  function parseMemory(memStr,zramStr){
    const parts=String(memStr??'').split(',').map(s=>num(String(s).replace(/kB/gi,'').trim()));
    if(!parts.length||!Number.isFinite(parts[0])||parts[0]<=0)return {percent:'--',totalKb:0,usedKb:0,availKb:0,freeKb:0,cacheKb:0};
    const zram=String(zramStr??'').split(',').map(s=>num(String(s).replace(/kB/gi,'').trim()));
    const zTotal=Number.isFinite(zram[0])?zram[0]:0,zFree=Number.isFinite(zram[1])?zram[1]:0,zCache=Number.isFinite(zram[2])?zram[2]:0;
    const total=parts[0]+zTotal,free=(Number.isFinite(parts[1])?parts[1]:0)+zFree,cache=(Number.isFinite(parts[2])?parts[2]:0)+zCache,avail=parts[3];
    const used=(Number.isFinite(avail)&&avail>0&&zTotal===0&&zFree===0&&zCache===0)?total-avail:total-free-cache;
    const clamped=Math.max(0,Math.min(total,used));
    return {
      percent:(clamped/total*100).toFixed(1),
      totalKb:total,
      usedKb:Math.round(clamped),
      availKb:Number.isFinite(avail)?Math.round(avail):Math.round(free),
      freeKb:Math.round(free),
      cacheKb:Math.round(cache),
    };
  }

  function maxTemp(tempList,fallback){
    const temps=[];
    if(Array.isArray(tempList))for(const obj of tempList)if(obj&&typeof obj==='object')for(const v of Object.values(obj)){
      const n=num(v);if(Number.isFinite(n)&&n>0)temps.push(n>1000?n/1000:n);
    }
    if(temps.length)return Math.max(...temps);
    const f=num(fallback);
    return Number.isFinite(f)&&f>-40&&f<150?f:NaN;
  }

  function formatUptime(sec){
    const n=num(sec);if(!Number.isFinite(n)||n<0)return '--';
    const d=Math.floor(n/86400),h=Math.floor((n%86400)/3600),m=Math.floor((n%3600)/60);
    return [d?d+'d':'',h?h+'h':'',m+'m'].filter(Boolean).join(' ')||'0m';
  }

  function parseFlashPct(totalStr,availStr){
    const t=parseInt(String(totalStr??'').replace(/[^\d]/g,''),10);
    const a=parseInt(String(availStr??'').replace(/[^\d]/g,''),10);
    if(!Number.isFinite(t)||t<=0||!Number.isFinite(a)||a<0)return '--';
    return Math.min(100,Math.max(0,Math.round((t-a)/t*100)))+'%';
  }

  function normalizeSmsTime(dateStr,timeStr){
    const d=String(dateStr??'').trim().replace(/-/g,'/');
    const t=String(timeStr??'').trim();
    if(!d&&!t)return '';
    const m=/^(\d{2}|\d{4})\/(\d{1,2})\/(\d{1,2})$/.exec(d);
    const normDate=m?(m[1].length===2?'20'+m[1]:m[1])+'/'+m[2].padStart(2,'0')+'/'+m[3].padStart(2,'0'):d;
    return [normDate,t].filter(Boolean).join(' ');
  }

  function parseSmsEntry(b64,outgoing){
    const decoded=decodeUtf8Base64(b64);if(!decoded)return null;
    const parts=decoded.split(' ');if(parts.length<5)return null;
    const id=String(parts[0]||'').trim();if(!id)return null;
    const flag=String(parts[1]||'0').trim();
    const phone=String(parts[2]||'').trim();
    const time=normalizeSmsTime(parts[3],parts[4]);
    const content=parts.slice(5).join(' ');
    const common={Index:(outgoing?'s':'r')+id,rawId:id,Msg:content};
    return outgoing
      ?Object.assign(common,{Receiver:phone,Sendtime:time,Flag:flag})
      :Object.assign(common,{Sender:phone,Recvtime:time,Isopened:flag==='1'?'1':'0'});
  }

  function leaseDevices(data){
    const dhcp=Array.isArray(data?.dhcp_list_info)?data.dhcp_list_info:[];
    const wifiMaps=[];
    for(const [band,key] of [['2.4G','wlan24g_wifi_info'],['5G','wlan5g_wifi_info'],['6G','wlan6g_wifi_info']]){
      const rows=Array.isArray(data?.[key])?data[key]:[];
      for(const r of rows)if(r&&typeof r==='object')wifiMaps.push({band,mac:String(r.mac||'').toLowerCase(),ip:String(r.ip||'').trim(),rssi:r.rssi,txrate:r.txrate,rxrate:r.rxrate,ssid:r.ssid||''});
    }
    return dhcp.map(d=>{
      const mac=String(d.mac||'').trim().toLowerCase(),ip=String(d.ip||'').trim();
      const wifi=wifiMaps.find(w=>(mac&&w.mac===mac)||(ip&&w.ip===ip));
      const link=wifi?wifi.band+' Wi-Fi':(String(d.interface||'').toLowerCase()==='eth'?'有线':'Wi-Fi');
      return {
        name:String(d.hostname||'未命名'),
        mac:mac?mac.toUpperCase():'',
        ipv4:ip?[ip]:[],
        ipv6:d.ipv6?[String(d.ipv6).trim()]:[],
        link,
        ssid:wifi?.ssid||'',
        rssi:wifi&&wifi.rssi!==undefined&&wifi.rssi!==''?String(wifi.rssi):'',
        txrate:wifi&&wifi.txrate!==undefined&&wifi.txrate!==''?String(wifi.txrate):'',
        rxrate:wifi&&wifi.rxrate!==undefined&&wifi.rxrate!==''?String(wifi.rxrate):'',
      };
    });
  }

  function normalize(data){
    const dev=data.deviceInfo||{},st=data.status||{},net=data.networkInfo||{},rt=data.routerInfo||{},loop=data.loopData||{},cfg=data.configData||{};
    const ratStr=val(net.network_type_str,st.network_type_str,loop.network_type_str,rt.network_type_str);
    const nr=/5G|NR/i.test(ratStr)&&!/^4G$/i.test(ratStr);
    const metrics={
      rsrp:nr?signal('rsrp',net.RSRP_5G,st.RSRP_5G,net.RSRP,st.RSRP):signal('rsrp',net.RSRP,st.RSRP,net.RSRP_5G,st.RSRP_5G),
      rsrq:nr?signal('rsrq',net.RSRQ_5G,st.RSRQ_5G,net.RSRQ,st.RSRQ):signal('rsrq',net.RSRQ,st.RSRQ,net.RSRQ_5G,st.RSRQ_5G),
      sinr:nr?signal('sinr',net.SINR_5G,st.SINR_5G,net.SINR,st.SINR):signal('sinr',net.SINR,st.SINR,net.SINR_5G,st.SINR_5G),
      rssi:nr?signal('rssi',net.RSSI_5G,st.RSSI_5G,net.RSSI,st.RSSI):signal('rssi',net.RSSI,st.RSSI,net.RSSI_5G,st.RSSI_5G),
    };
    const carriers=parseMultiCc(net,ratStr);
    const dlSum=carriers.map(c=>parseFloat(c.dlBandwidth)).filter(Number.isFinite).reduce((a,b)=>a+b,0);
    const caSummary=carriers.length?'DL '+(dlSum>0?dlSum+'MHz':'--')+' · '+carriers.length+'CC':'--';
    const servingCells=carriers.map((c,i)=>({
      rat:c.rat,
      pci:c.pci,
      earfcn:c.arfcn,
      rsrp:c.rsrp!=='--'?c.rsrp:(i===0?metrics.rsrp:'--'),
      rsrq:c.rsrq!=='--'?c.rsrq:(i===0?metrics.rsrq:'--'),
      sinr:c.sinr!=='--'?c.sinr:(i===0?metrics.sinr:'--'),
      band:c.band,
      bandSource:'reported',
      isServing:i===0,
      isCarrier:true,
      carrierIndex:i,
    }));
    const neighbors=[...parseNeighbors(st.nr_info,'nr',carriers),...parseNeighbors(st.lte_info,'lte',carriers)];
    const allCells=[...servingCells,...neighbors];
    const mem=parseMemory(st.memory||dev.memory,st.zram_swap||dev.zram_swap);
    const cpuVal=num(st.cpu_usage??dev.cpu_usage);
    const cpuUsage=Number.isFinite(cpuVal)&&cpuVal>=0&&cpuVal<=100?cpuVal.toFixed(1):'--';
    const tempVal=maxTemp(st.temp_list||dev.temp_list,st.device_temperature||dev.device_temperature);
    const uptimeText=formatUptime(st.uptime??dev.uptime??rt.uptime);
    // Use cmd 1009 / cmd 1002 monthly counters (cmd 337 swaps dl_mon_flow / ul_mon_flow on firmware 3.02.3).
    const dlMb=num(st.dl_mon_flow??net.dl_mon_flow);
    const ulMb=num(st.ul_mon_flow??net.ul_mon_flow);
    const totalMb=num(st.mon_total_flow??net.mon_total_flow??loop.mon_download_flow);
    const dayMb=num(st.day_dl_flow);
    const validMonth=Number.isFinite(dlMb)||Number.isFinite(ulMb)||Number.isFinite(totalMb);
    const zltTraffic={
      dlMb:Number.isFinite(dlMb)?dlMb:null,
      ulMb:Number.isFinite(ulMb)?ulMb:null,
      totalMb:Number.isFinite(totalMb)?totalMb:(Number.isFinite(dlMb)&&Number.isFinite(ulMb)?dlMb+ulMb:null),
      dayMb:Number.isFinite(dayMb)?dayMb:null,
      valid:validMonth,
    };
    const model=val(dev.board_type,dev.real_device,cfg.real_device,cfg.board_type,'ZLT X300 GT');
    const fw=val(dev.fake_version,dev.real_fwversion,rt.fake_version);
    const hw=val(dev.hwversion);
    const onlineNum=data.clientCount!==undefined&&data.clientCount!==null?String(data.clientCount):(Array.isArray(data.clients?.dhcp_list_info)?String(data.clients.dhcp_list_info.length):'--');
    const modeLabel=NetworkMode.label(ratStr,carriers.map(c=>({rat:c.rat,dlMHz:c.dlBandwidth})));
    const fallbackDown=(num(net.mac_nr_dl)||0)+(num(net.mac_lte_dl)||0);
    const fallbackUp=(num(net.mac_nr_ul)||0)+(num(net.mac_lte_ul)||0);
    const speed=data.speed||{
      down:Number.isFinite(fallbackDown)&&fallbackDown>=0?(fallbackDown/8).toFixed(2):null,
      up:Number.isFinite(fallbackUp)&&fallbackUp>=0?(fallbackUp/8).toFixed(2):null,
    };
    const enodebId=nr?val(net.ENODEBID_5G,net.ENODEBID):val(net.ENODEBID,net.ENODEBID_5G);
    const cellId=nr?val(net.CELL_ID_5G,net.CELL_ID):val(net.CELL_ID,net.CELL_ID_5G);
    const tac=nr?val(net.tac_5g,net.tac_4g):val(net.tac_4g,net.tac_5g);
    const cgi=nr?val(net.NCGI,net.ECGI):val(net.ECGI,net.NCGI);
    const cqi=nr?val(net.CQI_5G,rt.CQI_5G,net.CQI):val(net.CQI,rt.CQI,net.CQI_5G);
    const dlMcs=nr?val(net.dl_mcs_5g,net.dl_mcs):val(net.dl_mcs,net.dl_mcs_5g);
    const ulMcs=nr?val(net.ul_mcs_5g,net.ul_mcs):val(net.ul_mcs,net.ul_mcs_5g);
    const rank=nr?val(net.rank_5g,net.rank_4g):val(net.rank_4g,net.rank_5g);
    const bler=nr?val(net.bler_5g,net.bler_4g):val(net.bler_4g,net.bler_5g);
    const maxDlQam=nr?val(net.max_dl_qam_5g,net.max_dl_qam):val(net.max_dl_qam,net.max_dl_qam_5g);
    const maxUlQam=nr?val(net.max_ul_qam_5g,net.max_ul_qam):val(net.max_ul_qam,net.max_ul_qam_5g);
    return Object.assign({
      deviceOnline:true,
      operator:val(net.network_operator,st.network_operator),
      mode:modeLabel!=='--'?modeLabel:(ratStr!=='--'?ratStr:'--'),
      rawMode:ratStr,
      deviceName:model.startsWith('ZLT ')?'ZLT':model,
      deviceModel:model.startsWith('ZLT ')?model.slice(4):model,
      swVersion:fw,
      hwVersion:hw,
      buildDate:val(dev.build_date),
      imei:val(dev.module_imei,rt.module_imei),
      imsi:val(dev.IMSI,cfg.IMSI,rt.IMSI),
      iccid:val(dev.ICCID),
      deviceSN:val(dev.device_sn,rt.device_sn),
      moduleSn:val(rt.module_sn),
      deviceMac:val(dev.lan_mac),
      phoneNumber:val(dev.device_msisdn,net.device_msisdn,loop.device_msisdn),
      simSlot:val(dev.sim_slot),
      simStatus:val(st.sim_status,loop.sim_status,cfg.sim_status),
      wanIp:val(rt.wan_ip,net.wan_ip,loop.wan_ip),
      wanIpv6:val(rt.wan_ipv6_ip,net.wan_ipv6_ip),
      lanIp:val(dev.lan_ip,loop.lan_ip,cfg.lanIp),
      apn:val(rt.apn_name),
      ssid1:val(loop.ssid2G),
      ssid2:val(loop.ssid5G),
      ssid3:val(loop.ssid6G),
      cpuUsage,
      ramUsage:mem.percent,
      modemTemp:Number.isFinite(tempVal)?tempVal.toFixed(1)+'°':'',
      uptimeText,
      onlineDuration:val(st.onlineDuration,net.onlineDuration),
      onlineNum,
      flashUsedPct:parseFlashPct(st.flash_total||dev.flash_total,st.flash_availeble||dev.flash_availeble),
      clientDevices:[],
      carriers,
      allCells,
      neighbors,
      bandTag:carriers.map(c=>c.band).filter(b=>b!=='--').join('+')||'--',
      caSummary,
      bandwidth:carriers[0]?.bandwidth||'--',
      pci:val(carriers[0]?.pci,net.PCI_5G,net.PCI),
      pccArfcn:val(carriers[0]?.arfcn,net.FREQ_5G,net.FREQ),
      enodebId,
      cellId,
      tac,
      cgi,
      cqi,
      dlMcs,
      ulMcs,
      rank,
      bler,
      downSpeed:speed.down,
      upSpeed:speed.up,
      superMode:'0',
      updateTime:new Date().toLocaleString('zh-CN'),
      zltTraffic,
      zltResources:{cpu:cpuUsage,ram:mem.percent,totalKb:mem.totalKb,usedKb:mem.usedKb,availKb:mem.availKb,temperature:Number.isFinite(tempVal)?tempVal:null,flashUsedPct:parseFlashPct(st.flash_total||dev.flash_total,st.flash_availeble||dev.flash_availeble)},
      zltMeta:{boardType:model,fwVersion:fw,hwVersion:hw,buildDate:val(dev.build_date),moduleSn:val(rt.module_sn),plmn:val(net.PLMN),apn:val(rt.apn_name),enodebId,cellId,tac,cgi,cqi,dlMcs,ulMcs,rank,bler,maxDlQam,maxUlQam,flashUsedPct:parseFlashPct(st.flash_total||dev.flash_total,st.flash_availeble||dev.flash_availeble),onlineDuration:val(st.onlineDuration,net.onlineDuration)},
    },metrics);
  }

  async function detect(options){
    try{
      const r=await options.fetch(options.host+CGI,{
        method:'POST',
        headers:{'Content-Type':'application/json;charset=UTF-8','Accept':'application/json, text/plain, */*'},
        body:JSON.stringify({cmd:CMD.INIT,method:'GET',sessionId:''}),
        timeoutMs:4000,
      });
      if(!r.ok)return false;
      const data=parseJsonResponse(await r.text());
      return !!(data&&data.success===true&&(Number(data.cmd)===1008||String(data.board_type||'').trim()));
    }catch(_){return false;}
  }

  function create(options){
    const base=options.host;
    let sessionId='',csrfToken='',authenticated=false;
    let staticDevice=null,staticConfig=null,staticAt=0,loopCache=null,loopAt=0,clientCount=null,clientsAt=0;
    let lastRxBytes=null,lastTxBytes=null,lastSpeedAt=0;
    let smsSnapshot=null,smsSnapshotAt=0;
    const inflightReads=new Map();
    let responseRequestId;
    const emit=(name,data)=>options.evalJS?options.evalJS('window.'+name+' && window.'+name+'('+JSON.stringify(responseRequestId&&data&&typeof data==='object'?Object.assign({},data,{requestId:responseRequestId}):data).replace(/</g,'\\u003c')+');'):Promise.resolve();

    async function rawCgi(cmd,method,params,opts={}){
      if(options.isActive&&!options.isActive())throw error('旧设备会话已取消','STALE');
      const body=Object.assign({},params||{},{cmd,method,sessionId:opts.unauth?'':sessionId});
      if(method==='POST'&&!opts.unauth&&!Object.prototype.hasOwnProperty.call(body,'token'))body.token=csrfToken||'';
      const r=await options.fetch(base+CGI,{
        method:'POST',
        headers:{'Content-Type':'application/json;charset=UTF-8','Accept':'application/json, text/plain, */*','Referer':base+'/'},
        body:JSON.stringify(body),
        timeoutMs:opts.timeoutMs||(method==='POST'?30000:15000),
      });
      if([401,403].includes(r.status)){sessionId='';csrfToken='';authenticated=false;throw error('ZLT 登录已失效，请重新登录','SESSION_EXPIRED');}
      if(!r.ok)throw error('ZLT 请求失败（HTTP '+r.status+'）',r.status===0?'NETWORK':undefined);
      let data;
      try{data=parseJsonResponse(await r.text());}catch(_){throw error('ZLT 返回了非 JSON 数据','PROTOCOL');}
      if(!data||typeof data!=='object')throw error('ZLT 响应不完整','PROTOCOL');
      if(!opts.unauth&&data.success===false&&(data.message==='NO_AUTH'||data.message==='LOGIN_TIMEOUT')){
        sessionId='';csrfToken='';authenticated=false;throw error('ZLT 登录已失效，请重新登录','SESSION_EXPIRED');
      }
      if(data.message==='prohibit_edit')throw error('当前账号无权限修改此设置');
      if(method==='POST'&&!opts.unauth&&!opts.skipTokenRefresh&&authenticated){
        try{await refreshCsrf();}catch(e){if(e.code==='STALE'||e.code==='SESSION_EXPIRED')throw e;}
      }
      return data;
    }

    async function refreshCsrf(){
      const res=await rawCgi(CMD.CSRF_TOKEN,'GET');
      if(res&&res.token)csrfToken=String(res.token);
      return csrfToken;
    }

    async function cgi(cmd,method='GET',params={},opts={}){
      if(!authenticated&&!opts.unauth)throw error('ZLT 会话未登录','SESSION_EXPIRED');
      if(method!=='GET'||opts.noDedup)return rawCgi(cmd,method,params,opts);
      const key=cmd+'|'+JSON.stringify(params||{});
      if(inflightReads.has(key))return inflightReads.get(key);
      const task=rawCgi(cmd,method,params,opts).finally(()=>inflightReads.delete(key));
      inflightReads.set(key,task);
      return task;
    }

    function updateSpeedFromRouter(rt){
      const rx=num(rt?.wan_rx_bytes),tx=num(rt?.wan_tx_bytes),now=Date.now();
      if(!Number.isFinite(rx)||!Number.isFinite(tx)||rx<0||tx<0)return {down:null,up:null};
      if(lastRxBytes!==null&&lastTxBytes!==null&&lastSpeedAt>0){
        const dt=(now-lastSpeedAt)/1000;
        if(dt>0.05&&rx>=lastRxBytes&&tx>=lastTxBytes){
          const down=((rx-lastRxBytes)/dt/1000).toFixed(2);
          const up=((tx-lastTxBytes)/dt/1000).toFixed(2);
          lastRxBytes=rx;lastTxBytes=tx;lastSpeedAt=now;
          return {down,up};
        }
      }
      lastRxBytes=rx;lastTxBytes=tx;lastSpeedAt=now;
      return {down:null,up:null};
    }

    function formatBandsState(raw){
      const supLte=parseHexBands(raw.all_band_4g),supNr=parseHexBands(raw.all_band_5g);
      const lteSw=String(raw.band_4g_switch||'0')==='1',nrSw=String(raw.band_5g_switch||'0')==='1';
      const curLte=lteSw?parseHexBands(raw.band_4g_mask):supLte;
      const curNr=nrSw?parseHexBands(raw.band_5g_mask):supNr;
      return {
        support_lte_band:formatBandList(supLte),
        support_nr_band:formatBandList(supNr),
        current_lte_band:formatBandList(curLte),
        current_nr_band:formatBandList(curNr),
        band_4g_switch:raw.band_4g_switch||'0',
        band_5g_switch:raw.band_5g_switch||'0',
        raw,
      };
    }

    function formatCellLockState(raw){
      const nrSw=String(raw.nr_lock_sw||'0')==='1',lteSw=String(raw.lte_lock_sw||'0')==='1';
      const splitCsv=v=>String(v??'').split(',').map(s=>s.trim()).filter(Boolean);
      const lteFreq=splitCsv(raw.lte_lock_freq),ltePci=splitCsv(raw.lte_lock_pci),lteBand=splitCsv(raw.bandValue);
      const nrFreq=splitCsv(raw.nr_lock_freq),nrPci=splitCsv(raw.nr_lock_pci),nrBand=splitCsv(raw.nr_lock_cell_band),nrScs=splitCsv(raw.nr_lock_scs);
      const lteList=lteSw?lteFreq.map((earfcn,i)=>({earfcn,pci:ltePci[i]||'',band:lteBand[i]||''})):[];
      const nrList=nrSw?nrFreq.map((nr_arfcn,i)=>({nr_arfcn,pci:nrPci[i]||'',band:nrBand[i]||'',scs:nrScs[i]||'1'})):[];
      const firstNr=nrList[0],firstLte=lteList[0];
      const single=firstNr
        ?{lock_mode:3,act:11,arfcn:firstNr.nr_arfcn,pci:firstNr.pci,band:firstNr.band,scs:firstNr.scs}
        :firstLte
          ?{lock_mode:3,act:7,arfcn:firstLte.earfcn,pci:firstLte.pci,band:firstLte.band}
          :{lock_mode:0,act:0,arfcn:'',pci:''};
      return {
        single,
        multiple:{lte_cell_count:lteList.length,nr_cell_count:nrList.length,lte_cell_list:lteList,nr_cell_list:nrList},
        raw,
      };
    }

    function wifiEncLabel(code){
      return ({'0':'none','1':'wep','2':'psk','3':'psk2','4':'sae','5':'sae-mixed','6':'wpa2-enterprise','7':'owe'})[String(code)]||'psk2';
    }

    async function loadWifiNetworks(){
      const [w24,w5,w6]=await Promise.all([
        cgi(CMD.WIFI_24G,'GET',{subcmd:0,base64_key:'1'}).catch(()=>null),
        cgi(CMD.WIFI_5G,'GET',{subcmd:0,base64_key:'1'}).catch(()=>null),
        cgi(CMD.WIFI_6G,'GET',{subcmd:0,base64_key:'1'}).catch(()=>null),
      ]);
      const networks=[];
      const push=(section,band,raw)=>{
        if(!raw||raw.success===false)return;
        const enc=wifiEncLabel(raw.authenticationType);
        networks.push({
          section,
          band,
          ssid:decodeUtf8Base64(raw.ssid),
          enabled:String(raw.wifiOpen||'0')==='1',
          hidden:String(raw.broadcast||'1')==='0',
          radioDisabled:String(raw.wifiMasterSwitch||'1')==='0',
          encryption:enc,
          authenticationType:String(raw.authenticationType||'3'),
          canSetPassword:!['0','7'].includes(String(raw.authenticationType||'3')),
          channel:String(raw.wifi24Channel||raw.wifi5Channel||raw.wifi6Channel||''),
          raw,
        });
      };
      push('24g','2.4G',w24);
      push('5g','5G',w5);
      push('6g','6G',w6);
      return networks;
    }

    async function readEsimState(){
      const [sw,info,listRes,urlRes]=await Promise.all([
        cgi(CMD.SIM_SWITCH,'GET').catch(()=>({})),
        cgi(CMD.ESIM_INFO,'GET').catch(()=>({})),
        cgi(CMD.ESIM_LIST,'GET',{command:'listProfile'}).catch(()=>({})),
        cgi(CMD.ESIM_URL,'GET').catch(()=>({})),
      ]);
      const eid=info.e?String(info.e):'';
      const status=!eid?'0':String(info.esim_status)==='1'?'1':'2';
      return {
        cardType:String(sw.current_card_type??'0'),
        cardMode:String(sw.current_card_cfg_mode??'0'),
        autoSwitch:String(sw.sim_auto_change_sw)==='1',
        status,
        vendor:String(info.vendor??''),
        eid,
        iccid:info.iccid?String(info.iccid):'',
        imei:info.imei?String(info.imei):'',
        esimUrl:urlRes.esimUrl?String(urlRes.esimUrl):'',
        profiles:Array.isArray(listRes.list)?listRes.list:[],
      };
    }

    function formatWanItems(rt,dhcp){
      const items=[];
      if(rt){
        const v4=rt.wan_ip?[{address:rt.wan_ip,mask:rt.wan_netmask||''}]:[];
        const v6=rt.wan_ipv6_ip?[{address:rt.wan_ipv6_ip,mask:'64'}]:[];
        const dns=[rt.wan_dns,rt.wan_dns2,rt.wan_ipv6_dns,rt.wan_ipv6_dns2].filter(Boolean);
        items.push({interface:'蜂窝 WAN ('+(rt.wan_real_iface||'ccmni')+')',up:!!rt.wan_ip||!!rt.wan_ipv6_ip,proto:rt.apn_name||'LTE/NR','ipv4-address':v4,'ipv6-address':v6,'dns-server':dns,gateway:rt.wan_gateway||'',ipv6Gateway:rt.wan_ipv6_gateway||''});
        if(rt.wired_wan_ip||rt.wired_wan_real_interface){
          items.push({interface:'有线 WAN ('+(rt.wired_wan_real_interface||'eth1')+')',up:!!rt.wired_wan_ip,proto:'Ethernet','ipv4-address':rt.wired_wan_ip?[{address:rt.wired_wan_ip,mask:rt.wired_wan_netmask||''}]:[],'ipv6-address':[],'dns-server':[],gateway:rt.wired_wan_gateway||''});
        }
      }
      if(dhcp&&dhcp.lan_ip){
        items.push({interface:'LAN DHCP ('+(dhcp.lan_real_iface||'br0')+')',up:String(dhcp.lan_dhcp_enable)==='1',proto:(dhcp.dhcp_start_ip||'')+' ~ '+(dhcp.dhcp_end_ip||''),'ipv4-address':[{address:dhcp.lan_ip,mask:dhcp.lan_netmask||'255.255.255.0'}],'ipv6-address':[],'dns-server':[]});
      }
      return items;
    }

    async function controlSummary(silent=false){
      const data={errors:{},deviceMode:'zlt',ratOptions:RAT_OPTIONS};
      if(!silent)await emit('air6ControlSummary',{loading:true});
      const tasks=[
        ['bands',async()=>formatBandsState(await cgi(CMD.BANDS,'GET'))],
        ['rat',async()=>String((await cgi(CMD.NETWORK_MODE,'GET')).networkMode||'')],
        ['cell',async()=>formatCellLockState(await cgi(CMD.CELL_LOCK,'GET'))],
        ['loop',async()=>await cgi(CMD.LOOP,'GET')],
      ];
      const results=await Promise.allSettled(tasks.map(async([key,fn])=>{
        try{
          const v=await fn();
          if(key==='cell'){data.single=v.single;data.multiple=v.multiple;}
          else if(key==='loop'){data.cfun={mode:String(v.flightMode)==='1'?'0':'1'};data.loop=v;}
          else data[key]=v;
        }catch(e){data.errors[key]=e.message;throw e;}
        if(!silent)await emit('air6ControlSummary',data);
      }));
      await emit('air6ControlSummary',data);
      const failure=results.find(r=>r.status==='rejected'&&['STALE','SESSION_EXPIRED','AUTH_REJECTED'].includes(r.reason.code));
      if(failure)throw failure.reason;
    }

    async function controls(section){
      if(section==='rat'){
        const mode=await cgi(CMD.NETWORK_MODE,'GET');
        const payload={section,rat:String(mode.networkMode||''),ratOptions:RAT_OPTIONS,deviceMode:'zlt'};
        await emit('air6ControlData',payload);return payload;
      }
      if(section==='band'){
        const [rawBands,mode]=await Promise.all([cgi(CMD.BANDS,'GET'),cgi(CMD.NETWORK_MODE,'GET')]);
        const payload={section,bands:formatBandsState(rawBands),rat:String(mode.networkMode||''),ratOptions:RAT_OPTIONS,deviceMode:'zlt'};
        await emit('air6ControlData',payload);return payload;
      }
      const [rawBands,mode,rawCell,st,net]=await Promise.all([
        cgi(CMD.BANDS,'GET'),cgi(CMD.NETWORK_MODE,'GET'),cgi(CMD.CELL_LOCK,'GET'),
        cgi(CMD.STATUS,'GET').catch(()=>({})),cgi(CMD.NETWORK_INFO,'GET').catch(()=>({})),
      ]);
      const cellState=formatCellLockState(rawCell);
      const cells=normalize({status:st,networkInfo:net}).allCells;
      const payload={section:section||'cell',bands:formatBandsState(rawBands),rat:String(mode.networkMode||''),ratOptions:RAT_OPTIONS,single:cellState.single,multiple:cellState.multiple,cells,deviceMode:'zlt'};
      await emit('air6ControlData',payload);return payload;
    }

    async function writeControl(message){
      let check;
      if(message.action==='air6SetRat'){
        const next=String(message.rat||'').trim();
        if(!RAT_OPTIONS.some(o=>o.value===next))throw error('不支持的网络模式');
        const before=await cgi(CMD.NETWORK_MODE,'GET');
        if(String(before.networkMode||'')===next)return emit('air6WriteResult',{ok:true,message:'网络模式未改变，无需重新搜网'});
        await cgi(CMD.NETWORK_MODE,'POST',{networkMode:next,redCap:'0',mode5g:'0'});
        check=async()=>String((await cgi(CMD.NETWORK_MODE,'GET')).networkMode||'')===next;
      }else if(message.action==='air6SetBands'){
        const before=formatBandsState(await cgi(CMD.BANDS,'GET'));
        const supLte=parseBandInput(before.support_lte_band),supNr=parseBandInput(before.support_nr_band);
        const lteList=message.reset?supLte:parseBandInput(message.lte);
        const nrList=message.reset?supNr:parseBandInput(message.nr);
        if(lteList.some(b=>!supLte.includes(b)))throw error('包含设备不支持的 4G 频段');
        if(nrList.some(b=>!supNr.includes(b)))throw error('包含设备不支持的 5G 频段');
        const lteAll=message.reset||!lteList.length||lteList.length===supLte.length;
        const nrAll=message.reset||!nrList.length||nrList.length===supNr.length;
        const payload={
          band4gRadio:lteAll?'0':'1',
          lock4gBand:lteAll?'0':encodeHexBands(lteList),
          band5gRadio:nrAll?'0':'1',
          lock5gBand:nrAll?'0':encodeHexBands(nrList),
        };
        await cgi(CMD.BANDS,'POST',payload);
        check=async()=>{const after=formatBandsState(await cgi(CMD.BANDS,'GET'));return after.band_4g_switch===payload.band4gRadio&&after.band_5g_switch===payload.band5gRadio;};
      }else if(message.action==='air6SetCell'){
        const nr=message.rat==='nr',arfcn=num(message.arfcn),pci=num(message.pci),band=String(message.band||'').replace(/[BN]/gi,'').trim(),scs=String(message.scs??'1');
        if(!['nr','lte'].includes(message.rat)||!Number.isInteger(arfcn)||arfcn<1||!Number.isInteger(pci)||pci<0||pci>(nr?1007:503))throw error('请填写有效的频点和 PCI');
        if(nr){
          await cgi(CMD.CELL_LOCK,'POST',{subcmd:1,nr_lock_sw:'1',nr_lock_cell_band:band||'41',nr_lock_freq:String(arfcn),nr_lock_pci:String(pci),nr_lock_scs:['0','1','2','3','4'].includes(scs)?scs:'1'});
          check=async()=>{const s=formatCellLockState(await cgi(CMD.CELL_LOCK,'GET'));return s.multiple.nr_cell_list.some(c=>String(c.nr_arfcn)===String(arfcn)&&String(c.pci)===String(pci));};
        }else{
          await cgi(CMD.CELL_LOCK,'POST',{subcmd:0,lte_lock_sw:'1',lte_lock_freq:String(arfcn),lte_lock_pci:String(pci),bandValue:band});
          check=async()=>{const s=formatCellLockState(await cgi(CMD.CELL_LOCK,'GET'));return s.multiple.lte_cell_list.some(c=>String(c.earfcn)===String(arfcn)&&String(c.pci)===String(pci));};
        }
      }else if(message.action==='air6SetCells'){
        const rows=String(message.cells||'').trim().split(/\n+/).filter(Boolean);
        if(!rows.length||rows.length>6)throw error('ZLT X300 GT 最多支持 6 个小区，每行 LTE/NR,频点,PCI[,频段[,SCS]]');
        const lte=[],nr=[];
        for(const row of rows){
          const p=row.trim().split(/[\s,]+/);const r=String(p[0]||'').toUpperCase();
          if(!['LTE','NR'].includes(r)||p.length<3)throw error('每行格式为 LTE/NR,频点,PCI');
          const arfcn=num(p[1]),pci=num(p[2]),band=String(p[3]||'').replace(/[BN]/gi,''),scs=String(p[4]||'1');
          if(!Number.isInteger(arfcn)||arfcn<1||!Number.isInteger(pci)||pci<0||pci>(r==='NR'?1007:503))throw error('小区频点或 PCI 无效');
          if(r==='NR')nr.push({arfcn:String(arfcn),pci:String(pci),band:band||'41',scs:['0','1','2','3','4'].includes(scs)?scs:'1'});
          else lte.push({arfcn:String(arfcn),pci:String(pci),band});
        }
        if(nr.length)await cgi(CMD.CELL_LOCK,'POST',{subcmd:1,nr_lock_sw:'1',nr_lock_cell_band:nr.map(c=>c.band).join(','),nr_lock_freq:nr.map(c=>c.arfcn).join(','),nr_lock_pci:nr.map(c=>c.pci).join(','),nr_lock_scs:nr.map(c=>c.scs).join(',')});
        if(lte.length)await cgi(CMD.CELL_LOCK,'POST',{subcmd:0,lte_lock_sw:'1',lte_lock_freq:lte.map(c=>c.arfcn).join(','),lte_lock_pci:lte.map(c=>c.pci).join(','),bandValue:lte.map(c=>c.band).join(',')});
        check=async()=>{const s=formatCellLockState(await cgi(CMD.CELL_LOCK,'GET'));return (!nr.length||s.multiple.nr_cell_count===nr.length)&&(!lte.length||s.multiple.lte_cell_count===lte.length);};
      }else if(message.action==='air6UnlockCell'){
        await cgi(CMD.CELL_LOCK,'POST',{subcmd:1,nr_lock_sw:'0',nr_lock_cell_band:'',nr_lock_freq:'',nr_lock_pci:'',nr_lock_scs:''});
        await cgi(CMD.CELL_LOCK,'POST',{subcmd:0,lte_lock_sw:'0',lte_lock_freq:'',lte_lock_pci:'',bandValue:''});
        check=async()=>{const s=formatCellLockState(await cgi(CMD.CELL_LOCK,'GET'));return s.multiple.lte_cell_count===0&&s.multiple.nr_cell_count===0;};
      }else throw error('不支持的控制操作');
      let confirmed=false;try{confirmed=await check();}catch(_){}
      await emit('air6WriteResult',{ok:confirmed,pending:!confirmed,message:confirmed?'已回读确认设置生效':'已提交，模组可能正在重新搜网；请稍后刷新确认'});
    }

    async function wifiAction(message){
      if(message.action==='air6WifiLoad'){
        try{return await emit('air6WifiData',{ok:true,networks:await loadWifiNetworks()});}
        catch(e){await emit('air6WifiData',{ok:false,message:e.message});if(e.code)throw e;return;}
      }
      let submitted=false;
      try{
        const section=String(message.section||''),cmd={ '24g':CMD.WIFI_24G,'5g':CMD.WIFI_5G,'6g':CMD.WIFI_6G }[section];
        if(!cmd)throw error('无线频段无效');
        const status=await cgi(CMD.WIFI_STATUS,'GET');
        if(String(status.wifiStatus)!=='1')throw error('Wi-Fi 正在初始化，请稍后再保存');
        const before=await cgi(cmd,'GET',{subcmd:0,base64_key:'1'});
        const patch=message.patch||{};
        const nextSsid=patch.ssid!==undefined?String(patch.ssid):decodeUtf8Base64(before.ssid);
        const nextOpen=patch.enabled!==undefined?(patch.enabled?'1':'0'):String(before.wifiOpen||'1');
        const nextBroadcast=patch.hidden!==undefined?(patch.hidden?'0':'1'):String(before.broadcast||'1');
        const nextKey=patch.password?String(patch.password):decodeUtf8Base64(before.key);
        if(utf8Bytes(nextSsid).length<1||utf8Bytes(nextSsid).length>32)throw error('Wi-Fi 名称须为 1–32 字节');
        if(patch.password&&!/^[\x20-\x7e]{8,63}$/.test(String(patch.password)))throw error('Wi-Fi 密码须为 8–63 位 ASCII 字符');
        const payload={
          subcmd:0,
          wifiOpen:nextOpen,
          broadcast:nextBroadcast,
          ssid:encodeUtf8Base64(nextSsid),
          key:encodeUtf8Base64(nextKey),
          authenticationType:String(before.authenticationType||'3'),
          base64_key:'1',
        };
        if(section==='24g'&&before.wifiIsolate!==undefined)payload.wifiIsolate=String(before.wifiIsolate);
        if(before.wifiSames!==undefined)payload.wifiSames=String(before.wifiSames);
        submitted=true;
        const res=await cgi(cmd,'POST',payload);
        if(!res.success)throw error('Wi-Fi 保存失败');
        const networks=await loadWifiNetworks();
        await emit('air6WifiResult',{ok:true,section,networks,message:'Wi-Fi 设置已应用'});
      }catch(e){
        await emit('air6WifiResult',{ok:false,pending:submitted,message:submitted?'Wi-Fi 已提交但回读未确认，请重连后刷新':'保存失败：'+e.message});
        if(e.code)throw e;
      }
    }

    async function readSmsList(fresh=false){
      if(!fresh&&smsSnapshot&&Date.now()-smsSnapshotAt<2000)return smsSnapshot;
      const [inbox,sent]=await Promise.all([
        cgi(CMD.SMS_LIST,'GET',{page_num:-1,subcmd:0}),
        cgi(CMD.SMS_LIST,'GET',{page_num:-1,subcmd:1}),
      ]);
      const recv=String(inbox.sms_list||'').split(',').filter(Boolean).map(e=>parseSmsEntry(e,false)).filter(Boolean);
      const send=String(sent.sms_list||'').split(',').filter(Boolean).map(e=>parseSmsEntry(e,true)).filter(Boolean);
      smsSnapshot={recv,send,unread:inbox.sms_unread!==undefined?Number(inbox.sms_unread)||0:recv.filter(m=>m.Isopened==='0').length,rawInbox:inbox,rawSent:sent};
      smsSnapshotAt=Date.now();
      return smsSnapshot;
    }

    async function sms(message){
      const type={smsSend:'send',smsDelete:'delete',smsRead:'read'}[message.action];
      const readStates={};
      try{
        if(message.action==='smsSend'){
          const phoneNo=String(message.receiver||'').trim(),text=String(message.msg||'');
          if(!/^\+?[0-9]{3,20}$/.test(phoneNo)||!text||text.length>640)throw error('短信号码或内容无效');
          smsSnapshot=null;
          const res=await cgi(CMD.SMS_SEND,'POST',{phoneNo,content:encodeUtf8Base64(text)});
          const ok=res.success&&String(res.message)==='0';
          await emit('air6SmsResult',{type:'send',ok,message:ok?'短信已发送':'短信发送失败'});
          return;
        }
        const snap=await readSmsList(message.action==='smsBadgeProbe'||message.action==='smsRead'||message.action==='smsDelete');
        for(const r of snap.recv)readStates[r.Index]=r.Isopened;
        if(type==='delete'){
          const recvIds=(message.recv||[]).map(v=>String(v?.Index??v).replace(/^r/,'')).filter(Boolean);
          const sendIds=(message.send||[]).map(v=>String(v?.Index??v).replace(/^s/,'')).filter(Boolean);
          if(!recvIds.length&&!sendIds.length)throw error('请选择要删除的短信');
          smsSnapshot=null;
          if(recvIds.length)await cgi(CMD.SMS_DELETE,'POST',{index:recvIds.join(','),subcmd:0});
          if(sendIds.length)await cgi(CMD.SMS_DELETE,'POST',{index:sendIds.join(','),subcmd:1});
          await emit('air6SmsResult',{type:'delete',ok:true,message:'短信已删除'});return;
        }
        if(type==='read'){
          const recvIds=(message.recv||[]).map(v=>String(v?.Index??v).replace(/^r/,'')).filter(Boolean);
          if(!recvIds.length)return emit('air6SmsResult',{type:'read',ok:true,recv:message.recv||[],readStates,message:'已标记为已读'});
          smsSnapshot=null;
          await cgi(CMD.SMS_LIST,'POST',{index:recvIds.join(',')});
          await emit('air6SmsResult',{type:'read',ok:true,recv:message.recv||[],readStates,message:'已标记为已读'});return;
        }
        if(message.action==='smsBadgeProbe')return emit('smsUpdate',{type:'badge',count:snap.recv.filter(m=>m.Isopened==='0').length});
        if(message.action==='smsList')return emit('smsUpdate',{type:'list',recv_index_list:snap.recv.map(({Index,Isopened})=>({Index,Isopened})),send_index_list:snap.send.map(({Index})=>({Index}))});
        const pick=(items,keys)=>items.filter(m=>(keys||[]).some(k=>String(k?.Index??k)===m.Index));
        return emit('smsUpdate',{type:'get',recv_msg_list:pick(snap.recv,message.recv),send_msg_list:pick(snap.send,message.send)});
      }catch(e){
        if(type)await emit('air6SmsResult',{type,ok:false,recv:message.recv||[],readStates,message:e.message+'；操作未确认，请刷新核对'});
        else await emit('smsUpdate',{type:message.action==='smsGet'?'get':'list',error:e.message});
        if(e.code)throw e;
      }
    }

    async function globalViews(){
      const views={};
      const jobs={
        wifi:async()=>({ok:true,networks:await loadWifiNetworks()}),
        clients:async()=>{const c=await cgi(CMD.CLIENTS,'GET');clientCount=Array.isArray(c.dhcp_list_info)?c.dhcp_list_info.length:0;return {ok:true,rows:leaseDevices(c)};},
        wan:async()=>{const [rt,dhcp]=await Promise.all([cgi(CMD.ROUTER_INFO,'GET'),cgi(CMD.DHCP_INFO,'GET').catch(()=>({}))]);return {ok:true,items:formatWanItems(rt,dhcp)};},
      };
      const results=await Promise.allSettled(Object.entries(jobs).map(async([k,fn])=>{try{views[k]=await fn();}catch(e){views[k]={ok:false,kind:k,message:e.message};throw e;}}));
      await emit('air6GlobalSnapshot',views);
      const failure=results.find(r=>r.status==='rejected'&&['STALE','SESSION_EXPIRED','AUTH_REJECTED'].includes(r.reason.code));
      if(failure)throw failure.reason;
    }

    return {
      async connect(user,password){
        authenticated=false;sessionId='';csrfToken='';staticDevice=null;staticConfig=null;staticAt=0;loopCache=null;loopAt=0;smsSnapshot=null;clientCount=null;clientsAt=0;inflightReads.clear();lastRxBytes=null;lastTxBytes=null;lastSpeedAt=0;
        if(!password)throw error('请输入设备管理密码','VALIDATION');
        const tokRes=await rawCgi(CMD.LOGIN_TOKEN,'GET',{},{unauth:true});
        const loginToken=String(tokRes?.token||'');
        if(!loginToken)throw error('设备未返回登录令牌，请检查连接','PROTOCOL');
        const loginRes=await rawCgi(CMD.LOGIN,'POST',{username:String(user||'root'),passwd:sha256(loginToken+String(password)),token:loginToken},{unauth:true});
        if(!loginRes.success||loginRes.message==='alreadyLogin'||loginRes.login_fail==='fail'||loginRes.login_fail2==='fail'||!loginRes.sessionId){
          let msg='用户名或密码错误';
          if(loginRes.message==='alreadyLogin')msg='已有其他设备登录管理页，请先退出';
          else if(loginRes.login_fail2==='fail'||Number(loginRes.login_time)>0)msg='登录失败次数过多，请等待 '+String(loginRes.login_time||'60')+' 秒后再试';
          else if(loginRes.login_times!==undefined)msg+='（失败次数：'+String(loginRes.login_times)+'）';
          throw error(msg,'AUTH_REJECTED');
        }
        sessionId=String(loginRes.sessionId);
        authenticated=true;
        try{
          await refreshCsrf();
          const data=await this.sample({fresh:true});
          const label=val(data.zltMeta?.boardType,'ZLT X300 GT'),fw=val(data.zltMeta?.fwVersion);
          if(options.onDeviceName)options.onDeviceName(label);
          return {result:0,data:{modelName:label},line:{mode:'zlt',label:label+(fw!=='--'?' · v'+fw:''),detail:label+' · '+fw}};
        }catch(e){
          authenticated=false;sessionId='';csrfToken='';throw e;
        }
      },
      async probe(){
        const res=await cgi(CMD.LOOP,'GET');
        if(!res||res.success===false)throw error('ZLT 会话检查失败','PROTOCOL');
        return true;
      },
      async sample({fresh=false,global=false,smsBadge=false,onOverview}={}){
        const now=Date.now();
        const refreshStatic=fresh||!staticDevice||!staticConfig||now-staticAt>60000;
        const refreshMedium=fresh||!loopCache||now-loopAt>20000||now-clientsAt>20000;
        const secondary=Promise.allSettled([
          global?controlSummary(true):null,
          global?globalViews():null,
          global&&smsBadge?sms({action:'smsBadgeProbe'}):null,
        ]);
        try{
          const [dev,cfg,st,net,rt,loop,cli]=await Promise.all([
            refreshStatic?cgi(CMD.DEVICE_INFO,'GET'):staticDevice,
            refreshStatic?cgi(CMD.CONFIG,'GET'):staticConfig,
            cgi(CMD.STATUS,'GET'),
            cgi(CMD.NETWORK_INFO,'GET'),
            cgi(CMD.ROUTER_INFO,'GET'),
            refreshMedium?cgi(CMD.LOOP,'GET'):loopCache,
            refreshMedium?cgi(CMD.CLIENTS,'GET').catch(()=>null):null,
          ]);
          if(refreshStatic){staticDevice=dev;staticConfig=cfg;staticAt=now;}
          if(refreshMedium){
            loopCache=loop;loopAt=now;
            if(cli&&Array.isArray(cli.dhcp_list_info)){clientCount=cli.dhcp_list_info.length;clientsAt=now;}
          }
          const speed=updateSpeedFromRouter(rt);
          const normalized=normalize({deviceInfo:dev,configData:cfg,status:st,networkInfo:net,routerInfo:rt,loopData:loop,speed,clientCount});
          if(typeof onOverview==='function')await onOverview(normalized);
          const results=await secondary;
          const failure=results.find(r=>r.status==='rejected'&&['STALE','SESSION_EXPIRED','AUTH_REJECTED'].includes(r.reason.code));
          if(failure)throw failure.reason;
          return normalized;
        }finally{await secondary;}
      },
      async speed(){
        const rt=await cgi(CMD.ROUTER_INFO,'GET');
        return updateSpeedFromRouter(rt);
      },
      async action(message){
        responseRequestId=typeof message.requestId==='string'?message.requestId:undefined;
        switch(message.action){
          case 'switchPage':
            if(message.page==='control')return controlSummary();
            if(message.page==='neighbor')return emit('updateData',await this.sample());
            return;
          case 'air6ReadControlSummary':return controlSummary();
          case 'air6ReadControls':
            try{return await controls(message.section);}catch(e){await emit('air6WriteResult',{ok:false,message:e.message});if(e.code)throw e;return;}
          case 'air6SetBands':case 'air6SetRat':case 'air6SetCell':case 'air6SetCells':case 'air6UnlockCell':
            try{await writeControl(message);}catch(e){await emit('air6WriteResult',{ok:false,message:e.message+'；若提交后断线，请先刷新确认，勿连续重试'});}return;
          case 'zltCellScan':
            try{
              const res=await cgi(CMD.CELL_SCAN,'POST',{sccan_pci:'1'},{timeoutMs:45000});
              const rows=[];
              for(const [radio,suffix] of [['lte','_4g'],['nr','_5g']]){
                const pci=String(res['pcid'+suffix]||'').split(','),arfcn=String(res['earfcn'+suffix]||'').split(','),band=String(res['band'+suffix]||'').split(','),rsrp=String(res['rsrp'+suffix]||'').split(','),rsrq=String(res['rsrq'+suffix]||'').split(','),sinr=String(res['sinr'+suffix]||'').split(',');
                pci.forEach((p,i)=>{if(/^\d+$/.test(p))rows.push({rat:radio,pci:p,earfcn:arfcn[i]||'--',band:(radio==='nr'?'N':'B')+(band[i]||'--'),bandSource:'reported',rsrp:rsrp[i]||'--',rsrq:rsrq[i]||'--',sinr:sinr[i]||'--',isCarrier:false,isServing:false});});
              }
              await emit('zltCellScanData',{ok:true,cells:rows});
            }catch(e){await emit('zltCellScanData',{ok:false,message:e.message});if(e.code)throw e;}return;
          case 'air6WifiLoad':case 'air6WifiSave':return wifiAction(message);
          case 'air6Clients':
            try{const c=await cgi(CMD.CLIENTS,'GET');clientCount=Array.isArray(c.dhcp_list_info)?c.dhcp_list_info.length:0;await emit('air6ClientsData',{ok:true,rows:leaseDevices(c)});}
            catch(e){await emit('air6ClientsData',{ok:false,message:e.message});if(e.code)throw e;}return;
          case 'wanInfo':
            try{const [rt,dhcp]=await Promise.all([cgi(CMD.ROUTER_INFO,'GET'),cgi(CMD.DHCP_INFO,'GET').catch(()=>({}))]);await emit('air6WanData',{ok:true,items:formatWanItems(rt,dhcp)});}
            catch(e){await emit('air6WanData',{ok:false,message:e.message});if(e.code)throw e;}return;
          case 'smsList':case 'smsGet':case 'smsBadgeProbe':case 'smsRead':case 'smsSend':case 'smsDelete':return sms(message);
          case 'air6ExtraRead':
            try{
              if(message.kind==='smsconfig'){
                const s=await cgi(CMD.SMS_SETTINGS,'GET');
                return emit('air6ExtraData',{ok:true,kind:'smsconfig',config:{forward_enable:String(s.redirect_sw)==='1',forward_number:String(s.redirect_phone||''),delete_rule:'none'},storage:{used:'--',total:s.maxSize||'200'},storageMode:'ME',zltSmsSettings:s,message:'已读取短信设置（ZLT 短信中心：'+(s.dmCsca||'--')+'）'});
              }
              if(message.kind==='restart'){
                const r=await cgi(CMD.RESTART_SCHED,'GET');
                return emit('air6ExtraData',{ok:true,kind:'restart',restart:r,message:'已读取定时重启配置'});
              }
              if(message.kind==='esim'){
                const esim=await readEsimState();
                return emit('air6ExtraData',{ok:true,kind:'esim',esim,message:'已读取 SIM / eSIM 状态'});
              }
              if(message.kind==='traffic'){
                const t=await cgi(CMD.TRAFFIC,'GET');
                return emit('air6ExtraData',{ok:true,kind:'traffic',traffic:t,message:'已读取流量限制配置'});
              }
              return emit('air6ExtraData',{ok:false,kind:message.kind,message:'ZLT 设备暂不支持此 OpenWrt 设置'});
            }catch(e){await emit('air6ExtraData',{ok:false,kind:message.kind,message:e.message});if(e.code)throw e;return;}
          case 'air6ExtraSave':
            try{
              if(message.kind==='smsconfig'){
                const p=message.patch||{};
                const res=await cgi(CMD.SMS_SETTINGS,'POST',{redirect_sw:p.forward_enable?'1':'0',redirect_phone:String(p.forward_number||'')});
                return emit('air6ExtraData',{ok:!!res.success,kind:'smsconfig',message:res.success?'短信转发设置已保存':'保存失败'});
              }
              if(message.kind==='restart'){
                const r=message.restart||{};
                const res=await cgi(CMD.RESTART_SCHED,'POST',r);
                const after=await cgi(CMD.RESTART_SCHED,'GET').catch(()=>r);
                const ok=!!res.success;
                return emit('air6ExtraData',{ok,kind:'restart',restart:after,message:ok?'定时重启已保存并回读确认':'保存失败'});
              }
              if(message.kind==='sim_switch'){
                const res=await cgi(CMD.SIM_SWITCH,'POST',{current_card_type:String(message.cardType??'0'),sim_auto_change_sw:message.autoSwitch?'1':'0'});
                const esim=await readEsimState().catch(()=>null);
                return emit('air6ExtraData',{ok:!!res.success,kind:'esim',esim,message:res.success?'卡槽设置已提交，请等待网络重新注册':'卡槽切换失败'});
              }
              if(message.kind==='esim_switch'){
                const iccid=String(message.iccid||'').trim();
                if(!iccid)return emit('air6ExtraData',{ok:false,kind:'esim',message:'缺少目标 ICCID'});
                const res=await cgi(CMD.ESIM_LIST,'POST',{command:'switchProfile',ICCID:iccid});
                const esim=await readEsimState().catch(()=>null);
                return emit('air6ExtraData',{ok:!!res.success,kind:'esim',esim,message:res.success?'eSIM 配置已切换，请稍候等待重连':'eSIM 配置切换失败'});
              }
              if(message.kind==='esim_url'){
                const esimUrl=String(message.esimUrl||'').trim();
                if(!esimUrl)return emit('air6ExtraData',{ok:false,kind:'esim',message:'请填写 SM-DP+ / eSIM 服务器地址'});
                const res=await cgi(CMD.ESIM_URL,'POST',{esimUrl});
                const esim=await readEsimState().catch(()=>null);
                return emit('air6ExtraData',{ok:!!res.success,kind:'esim',esim,message:res.success?'eSIM 服务器地址已保存':'保存失败'});
              }
              if(message.kind==='esim_download'){
                const DL_ERR={'-1':'eSIM Download Error: 1200','-2':'eSIM Download Error: 1201','-3':'eSIM Download Error: 1202','-4':'eSIM Download Error: 1203','-5':'eSIM Download Error: 1204','-6':'eSIM Download Error: 120A','-15':'网络错误，请检查联网状态'};
                const res=await cgi(CMD.ESIM_DOWNLOAD,'GET',{},{timeoutMs:45000});
                const ok=String(res.flag)==='1'&&String(res.isSuccess)==='0';
                const errText=DL_ERR[String(res.isSuccess)]||('eSIM 下载失败（代码 '+(res.isSuccess??'--')+'）');
                const esim=await readEsimState().catch(()=>null);
                return emit('air6ExtraData',{ok,kind:'esim',esim,message:ok?'eSIM 下载激活指令成功，请稍候刷新查看状态':errText});
              }
              if(message.kind==='esim_reset'){
                const RST_ERR={'-1':'eSIM ICCID Error: 1200','-2':'eSIM ICCID Error: 1201','-3':'eSIM ICCID Error: 120C','-4':'eSIM ICCID Error: 120C','1':'未找到对应 ICCID 或 AID','2':'Profile 当前非禁用状态','3':'策略不允许此操作','4':'目标 Profile 异常','5':'CAT 忙，请稍后重试','127':'未定义错误'};
                const res=await cgi(CMD.ESIM_RESET,'POST',{},{timeoutMs:30000});
                const ok=String(res.flag)==='1'&&String(res.isSuccess)==='0';
                const errText=RST_ERR[String(res.isSuccess)]||('eSIM 重置失败（代码 '+(res.isSuccess??'--')+'）');
                const esim=await readEsimState().catch(()=>null);
                return emit('air6ExtraData',{ok,kind:'esim',esim,message:ok?'eSIM 已重置':'重置失败：'+errText});
              }
              return emit('air6ExtraData',{ok:false,kind:message.kind,message:'ZLT 设备暂不支持此 OpenWrt 设置'});
            }catch(e){await emit('air6ExtraData',{ok:false,kind:message.kind,message:e.message});if(e.code)throw e;return;}
          case 'air6AdvancedRead':
            try{
              if(message.kind==='antenna'){
                const a=await cgi(CMD.ANTENNA,'GET');
                return emit('air6AdvancedData',{ok:true,kind:'antenna',data:a,message:'已读取天线模式'});
              }
              if(message.kind==='cfun'){
                const loop=await cgi(CMD.LOOP,'GET');
                const mode=String(loop.flightMode)==='1'?'0':'1';
                return emit('air6AdvancedData',{ok:true,kind:'cfun',data:{mode},message:'当前飞行模式：'+(mode==='0'?'开启':'关闭')});
              }
              return emit('air6AdvancedData',{ok:false,kind:message.kind,message:'ZLT 设备请在管理页使用此功能'});
            }catch(e){await emit('air6AdvancedData',{ok:false,kind:message.kind,message:e.message});if(e.code)throw e;return;}
          case 'air6AdvancedSave':
            try{
              if(message.kind==='antenna'){
                const res=await cgi(CMD.ANTENNA,'POST',{subcmd:3,antennaMode:String(message.value||'0')});
                const ok=String(res.flag)==='0'||res.success===true;
                return emit('air6AdvancedData',{ok,kind:'antenna',message:ok?'天线模式已保存':'天线模式保存失败'});
              }
              return emit('air6AdvancedData',{ok:false,kind:message.kind,message:'ZLT 设备暂不支持此修改'});
            }catch(e){await emit('air6AdvancedData',{ok:false,kind:message.kind,message:e.message});if(e.code)throw e;return;}
          case 'air6Ota':
            try{
              const dev=staticDevice||await cgi(CMD.DEVICE_INFO,'GET');
              const cur=val(dev.fake_version,dev.real_fwversion);
              if(message.kind==='check'){
                const res=await cgi(CMD.FOTA_CHECK,'GET');
                const latest=val(res.ver,res.realver,cur);
                const hasNew=latest!=='--'&&cur!=='--'&&latest!==cur;
                return emit('air6OtaData',{ok:true,kind:'check',data:{supported:true,current_version:cur,latest_version:latest,phase:hasNew?'available':'idle',message:hasNew?'发现新固件 '+latest+'，请前往设备 Web 管理页执行升级':'当前已是最新版本'}});
              }
              const fota=await cgi(CMD.FOTA_SETTINGS,'GET').catch(()=>({}));
              return emit('air6OtaData',{ok:true,kind:'status',data:{supported:true,current_version:cur,latest_version:'',phase:'idle',message:'ZLT 固件版本 '+cur+'（FOTA：'+(String(fota.fotaSwitch)==='1'?'开启':'关闭')+'）；点击检查更新查询新版本'}});
            }catch(e){await emit('air6OtaData',{ok:false,kind:message.kind||'status',message:e.message});if(e.code)throw e;return;}
          case 'firmwareCheck':return;
          case 'rebootDevice':
            try{await cgi(CMD.REBOOT,'POST',{rebootType:2},{timeoutMs:30000});await emit('air6RebootResult',{ok:true,message:'重启命令已提交，等待设备恢复'});}
            catch(e){await emit('air6RebootResult',{ok:false,message:'重启结果未确认，请检查设备状态，勿连续提交'});}return;
          case 'sendAtCommand':
            {
              const command=String(message.cmd||'').trim();
              if(!/^AT/i.test(command))return emit('atResult',{ok:false,output:'AT 指令必须以 AT 开头'});
              try{
                const res=await cgi(CMD.AT,'POST',{atInfo:encodeUtf8Base64(command)},{skipTokenRefresh:true});
                if(res.message==='success')await emit('atResult',{ok:true,output:String(res.flag??'')});
                else await emit('atResult',{ok:false,output:String(res.message||'AT 执行失败')});
              }catch(e){await emit('atResult',{ok:false,output:e.message});}
              return;
            }
          case 'getUiPrefs':case 'setUiPrefs':case 'getHomeCards':case 'setHomeCards':case 'speedUnit':case 'smsTab':
            return options.platform.action(message);
          default:
            throw error('ZLT X300 GT 尚未适配此功能，请使用设备 Web 管理页');
        }
      },
      request(){throw error('ZLT X300 GT 不支持烽火 XML 接口');},
      initialize:()=>options.platform.initialize(),
      setReconnect(){},
      controls,
    };
  }

  root.ZltLocal={
    create,detect,normalize,parseHexBands,encodeHexBands,parseBandInput,
    parseMultiCc,parseNeighbors,parseMemory,parseSmsEntry,
    decodeUtf8Base64,encodeUtf8Base64,sha256,leaseDevices,
    RAT_OPTIONS,RAT_LABELS,CMD,
  };
  if(typeof module!=='undefined')module.exports=root.ZltLocal;
})(globalThis);
