<script lang="ts">
 import {tick} from "svelte";
 import {capitalizeCommonName,formatBirdDate} from "$lib/bird-names";
 import {birdHref,groupBirdVisits,speciesLabel,type BirdList} from "$lib/birds";
 import {custom,dimensions,explore,sighting,visitSource,type Dimension,type Question,type Result} from "$lib/bird-explorer";
 import BirdVisitPreview from "$lib/components/BirdVisitPreview.svelte";
 import * as m from "$lib/paraglide/messages.js";

 let {lists,locale,question=$bindable(),selectedKey=$bindable(),returnKey=$bindable(),speciesKey=$bindable()}:{
  lists:BirdList[];locale:"en"|"sv";question:Question|null;selectedKey:string;returnKey:string;speciesKey:string;
 }=$props();
 const options=$derived({locale});
 const places=$derived([...new Map(lists.map(visit=>[visit.place.id,visit])).values()]
  .sort((a,b)=>a.place.name.localeCompare(b.place.name,locale)||a.place.id.localeCompare(b.place.id)));
 const years=$derived([...new Set(lists.map(visit=>visit.visitDate.slice(0,4)))].sort().reverse());
 const result=$derived(explore(lists,question??custom));
 const life=$derived(question?.measure==="species" && !question.group);
 const comparison=$derived(life&&question?.period
  ?explore(lists,{...question,measure:"unique",group:question.period,second:""}).results:[]);
 const selected=$derived([...result.results,...comparison].find(row=>row.key===selectedKey));
 const selectedSpecies=$derived(selected?.children?.find(row=>row.key===speciesKey));
 const shown=$derived(selectedSpecies??selected);
 const children=$derived([...selected?.children??[]].sort((a,b)=>rowLabel(a).localeCompare(rowLabel(b),locale)));
 const maximum=$derived((life?comparison:result.results).reduce((max,row)=>Math.max(max,row.value??0),1));
 const measures=$derived({
  visits:m.explore_visits({},options),unique:m.explore_name_total({},options),
  species:m.explore_name_list({},options),places:m.explore_places({},options)
 });
 const labels=$derived({
  month:m.explore_month({},options),year:m.explore_year({},options),
  place:m.explore_place({},options),source:m.explore_source({},options)
 });
 const presets=$derived([
  {label:m.explore_life_list({},options),question:{...custom,measure:"species"} as Question},
  {label:m.explore_over_time({},options),question:{...custom,group:"year",display:"chart"} as Question},
  {label:m.explore_start_places({},options),question:{...custom,measure:"places"} as Question},
  {label:m.explore_custom({},options),question:custom},
 ]);
 let builder=$state<HTMLHeadingElement>();
 let evidence=$state<HTMLHeadingElement>();
 let body=$state<HTMLElement>();

 function sourceName(value:string){
  return value==="ebird"?"eBird":m.explore_manual({},options);
 }
 function placeName(id:string){
  const visit=places.find(visit=>visit.place.id===id);
  if(!visit)return id;
  return visit.source?`${visit.place.name} · eBird`:visit.place.name;
 }
 function groupLabel(dimension:Dimension,value:string){
  if(dimension==="place")return placeName(value);
  if(dimension==="source")return sourceName(value);
  if(dimension==="month")return new Intl.DateTimeFormat(locale,{month:"long",year:"numeric",timeZone:"UTC"}).format(new Date(`${value}-01T12:00:00Z`));
  return value;
 }
 function visitCount(count:number){
  return count===1?m.explore_visit_one({},options):m.explore_visit_count({count},options);
 }
 function nameCount(count:number){
  return m.explore_scientific_count({count},options);
 }
 function taxonLabel(row:Result){
  const taxon=row.taxon;
  if(!taxon)return "";
  return taxon.manual?capitalizeCommonName(speciesLabel(taxon.manual,locale),locale):taxon.common||taxon.scientific;
 }
 function rowLabel(row:Result){
  return [...row.parts.map(([d,v])=>groupLabel(d,v)),...(row.taxon?[taxonLabel(row)]:[])].join(" · ")||m.explore_all({},options);
 }
 const ordered=$derived([...result.results].sort((a,b)=>{
  for(let i=0;i<a.parts.length;i++){
   const [d,x]=a.parts[i],y=b.parts[i][1];
   const order=d==="month"||d==="year"?x.localeCompare(y):groupLabel(d,x).localeCompare(groupLabel(d,y),locale)||x.localeCompare(y);
   if(order)return order;
  }
  return rowLabel(a).localeCompare(rowLabel(b),locale)||a.key.localeCompare(b.key);
 }));
 const visibleRows=$derived(ordered.filter(row=>{
  const query=question?.search?.trim().toLocaleLowerCase(locale)??"";
  return !life||!query||[taxonLabel(row),row.taxon?.scientific??"",...row.taxon?.originals??[],...row.taxon?.commonNames??[]]
   .some(name=>name.toLocaleLowerCase(locale).includes(query));
 }));
 const periodRows=$derived([...comparison].sort((a,b)=>a.parts[0][1].localeCompare(b.parts[0][1])));
 const heading=$derived(question?(question.group?question.second
  ?m.explore_by_two({measure:measures[question.measure],first:labels[question.group].toLocaleLowerCase(locale),second:labels[question.second].toLocaleLowerCase(locale)},options)
  :m.explore_by({measure:measures[question.measure],group:labels[question.group].toLocaleLowerCase(locale)},options)
  :measures[question.measure]):"");
 const filters=$derived(question?[
  question.year,question.place?placeName(question.place):"",question.source?sourceName(question.source):""
 ].filter(Boolean).join(" · "):"");

 async function start(value:Question){
  question={...value};selectedKey="";returnKey="";speciesKey="";
  await tick();builder?.focus();
 }
 function update<K extends keyof Question>(key:K,value:Question[K]){
  if(!question)return;
  const next={...question,[key]:value};
  if(!next.group||next.group===next.second)next.second="";
  question=next;
 }
 async function open(row:Result){
  selectedKey=row.key;returnKey=row.key;speciesKey="";
  await tick();evidence?.focus();
 }
 async function back(){
  const key=speciesKey||returnKey;
  if(speciesKey)speciesKey="";
  else selectedKey="";
  await tick();
  const button=[...body?.querySelectorAll<HTMLButtonElement>("[data-result]")??[]].find(node=>node.dataset.result===key);
  (button??builder)?.focus();
 }
 $effect(()=>{
  if(shown&&evidence) evidence.focus();
 });
</script>

{#snippet speciesRow(row:Result, grouped:boolean)}
 {@const visit=sighting(row.visits,question?.seen??"first")}
 <li><button type="button" class="result" data-result={row.key}
  onclick={()=>{if(grouped)speciesKey=row.key;else void open(row);}}>
  <span><strong>{taxonLabel(row)}</strong>
   {#if row.taxon}<small><i>{row.taxon.scientific}</i></small>
    {#if row.taxon.form}<small>{m.explore_reporting_form({},options)}</small>
    {:else if row.taxon.unverified}<small>{m.explore_scope_unverified({},options)}</small>{/if}
   {/if}
   {#if !grouped && row.parts.length}<small>{row.parts.map(([d,v])=>groupLabel(d,v)).join(" · ")}</small>{/if}
   {#if life}
    {#each ["first","last"] as order}
     {@const seen=sighting(row.visits,order as Question["seen"])}
     {#if seen}<small>{order==="first"?m.explore_first({},options):m.explore_last({},options)}: {formatBirdDate(seen.visitDate,locale)} · {seen.place.name}</small>{/if}
    {/each}
   {:else if visit}<small>{formatBirdDate(visit.visitDate,locale)} · {visit.place.name}</small>{/if}
  </span>
  <span>{m.explore_open({},options)} <span aria-hidden="true">›</span></span>
 </button></li>
{/snippet}
{#snippet sightingControls()}
 <div class="display" role="group" aria-label={m.explore_sighting({},options)}>
  <button type="button" aria-pressed={question?.seen==="first"} onclick={()=>update("seen","first")}>{m.explore_first({},options)}</button>
  <button type="button" aria-pressed={question?.seen==="last"} onclick={()=>update("seen","last")}>{m.explore_last({},options)}</button>
 </div>
{/snippet}
{#snippet countingDetails()}
 <details class="counting"><summary>{m.explore_counting_details({},options)}</summary>
  <p>{m.explore_name_rule({},options)}</p>
  <p>{m.explore_scope_rule({},options)}</p>
  <p>{m.explore_name_examples({},options)}</p>
 </details>
{/snippet}
{#snippet groupRow(row:Result, bars:boolean)}
 <li>
  <button type="button" class="result" data-result={row.key} onclick={()=>open(row)}>
   <span>{rowLabel(row)}</span>
   <span>{question?.measure==="visits"?visitCount(row.value??0):nameCount(row.value??0)} <span aria-hidden="true">›</span></span>
  </button>
  {#if bars}<div class="track" aria-hidden="true"><span style:width={`${100*(row.value??0)/maximum}%`}></span></div>{/if}
 </li>
{/snippet}
<section bind:this={body}>
 {#if shown}
  <button type="button" onclick={back}>← {speciesKey?m.explore_back_species({},options):m.explore_back({},options)}</button>
  <h2 tabindex="-1" bind:this={evidence}>{rowLabel(shown)}</h2>
  {#if shown.children}
   <p>{nameCount(shown.children.length)}</p>
   {#if children.length}{@render sightingControls()}
    <ul>{#each children as row (row.key)}{@render speciesRow(row,true)}{/each}</ul>
   {:else}<p>{m.explore_no_results({},options)}</p>{/if}
   {@render countingDetails()}
   <details><summary>{m.explore_behind({},options)}</summary>
    <ul class="visits">{#each groupBirdVisits(shown.visits).flatMap(group=>group.visits) as visit (visit.id)}
     <li><BirdVisitPreview list={visit} {locale} href={birdHref(null,visit.id)}/></li>
    {/each}</ul>
   </details>
  {:else}
  <p>{m.explore_behind({},options)}</p>
  {#if shown.taxon}<p><i>{shown.taxon.originals.join(" · ")}</i></p>{/if}
  <ul class="visits">
   {#each groupBirdVisits(shown.visits).flatMap(group=>group.visits) as visit (visit.id)}
    <li><BirdVisitPreview list={visit} {locale} href={birdHref(null,visit.id)}/>
     <small>{sourceName(visitSource(visit))}</small>
    </li>
   {/each}
  </ul>
  {/if}
 {:else}
  <div class="suggestions">
   {#each presets as preset}
    <button type="button" onclick={()=>start(preset.question)}>{preset.label}</button>
   {/each}
  </div>
  {#if question}
   {#if life}
    <h2 class="life-total" tabindex="-1" bind:this={builder}>{m.explore_life_total({count:result.nameCount},options)}</h2>
    <p>{question.year||m.explore_all_years({},options)} · {question.place?placeName(question.place):m.explore_all_places({},options)} · {question.source?sourceName(question.source):m.explore_all_sources({},options)}</p>
    <div class="display" role="group" aria-label={m.explore_period_view({},options)}>
     <button type="button" aria-pressed={!question.period} onclick={()=>update("period","")}>{m.explore_total({},options)}</button>
     <button type="button" aria-pressed={question.period==="year"} onclick={()=>update("period","year")}>{m.explore_by_year({},options)}</button>
     <button type="button" aria-pressed={question.period==="month"} onclick={()=>update("period","month")}>{m.explore_by_month({},options)}</button>
    </div>
    {#if question.period}
     <p>{m.explore_names_nonadditive({},options)}</p>
     <ul class="period-results">{#each periodRows as row (row.key)}{@render groupRow(row,true)}{/each}</ul>
    {/if}
   {:else}<h2 tabindex="-1" bind:this={builder}>{m.explore_question({},options)}</h2>{/if}
   <details class="editor" open={!life}><summary>{m.explore_edit_question({},options)}</summary>
   <fieldset><legend>{m.explore_shape({},options)}</legend><div class="controls">
    <label>{m.explore_measure({},options)}
     <select value={question.measure} onchange={e=>update("measure",e.currentTarget.value as Question["measure"])}>
      {#each Object.entries(measures) as [key,label]}<option value={key}>{label}</option>{/each}
     </select>
    </label>
    <label>{m.explore_group({},options)}
     <select value={question.group} onchange={e=>update("group",e.currentTarget.value as Question["group"])}>
      <option value="">{m.explore_none({},options)}</option>
      {#each dimensions as d}<option value={d}>{labels[d]}</option>{/each}
     </select>
    </label>
    <label>{m.explore_second({},options)}
     <select value={question.second} disabled={!question.group} onchange={e=>update("second",e.currentTarget.value as Question["second"])}>
      <option value="">{m.explore_none({},options)}</option>
      {#each dimensions.filter(d=>d!==question?.group) as d}<option value={d}>{labels[d]}</option>{/each}
     </select>
    </label>
   </div></fieldset>
   <fieldset><legend>{m.explore_filters({},options)}</legend><div class="controls">
    <label>{labels.year}<select value={question.year} onchange={e=>update("year",e.currentTarget.value)}>
     <option value="">{m.explore_all({},options)}</option>
     {#each years as year}<option value={year}>{year}</option>{/each}
    </select></label>
    <label>{labels.place}<select value={question.place} onchange={e=>update("place",e.currentTarget.value)}>
     <option value="">{m.explore_all({},options)}</option>
     {#each places as visit (visit.place.id)}<option value={visit.place.id}>{placeName(visit.place.id)}</option>{/each}
    </select></label>
    <label>{labels.source}<select value={question.source} onchange={e=>update("source",e.currentTarget.value)}>
     <option value="">{m.explore_all({},options)}</option>
     <option value="manual">{sourceName("manual")}</option><option value="ebird">eBird</option>
    </select></label>
   </div></fieldset>
   </details>
   {#if life}
    {@render countingDetails()}
    <h2>{m.explore_life_list({},options)}</h2>
    <label class="search">{m.explore_search_names({},options)}
     <input type="search" value={question.search??""} oninput={e=>update("search",e.currentTarget.value)}/>
    </label>
   {:else}
    <h2 class="result-heading">{heading}{#if filters}<small> · {filters}</small>{/if}</h2>
    {#if (question.measure==="unique"||question.measure==="visits") && ordered.length}
     <div class="display">
      <button type="button" aria-pressed={question.display==="chart"} onclick={()=>update("display","chart")}>{m.explore_chart({},options)}</button>
      <button type="button" aria-pressed={question.display==="list"} onclick={()=>update("display","list")}>{m.explore_list({},options)}</button>
     </div>
    {/if}
    <p class="totals" role="status">
     {#if question.measure==="places"}<span>{m.explore_place_count({count:result.placeCount},options)}</span>{/if}
     {#if question.measure!=="visits"}<span>{nameCount(result.nameCount)}</span>{/if}
     <span>{visitCount(result.visits.length)}</span>
    </p>
    {#if question.measure!=="visits"}{@render countingDetails()}{/if}
    {#if question.measure==="unique" && question.group}<p>{m.explore_names_nonadditive({},options)}</p>{/if}
    {#if question.measure==="species" && ordered.length}{@render sightingControls()}{/if}
   {/if}
   {#if !visibleRows.length}<p>{m.explore_no_results({},options)}</p>{/if}
   <ul class="results">
    {#each visibleRows as row (row.key)}
     {#if row.taxon}{@render speciesRow(row,false)}{:else}
      {@render groupRow(row,question.measure!=="places" && question.display==="chart")}
     {/if}
    {/each}
   </ul>
  {/if}
 {/if}
</section>

<style>
 section{font:14px/1.5 system-ui;color:var(--text,#343530)}
 h2{font:normal 23px/1.3 Georgia,serif;margin:24px 0 12px}
 h2 small{font:inherit;color:#60675d}
 .controls,.suggestions{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,170px),1fr));gap:10px}
 fieldset{border:0;padding:0;margin:0 0 16px;min-width:0}
 label{display:grid;gap:4px;min-width:0}
 legend{padding:0 0 6px;color:#60675d}
 select,button,input{font:inherit;min-height:42px;border:1px solid #bcc8b9;border-radius:6px;padding:6px 10px;color:#435b47;background:transparent}
 select{width:100%;min-width:0}
 button{cursor:pointer}
 button:hover,button[aria-pressed="true"]{background:#eef1eb}
 :is(button,select,input,summary):focus-visible{outline:2px solid var(--mno-focus-color, #607862);outline-offset:-2px}
 .suggestions button{text-align:left}
 .display{display:flex;gap:6px;margin-bottom:10px}
 ul{list-style:none;padding:0}
 li{border-bottom:1px solid #dce0d6;padding:5px 0}
 .result{display:flex;justify-content:space-between;gap:4px 12px;flex-wrap:wrap;width:100%;text-align:left;border:0}
 .result small{display:block;color:#60675d}
 .result strong{font-weight:600}
 .result span{overflow-wrap:anywhere}
 .track{background:#eef1eb;border-radius:4px;height:7px;margin:0 10px 5px}
 .track span{display:block;height:100%;background:#638373;border-radius:4px}
 .totals{display:flex;flex-wrap:wrap;align-items:baseline;gap:4px 12px}
 .life-total{font-size:clamp(27px,5vw,40px);margin-bottom:6px}
 .display{flex-wrap:wrap}
 .editor{margin:12px 0 18px}
 .editor summary{cursor:pointer;color:#435b47;margin-bottom:9px}
 .search{max-width:25rem;margin-bottom:10px}
 .counting{margin:10px 0;color:#60675d}
 .counting summary{cursor:pointer;color:#435b47}
 .counting summary:focus-visible{outline:2px solid var(--mno-focus-color, #607862);outline-offset:-2px}
 .counting p{margin:6px 0}
 .visits small{display:block;padding:0 4px 5px;color:#60675d}
</style>
