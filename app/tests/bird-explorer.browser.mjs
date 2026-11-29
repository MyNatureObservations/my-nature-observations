// Explicit rendered check: node --test tests/bird-explorer.browser.mjs
import assert from 'node:assert/strict';
import test from 'node:test';
import {spawn} from 'node:child_process';
import {mkdtemp,readFile,rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {createServer} from 'vite';
import {svelte} from '@sveltejs/vite-plugin-svelte';
const root=fileURLToPath(new URL('..',import.meta.url));
test('observation explorer reads visits, updates questions and restores keyboard context',async t=>{
 const modules={
  'explorer-api':`
   const row=(speciesId,count,english='Eurasian Blue Tit',scientific='Cyanistes caeruleus')=>({speciesId,taxonomyVersion:speciesId?'AviList v2026':'',english,swedish:speciesId?(scientific==='Anas platyrhynchos'?'Gräsand':'Blåmes'):null,scientific,count});
   const place={id:'local',name:'Lake',latitude:59,longitude:18};
   const visits=[
    {id:'manual',visitDate:'2026-04-11',place,rows:[row('avibase-9BE53D34','2'),row('avibase-example','1','Mallard','Anas platyrhynchos')]},
    {id:'imported',visitDate:'2026-04-12',place:{...place,id:'ebird:L1',name:'South Lake'},source:{rows:[
     {fields:{'Scientific Name':'Cyanistes caeruleus','Common Name':'Blåmes',Count:'X'}},
     {fields:{'Scientific Name':'Paridae sp.','Common Name':'Tit sp.',Count:'X'}},
    ]},rows:[row('','X','Blåmes'),row('','X','Tit sp.','Paridae sp.')]},
   ];
   export async function invoke(command){
    (window.calls??=[]).push(command);
    if(command==='bird_observations_available')return !window.moduleOff;
    if(command==='new_journal_session')return {generation:1};
    if(command==='read_bird_lists')return {generation:1,data:visits};
    throw Error(command);
   }`,
  'bird-main':`import '${root}/src/lib/keyboard-focus.css';import {mount,unmount} from 'svelte';import {language} from '${root}/src/lib/language.svelte.ts';
   import Explorer from '${root}/src/routes/observations/explore/+page.svelte';
   language.current=new URLSearchParams(location.search).get('locale')??'en';
   window.moduleOff=new URLSearchParams(location.search).has('off');
   const target=document.getElementById('app');
   let page=mount(Explorer,{target});
   window.returnWithExplorerSnapshot=async()=>{
    const state=JSON.parse(JSON.stringify(page.snapshot.capture()));
    await unmount(page);
    page=mount(Explorer,{target});
    page.snapshot.restore(state);
   };`,
 };
 const server=await createServer({root,configFile:false,logLevel:'error',plugins:[{name:'bird-explorer-test',resolveId(id){if(id in modules)return '\0'+id;},load(id){if(id.startsWith('\0'))return modules[id.slice(1)];},configureServer(server){server.middlewares.use('/bird-explorer-test',(_request,response)=>{response.setHeader('Content-Type','text/html');response.end('<!doctype html><meta charset="utf-8"><div id="app"></div><script type="module" src="/@id/__x00__bird-main"></script>');});}},svelte({configFile:false})],resolve:{alias:[{find:'@tauri-apps/api/core',replacement:'explorer-api'},{find:'$lib',replacement:root+'/src/lib'}]},server:{host:'127.0.0.1',port:0,fs:{allow:[root]}}});
 t.after(()=>server.close());await server.listen();
 const directory=await mkdtemp(join(tmpdir(),'mno-bird-explorer-'));
 const binary=process.env.CHROME_BINARY??(process.platform==='darwin'?'/Applications/Google Chrome.app/Contents/MacOS/Google Chrome':'/usr/bin/google-chrome');
 const chrome=spawn(binary,['--headless=new','--disable-gpu','--no-first-run','--disable-background-networking','--remote-debugging-port=0',`--user-data-dir=${directory}`,'about:blank'],{stdio:'ignore'});
 let launchError;chrome.on('error',error=>launchError=error);const closed=new Promise(r=>chrome.once('close',r));
 t.after(async()=>{chrome.kill();await closed;await rm(directory,{recursive:true,force:true});});
 let port;const end=Date.now()+15000;
 while(!port){if(launchError)throw launchError;if(Date.now()>end)throw Error('Chrome failed to start');try{port=(await readFile(join(directory,'DevToolsActivePort'),'utf8')).split('\n')[0];}catch{await new Promise(r=>setTimeout(r,25));}}
 const target=await(await fetch(`http://127.0.0.1:${port}/json/new?about:blank`,{method:'PUT'})).json();
 const socket=new WebSocket(target.webSocketDebuggerUrl);await new Promise((r,j)=>{socket.onopen=r;socket.onerror=j;});t.after(()=>socket.close());
 let sequence=0;const pending=new Map();socket.onmessage=event=>{const m=JSON.parse(event.data);if(m.id){const p=pending.get(m.id);pending.delete(m.id);m.error?p.reject(Error(JSON.stringify(m.error))):p.resolve(m.result);}};
 const send=(method,params={})=>new Promise((resolve,reject)=>{const id=++sequence;pending.set(id,{resolve,reject});socket.send(JSON.stringify({id,method,params}));});
 const evaluate=async expression=>{const result=await send('Runtime.evaluate',{expression,awaitPromise:true,returnByValue:true});assert.equal(result.exceptionDetails,undefined,JSON.stringify(result.exceptionDetails));return result.result.value;};
 const wait=condition=>evaluate(`new Promise((resolve,reject)=>{const end=performance.now()+15000;function check(){if(${condition})resolve(true);else if(performance.now()>end)reject(Error('Form readiness timed out'));else requestAnimationFrame(check);}check();})`);

 const key=async (key,code,n)=>{
  for(const type of ['keyDown','keyUp'])await send('Input.dispatchKeyEvent',{type,key,code,windowsVirtualKeyCode:n,...(type==='keyDown'&&key==='Enter'?{text:'\r'}:{})});
 };
 const select=(index,value)=>evaluate(`{const node=document.querySelectorAll('select')[${index}];node.value=${JSON.stringify(value)};node.dispatchEvent(new Event('change',{bubbles:true}));}`);
 const navigate=async (query)=>await send('Page.navigate',{url:`http://127.0.0.1:${server.httpServer.address().port}/bird-explorer-test?${query}`});
 await send('Page.enable');
 for(const [locale,width] of [['sv',340],['sv',900],['en',340],['en',900]]){
  await send('Emulation.setDeviceMetricsOverride',{width,height:900,deviceScaleFactor:1,mobile:false});
  await navigate('locale='+locale);
  await wait('document.querySelectorAll(".suggestions button").length===4');
  await evaluate('document.querySelector("main a").focus()');
  await key('Tab','Tab',9);await key('Enter','Enter',13);
  assert.equal(await evaluate('document.activeElement.tagName'),'H2');
  assert.equal(await evaluate('document.querySelector(".life-total").textContent'),locale==='sv'?'Antal arter: 3':'Species count: 3');
  assert.equal(await evaluate('document.querySelector(".counting summary").textContent'),locale==='sv'?'Så räknas resultatet':'How these results are counted');
  await evaluate('document.querySelector(".counting summary").click()');
  assert.match(await evaluate('document.querySelector(".counting").innerText'),locale==='sv'?/vetenskapliga namn.*rapporteringsformer/s:/scientific.name.*reporting forms/s);
  assert.match(await evaluate('document.querySelector(".counting").innerText'),locale==='sv'?/delning eller sammanslagning/:/split or lump/);
  await evaluate('document.querySelector(".counting summary").click()');
  assert.equal(await evaluate('document.querySelector(".editor").open'),false);
  assert.equal(await evaluate('document.querySelectorAll(".results .result").length'),3);
  await evaluate('document.querySelector(".search input").value="Paridae";document.querySelector(".search input").dispatchEvent(new Event("input",{bubbles:true}));');
  assert.equal(await evaluate('document.querySelectorAll(".results .result").length'),1);
  assert.match(await evaluate('document.querySelector(".results .result").textContent'),/Tit sp\./);
  await evaluate('document.querySelector(".results .result").focus()');await key('Enter','Enter',13);
  assert.equal(await evaluate('document.activeElement.tagName'),'H2');
  assert.equal(await evaluate('document.querySelector(".visits a").getAttribute("href")'),'/observations/imported');
  await evaluate('document.querySelector("main section>button").focus()');await key('Enter','Enter',13);
  assert.equal(await evaluate('document.activeElement.classList.contains("result")'),true);
  assert.equal(await evaluate('document.querySelector(".search input").value'),'Paridae');
  await evaluate('document.querySelector(".search input").value="";document.querySelector(".search input").dispatchEvent(new Event("input",{bubbles:true}));');
  await evaluate('document.querySelector(".display button:last-child").focus()');await key('Enter','Enter',13);
  assert.equal(await evaluate('document.querySelectorAll(".period-results .track").length'),1);
  await evaluate('document.querySelector(".period-results .result").focus()');await key('Enter','Enter',13);
  assert.equal(await evaluate('document.querySelectorAll("main section ul .result").length'),3);
  await evaluate('document.querySelector("main section>button").focus()');await key('Enter','Enter',13);
  assert.equal(await evaluate('document.activeElement.closest(".period-results")!==null'),true);
  assert.deepEqual(await evaluate('(()=>{const s=getComputedStyle(document.activeElement);return [s.outlineStyle,s.outlineOffset,s.borderRadius]})()'),['solid','-2px','6px']);
  assert.equal(await evaluate('document.querySelector(".display button:last-child").ariaPressed'),'true');
  await evaluate('document.querySelector(".editor summary").click()');
  await select(3,'2026');await select(4,'ebird:L1');
  await select(5,'ebird');
  assert.match(await evaluate('document.querySelector(".life-total").textContent'),/[: ]2$/);
  await select(5,'');
  assert.deepEqual(await evaluate('[...document.querySelectorAll("select")].slice(3).map(e=>e.value)'),['2026','ebird:L1','']);
  assert.match(await evaluate('document.querySelector(".life-total").textContent'),/[: ]2$/);
  await evaluate('document.querySelector(".period-results .result").click()');
  await evaluate('document.querySelector("main section ul .result").click()');
  assert.equal(await evaluate('document.querySelector(".visits a").getAttribute("href")'),'/observations/imported');
  await evaluate('window.returnWithExplorerSnapshot()');
  await wait('document.querySelector(".visits a")?.getAttribute("href")==="/observations/imported"');
  assert.equal(await evaluate('document.activeElement.tagName'),'H2');
  await evaluate('document.querySelector("main section>button").click()');
  assert.equal(await evaluate('document.activeElement.classList.contains("result")'),true);
  await evaluate('document.querySelector("main section>button").click()');
  assert.equal(await evaluate('document.activeElement.closest(".period-results")!==null'),true);
  assert.deepEqual(await evaluate('(()=>{const s=getComputedStyle(document.activeElement);return [s.outlineStyle,s.outlineOffset,s.borderRadius]})()'),['solid','-2px','6px']);
  assert.equal(await evaluate('document.querySelector(".display button:last-child").ariaPressed'),'true');
  await evaluate('document.querySelector(".editor summary").click()');
  assert.deepEqual(await evaluate('[...document.querySelectorAll("select")].slice(3).map(e=>e.value)'),['2026','ebird:L1','']);
  assert.equal(await evaluate('document.documentElement.scrollWidth<=innerWidth'),true);
  assert.deepEqual(await evaluate('[...new Set(window.calls)].sort()'),['bird_observations_available','new_journal_session','read_bird_lists']);
 }
 await navigate('off');
 await wait('window.calls?.includes("bird_observations_available") && !document.querySelector("[role=status]")');
 assert.deepEqual(await evaluate('window.calls'),['bird_observations_available']);
 assert.equal(await evaluate('document.querySelector(".suggestions")===null'),true);
});
