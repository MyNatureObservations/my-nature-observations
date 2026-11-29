<script lang="ts">
 import {onMount} from "svelte";
 import {invoke} from "@tauri-apps/api/core";
 import {language} from "$lib/language.svelte";
 import {makeBirdReader,type BirdList} from "$lib/birds";
 import type {Question} from "$lib/bird-explorer";
 import BirdExplorer from "$lib/components/BirdExplorer.svelte";
 import * as m from "$lib/paraglide/messages.js";

 let lists=$state<BirdList[]>([]);
 let status=$state<"loading"|"ready"|"disabled"|"error">("loading");
 let question=$state<Question|null>(null);
 let selectedKey=$state("");
 let returnKey=$state("");
 let speciesKey=$state("");
 const options=$derived({locale:language.current});
 export const snapshot={
  capture:()=>({question,selectedKey,returnKey,speciesKey}),
  restore:(value:{question:Question|null;selectedKey:string;returnKey:string;speciesKey:string})=>{
   question=value.question;selectedKey=value.selectedKey;returnKey=value.returnKey;speciesKey=value.speciesKey;
  },
 };
 onMount(()=>{
  let revision=0;
  const read=makeBirdReader();
  async function load(){
   const request=++revision;
   status="loading";
   lists=[];
   try{
    const available=await invoke<boolean>("bird_observations_available");
    if(request!==revision)return;
    if(!available){status="disabled";return;}
    const {generation}=await invoke<{generation:number}>("new_journal_session");
    const result=await read<BirdList[]>("read_bird_lists",{generation});
    if(request!==revision)return;
    lists=result.data;status="ready";
   }catch{if(request===revision)status="error";}
  }
  function journalChanged(){
   question=null;selectedKey="";returnKey="";speciesKey="";
   void load();
  }
  window.addEventListener("mno:journal-changed",journalChanged);
  window.addEventListener("mno:bird-module-changed",load);
  void load();
  return ()=>{
   revision++;
   window.removeEventListener("mno:journal-changed",journalChanged);
   window.removeEventListener("mno:bird-module-changed",load);
  };
 });
</script>
<svelte:head><title>{m.explore_title({},options)} — MNO</title></svelte:head>
<main class="focus-surface">
 <a href="/observations">← {m.bird_overview({},options)}</a>
 <h1>{m.explore_title({},options)}</h1>
 {#if status==="ready"}<BirdExplorer {lists} locale={language.current} bind:question bind:selectedKey bind:returnKey bind:speciesKey/>
 {:else if status==="disabled"}<p>{m.bird_unavailable({},options)}</p>
 {:else if status==="error"}<p role="alert">{m.bird_load_failed({},options)}</p>
 {:else}<p role="status">{m.bird_loading({},options)}</p>{/if}
</main>
<style>
 main{max-width:824px;margin:0 auto;padding:24px clamp(16px,5vw,32px) 60px;color:var(--text,#343530);font:17px/1.5 Georgia,serif}
 h1{font:normal 28px/1.3 Georgia,serif;margin:14px 0 18px}
 a{color:#435b47;font:13px system-ui}
 a:focus-visible{outline:2px solid var(--mno-focus-color, #607862);outline-offset:-2px}
</style>
