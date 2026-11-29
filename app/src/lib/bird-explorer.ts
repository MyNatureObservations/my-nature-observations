import type { BirdList, ListRow } from "$lib/birds";
import crosswalk from "./bird-explorer-crosswalk.json" with { type: "json" };

const normalizeName = (name: string) => name.trim().normalize("NFC").toLowerCase().replace(/\s+/g," ");

// Only names with reviewed scope evidence can avoid the unverified label.
// Display names do not determine grouping.
const supportedNames = new Set(crosswalk.rows.map(([scientific]) => scientific));

const aliases = new Map(Object.entries(crosswalk.aliases));

export type Dimension = "month" | "year" | "place" | "source";
export type Question = {
  measure: "visits" | "unique" | "species" | "places";
  group: Dimension | "";
  second: Dimension | "";
  year: string;
  place: string;
  source: string;
  display: "chart" | "list";
  seen: "first" | "last";
  period?: "year" | "month" | "";
  search?: string;
};
export const dimensions: Dimension[] = ["month", "year", "place", "source"];
export const custom: Question = { measure: "unique", group: "", second: "", year: "", place: "", source: "", display: "list", seen: "first" };
export const visitSource = (visit: BirdList) => visit.source ? "ebird" : "manual";
export type Result = {
  key: string;
  parts: [Dimension, string][];
  taxon?: LifeTaxon;
  children?: Result[];
  value: number | null;
  visits: BirdList[];
};

export function sighting(visits: BirdList[], order: Question["seen"]) {
  const sorted = [...visits].sort((a,b) =>
    a.visitDate.localeCompare(b.visitDate) ||
    (a.visitStart ?? "").localeCompare(b.visitStart ?? "") ||
    a.id.localeCompare(b.id),
  );
  return order === "first" ? sorted[0] : sorted.at(-1);
}

type LifeTaxon = {
  key: string;
  scientific: string;
  common: string;
  manual?: ListRow;
  unverified: boolean;
  form: boolean;
  originals: string[];
  commonNames: string[];
};

function taxonFor(row: ListRow, source: boolean, category?: string): LifeTaxon {
  const original = normalizeName(row.scientific);
  const key = aliases.get(original) ?? original;
  const supported = supportedNames.has(key);
  // A shared name is a counting key. For names outside the reviewed scope
  // it does not establish that two records represent the same species concept.
  const form = source && (!!category && normalizeName(category) !== "species" ||
    /[()/×]|\bsp\./.test(original) || original.split(/\s+/).length !== 2);
  return {
    key, scientific: key === original ? row.scientific : key.replace(/^./, c=>c.toUpperCase()),
    common: row.english, manual: source ? undefined : row,
    unverified: source && !supported, form, originals: [row.scientific], commonNames:[row.english],
  };
}

function taxonResults(key: string, parts: Result["parts"], visits: BirdList[], sightings: Map<string, LifeTaxon[]>): Result[] {
  const taxa = new Map<string, { taxon: LifeTaxon; visits: Map<string, BirdList> }>();
  for (const visit of visits) {
    for (const row of sightings.get(visit.id) ?? []) {
      let item = taxa.get(row.key);
      if (!item) {
        item = { taxon: {...row, originals:[], commonNames:[]}, visits: new Map() };
        taxa.set(row.key, item);
      }
      if(item.taxon.manual && row.manual && item.taxon.manual.speciesId!==row.manual.speciesId) item.taxon.unverified=true;
      item.taxon.manual ??= row.manual;
      for (const common of row.commonNames) {
        if (!item.taxon.commonNames.includes(common)) item.taxon.commonNames.push(common);
      }
      item.taxon.unverified ||= row.unverified;
      item.taxon.form ||= row.form;
      for (const original of row.originals) {
        if (!item.taxon.originals.includes(original)) item.taxon.originals.push(original);
      }
      // Presence includes eBird X. Individual quantities are not aggregated.
      item.visits.set(visit.id, visit);
    }
  }
  return [...taxa].map(([id, item]) => ({
    key: JSON.stringify([key, id]), parts, taxon: item.taxon,
    value: null, visits: [...item.visits.values()],
  }));
}

export function explore(all: BirdList[], question: Question) {
  const visits = [...new Map(all.map(visit => [visit.id, visit])).values()].filter(visit =>
    (!question.year || visit.visitDate.slice(0, 4) === question.year) &&
    (!question.place || visit.place.id === question.place) &&
    (!question.source || visitSource(visit) === question.source),
  );
  const grouping: Dimension[] = question.group ? [question.group] : [];
  if (question.group && question.second && question.second !== question.group) grouping.push(question.second);
  if (question.measure === "places" && !grouping.includes("place")) grouping.push("place");
  const groups = new Map<string, { parts: Result["parts"]; visits: BirdList[] }>();
  const sightings = new Map<string, LifeTaxon[]>();
  for (const visit of visits) {
    const taxa = visit.rows.map((row,index)=>{
      const source = visit.source?.rows?.[index]?.fields;
      return taxonFor(source ? {...row, scientific:source["Scientific Name"], english:source["Common Name"]} : row,
        Boolean(visit.source), source?.Category);
    });
    sightings.set(visit.id,taxa);
    const fields = { month: visit.visitDate.slice(0, 7), year: visit.visitDate.slice(0, 4), place: visit.place.id, source: visitSource(visit) };
    const parts: Result["parts"] = grouping.map(dimension => [dimension, fields[dimension]]);
    const key = JSON.stringify(parts);
    if (!groups.has(key)) groups.set(key, { parts, visits: [] });
    groups.get(key)!.visits.push(visit);
  }
  const results: Result[] = [];
  for (const [key, group] of groups) {
    if (question.measure === "visits") {
      results.push({ key, ...group, value: group.visits.length });
      continue;
    }
    const children = taxonResults(key, group.parts, group.visits, sightings);
    if (question.measure === "species") results.push(...children);
    else results.push({ key, ...group, value: children.length, children });
  }
  const nameCount = new Set([...sightings.values()].flatMap(rows => rows.map(row => row.key))).size;
  const placeCount = new Set(visits.map(visit => visit.place.id)).size;
  return { visits, results, nameCount, placeCount };
}
