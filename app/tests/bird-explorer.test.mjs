import assert from "node:assert/strict";
import test from "node:test";
import {custom, explore, sighting} from "../src/lib/bird-explorer.ts";

const row = (scientific, english, count="1", speciesId="") => ({
  scientific, english, count, speciesId, taxonomyVersion:speciesId?"AviList v2026":"",
});
const visit = (id,date,place,rows,imported=false) => ({
  id,visitDate:date,place:{id:place,name:place},rows,
  source:imported?{rows:rows.map(r=>({fields:{"Scientific Name":r.scientific,"Common Name":r.english}}))}:undefined,
});
const own=visit("manual","2026-04-10","Lake",[
  row("Cyanistes caeruleus","Eurasian Blue Tit","2","avibase-9BE53D34"),
  row("Nannus troglodytes","Eurasian Wren","1","avibase-AF700208"),
]);
const imported=visit("imported","2026-04-12","South Lake",[
  row(" cyanistes  CAERULEUS ","Blåmes","X"),
  row("Troglodytes troglodytes","Gärdsmyg"),
  row("Corvus cornix","Gråkråka"),
  row("Columba livia (Feral Pigeon)","Stadsduva"),
],true);
const later=visit("later","2026-05-15","Hill",[
  row("Cyanistes caeruleus","Blue Tit"),row("Corvus corone","Kråka"),
],true);
const all=[own,own,imported,later];

test("the unified life list groups scientific names and reviewed aliases while preserving original evidence",()=>{
  const original=JSON.stringify(all);
  const result=explore(all,{...custom,measure:"species"});
  assert.equal(result.nameCount,5);
  assert.equal(result.results.length,5);
  const blue=result.results.find(r=>r.taxon.key==="cyanistes caeruleus");
  assert.deepEqual(blue.visits.map(v=>v.id),["manual","imported","later"]);
  assert.equal(blue.taxon.unverified,false);
  assert.deepEqual(blue.taxon.commonNames,["Eurasian Blue Tit","Blåmes","Blue Tit"]);
  assert.equal(sighting(blue.visits,"first").place.name,"Lake");
  assert.equal(sighting(blue.visits,"last").place.name,"Hill");
  const wren=result.results.find(r=>r.taxon.key==="nannus troglodytes");
  assert.deepEqual(wren.taxon.originals,["Nannus troglodytes","Troglodytes troglodytes"]);
  assert.deepEqual(wren.visits.map(v=>v.id),["manual","imported"]);
  assert.equal(result.results.find(r=>r.taxon.key==="columba livia (feral pigeon)").taxon.form,true);
  assert.equal(result.results.find(r=>r.taxon.key==="corvus cornix").taxon.unverified,true);
  assert.ok(result.results.some(r=>r.taxon.key==="corvus corone"));
  assert.equal(JSON.stringify(all),original);
});

test("matching names after a split stay one name group with an unverified species-scope flag",()=>{
  const name="Parus major";
  const a=visit("manual","2026-01-01","Lake",[row(name,"Great Tit","1","avibase-E15BC0CB")]);
  const b=visit("ebird","2026-01-02","Lake",[row(name,"Talgoxe","X")],true);
  const result=explore([a,b],{...custom,measure:"species"});
  assert.equal(result.nameCount,1);
  assert.equal(result.results[0].taxon.unverified,true);
  assert.deepEqual(result.results[0].visits,[a,b]);
});

test("periods reuse the same name grouping and source, year, and place filters remain independent",()=>{
  const monthly=explore(all,{...custom,group:"month"});
  assert.deepEqual(monthly.results.map(r=>r.value),[4,2]);
  assert.equal(monthly.nameCount,5);
  assert.equal(monthly.results[0].children.length,4);
  const query={...custom,year:"2026",place:"South Lake",measure:"species"};
  const combined=explore(all,query);
  const ebird=explore(all,{...query,source:"ebird"});
  assert.equal(combined.nameCount,4);
  assert.equal(ebird.nameCount,4);
  assert.equal(explore(all,{...query,source:"manual"}).nameCount,0);
  assert.equal(explore(all,{...query,year:"2025"}).nameCount,0);
});


test("only the documented Reed Bunting name change joins its two names",()=>{
  const earlier=visit("old","2025-04-01","Lake",[row("Emberiza schoeniclus","Sävsparv")],true);
  const later=visit("new","2026-04-01","Lake",[row("Schoeniclus schoeniclus","Reed Bunting")],true);
  const different=visit("pallas","2026-04-02","Lake",[row("Schoeniclus pallasi","Pallas’s Bunting")],true);
  const result=explore([earlier,later,different],{...custom,measure:"species",source:"ebird"});
  assert.equal(result.nameCount,2);
  assert.deepEqual(result.results[0].visits,[earlier,later]);
  assert.deepEqual(result.results[1].visits,[different]);
});
