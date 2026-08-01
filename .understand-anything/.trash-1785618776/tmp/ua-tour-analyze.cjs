#!/usr/bin/env node
'use strict';

const fs = require('fs');
const path = require('path');

function fail(msg) {
  console.error('ua-tour-analyze error: ' + msg);
  process.exit(1);
}

const inputPath = process.argv[2];
const outputPath = process.argv[3];

if (!inputPath || !outputPath) {
  fail('usage: node ua-tour-analyze.js <input.json> <output.json>');
}

let raw;
try {
  raw = fs.readFileSync(inputPath, 'utf8');
} catch (e) {
  fail('failed to read input file: ' + e.message);
}

let data;
try {
  data = JSON.parse(raw);
} catch (e) {
  fail('failed to parse input JSON: ' + e.message);
}

const nodes = Array.isArray(data.nodes) ? data.nodes : [];
const edges = Array.isArray(data.edges) ? data.edges : [];
const layers = Array.isArray(data.layers) ? data.layers : [];

if (nodes.length === 0) {
  fail('no nodes found in input');
}

const nodeById = new Map();
for (const n of nodes) {
  nodeById.set(n.id, n);
}

// ---- A & B: Fan-in / Fan-out ----
const fanIn = new Map();
const fanOut = new Map();
for (const n of nodes) {
  fanIn.set(n.id, 0);
  fanOut.set(n.id, 0);
}
for (const e of edges) {
  if (!nodeById.has(e.source) || !nodeById.has(e.target)) continue;
  fanOut.set(e.source, (fanOut.get(e.source) || 0) + 1);
  fanIn.set(e.target, (fanIn.get(e.target) || 0) + 1);
}

const fanInRanking = [...fanIn.entries()]
  .map(([id, count]) => ({ id, fanIn: count, name: nodeById.get(id)?.name || id }))
  .sort((a, b) => b.fanIn - a.fanIn)
  .slice(0, 20);

const fanOutRanking = [...fanOut.entries()]
  .map(([id, count]) => ({ id, fanOut: count, name: nodeById.get(id)?.name || id }))
  .sort((a, b) => b.fanOut - a.fanOut)
  .slice(0, 20);

// ---- C: Entry Point Candidates ----
const ENTRY_FILENAMES = new Set([
  'index.ts', 'index.js', 'index.tsx', 'index.jsx',
  'main.ts', 'main.js', 'main.tsx', 'main.jsx',
  'app.ts', 'app.js', 'app.tsx', 'app.jsx',
  'server.ts', 'server.js', 'mod.rs', 'main.go', 'main.py', 'main.rs',
  'manage.py', 'app.py', 'wsgi.py', 'asgi.py', 'run.py', '__main__.py',
  'Application.java', 'Main.java', 'Program.cs', 'config.ru', 'index.php',
  'App.swift', 'Application.kt', 'main.cpp', 'main.c'
]);
// Case-insensitive lookup helper (React entry points are commonly App.tsx / main.tsx)
const ENTRY_FILENAMES_LOWER = new Set([...ENTRY_FILENAMES].map(s => s.toLowerCase()));

// compute percentile thresholds for fan-out top10% and fan-in bottom25%
// among code-relevant nodes (file/config type — treat as "code files" broadly, but score applies per rules to code files generally)
const codeLikeTypes = new Set(['file', 'config', 'resource', 'pipeline']);
const fanOutValues = nodes.filter(n => codeLikeTypes.has(n.type)).map(n => fanOut.get(n.id) || 0).sort((a, b) => a - b);
const fanInValues = nodes.filter(n => codeLikeTypes.has(n.type)).map(n => fanIn.get(n.id) || 0).sort((a, b) => a - b);

function percentileThreshold(sortedArr, pct) {
  if (sortedArr.length === 0) return 0;
  const idx = Math.floor(sortedArr.length * pct);
  return sortedArr[Math.min(idx, sortedArr.length - 1)];
}

const fanOutTop10Threshold = percentileThreshold(fanOutValues, 0.90);
const fanInBottom25Threshold = percentileThreshold(fanInValues, 0.25);

function depthOfPath(filePath) {
  if (!filePath) return 99;
  const parts = filePath.split('/').filter(Boolean);
  return parts.length;
}

const entryScored = [];
for (const n of nodes) {
  let score = 0;
  const baseName = n.filePath ? path.basename(n.filePath) : n.name;

  if (n.type === 'document') {
    const isRoot = n.filePath && !n.filePath.includes('/');
    if (baseName === 'README.md' && isRoot) {
      score += 5;
    } else if (baseName.endsWith('.md') && isRoot) {
      score += 2;
    }
  } else {
    if (ENTRY_FILENAMES_LOWER.has(baseName.toLowerCase())) score += 3;
    const d = depthOfPath(n.filePath);
    if (d <= 2) score += 1; // root or one level deep
    const fo = fanOut.get(n.id) || 0;
    const fi = fanIn.get(n.id) || 0;
    if (codeLikeTypes.has(n.type)) {
      if (fo >= fanOutTop10Threshold && fanOutTop10Threshold > 0) score += 1;
      if (fi <= fanInBottom25Threshold) score += 1;
    }
  }

  if (score > 0) {
    entryScored.push({ id: n.id, score, name: n.name, summary: n.summary || '' });
  }
}

entryScored.sort((a, b) => b.score - a.score);
const entryPointCandidates = entryScored.slice(0, 5);

// ---- D: BFS from top code entry point ----
// find top code entry point candidate (skip document type)
function findTopCodeEntry() {
  for (const cand of entryScored) {
    const n = nodeById.get(cand.id);
    if (n && n.type !== 'document') return cand.id;
  }
  // fallback: any file with imports outgoing
  return null;
}

const bfsStart = findTopCodeEntry();

const adjacency = new Map();
for (const n of nodes) adjacency.set(n.id, []);
for (const e of edges) {
  if (e.type !== 'imports' && e.type !== 'calls') continue;
  if (!adjacency.has(e.source)) continue;
  adjacency.get(e.source).push(e.target);
}

let bfsTraversal = { startNode: null, order: [], depthMap: {}, byDepth: {} };
if (bfsStart) {
  const visited = new Set([bfsStart]);
  const order = [bfsStart];
  const depthMap = { [bfsStart]: 0 };
  const queue = [bfsStart];
  let qi = 0;
  while (qi < queue.length) {
    const cur = queue[qi++];
    const curDepth = depthMap[cur];
    const neighbors = adjacency.get(cur) || [];
    for (const nb of neighbors) {
      if (!nodeById.has(nb)) continue;
      if (!visited.has(nb)) {
        visited.add(nb);
        depthMap[nb] = curDepth + 1;
        order.push(nb);
        queue.push(nb);
      }
    }
  }
  const byDepth = {};
  for (const [id, d] of Object.entries(depthMap)) {
    if (!byDepth[d]) byDepth[d] = [];
    byDepth[d].push(id);
  }
  bfsTraversal = { startNode: bfsStart, order, depthMap, byDepth };
}

// ---- E: Non-Code File Inventory ----
const nonCodeFiles = {
  documentation: [],
  infrastructure: [],
  data: [],
  config: []
};
for (const n of nodes) {
  const entry = { id: n.id, name: n.name, summary: n.summary || '' };
  if (n.type === 'document') nonCodeFiles.documentation.push(entry);
  else if (['service', 'pipeline', 'resource'].includes(n.type)) nonCodeFiles.infrastructure.push({ ...entry, type: n.type });
  else if (['table', 'schema', 'endpoint'].includes(n.type)) nonCodeFiles.data.push({ ...entry, type: n.type });
  else if (n.type === 'config') nonCodeFiles.config.push(entry);
}

// ---- F: Tightly Coupled Clusters ----
// Build directed edge set for imports/calls between file-level-ish nodes
const edgeSet = new Set();
const outEdges = new Map();
for (const e of edges) {
  if (e.type !== 'imports' && e.type !== 'calls') continue;
  if (!nodeById.has(e.source) || !nodeById.has(e.target)) continue;
  edgeSet.add(e.source + '->' + e.target);
  if (!outEdges.has(e.source)) outEdges.set(e.source, new Set());
  outEdges.get(e.source).add(e.target);
}

function hasEdge(a, b) {
  return edgeSet.has(a + '->' + b);
}

// find bidirectional pairs
const pairClusters = [];
const seenPairs = new Set();
for (const key of edgeSet) {
  const [a, b] = key.split('->');
  if (a >= b) continue; // avoid double processing, but need both directions check regardless of order
}
// redo properly: iterate all edges, check reverse exists
const bidirPairs = [];
for (const e of edges) {
  if (e.type !== 'imports' && e.type !== 'calls') continue;
  const a = e.source, b = e.target;
  if (a === b) continue;
  if (!nodeById.has(a) || !nodeById.has(b)) continue;
  const pairKey = [a, b].sort().join('|');
  if (seenPairs.has(pairKey)) continue;
  if (hasEdge(a, b) && hasEdge(b, a)) {
    seenPairs.add(pairKey);
    bidirPairs.push([a, b]);
  }
}

// union-find to merge overlapping pairs into clusters, then expand
const parent = new Map();
function find(x) {
  if (!parent.has(x)) parent.set(x, x);
  let r = x;
  while (parent.get(r) !== r) r = parent.get(r);
  parent.set(x, r);
  return r;
}
function union(x, y) {
  const rx = find(x), ry = find(y);
  if (rx !== ry) parent.set(rx, ry);
}
for (const [a, b] of bidirPairs) {
  union(a, b);
}

const clusterGroups = new Map();
for (const [a, b] of bidirPairs) {
  const root = find(a);
  if (!clusterGroups.has(root)) clusterGroups.set(root, new Set());
  clusterGroups.get(root).add(a);
  clusterGroups.get(root).add(b);
}

// expand: add nodes connecting to 2+ existing members, cap cluster size at 5
function edgeCountBetween(nodeId, memberSet) {
  let c = 0;
  for (const m of memberSet) {
    if (m === nodeId) continue;
    if (hasEdge(nodeId, m) || hasEdge(m, nodeId)) c++;
  }
  return c;
}

const clusters = [];
for (const [, memberSet] of clusterGroups) {
  let members = new Set(memberSet);
  if (members.size > 5) {
    // trim to top 5 by internal connectivity later; for now keep as-is and let scoring handle
  }
  // try expansion candidates
  let changed = true;
  while (changed && members.size < 5) {
    changed = false;
    for (const n of nodes) {
      if (members.has(n.id)) continue;
      const cnt = edgeCountBetween(n.id, members);
      if (cnt >= 2) {
        members.add(n.id);
        changed = true;
        if (members.size >= 5) break;
      }
    }
  }
  let memberList = [...members];
  if (memberList.length > 5) memberList = memberList.slice(0, 5);
  if (memberList.length < 2) continue;
  let edgeCount = 0;
  for (const m1 of memberList) {
    for (const m2 of memberList) {
      if (m1 === m2) continue;
      if (hasEdge(m1, m2)) edgeCount++;
    }
  }
  clusters.push({ nodes: memberList, edgeCount });
}

clusters.sort((a, b) => b.edgeCount - a.edgeCount);
const topClusters = clusters.slice(0, 10);

// ---- G: Layers ----
const layersOut = {
  count: layers.length,
  list: layers.map(l => ({ id: l.id, name: l.name, description: l.description }))
};

// ---- H: Node Summary Index ----
const nodeSummaryIndex = {};
for (const n of nodes) {
  nodeSummaryIndex[n.id] = { name: n.name, type: n.type, summary: n.summary || '' };
}

const result = {
  scriptCompleted: true,
  entryPointCandidates,
  fanInRanking,
  fanOutRanking,
  bfsTraversal,
  nonCodeFiles,
  clusters: topClusters,
  layers: layersOut,
  nodeSummaryIndex,
  totalNodes: nodes.length,
  totalEdges: edges.length
};

try {
  fs.writeFileSync(outputPath, JSON.stringify(result, null, 2));
} catch (e) {
  fail('failed to write output file: ' + e.message);
}

console.log('ua-tour-analyze: wrote results to ' + outputPath);
process.exit(0);
